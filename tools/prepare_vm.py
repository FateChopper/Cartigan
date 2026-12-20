"""Stage a current Cartigan comparison in a new directory. Never start ADB or a guest."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

SIGNER = "50fe67c7d45fe09d3d4ccfb6ab2588872005618cb9505933edd9ad66f0fa7a54"
KIT_MANIFEST = "111000be33369a7f8f1c9f79db511d290c4650db12c4b840dab63cab06cda7b7"
SOURCES = (
    "control/AndroidManifest.xml", "control/MainActivity.java", "tools/check_control.py",
    "tools/control.sh", "tools/test_apk.py", "tools/boot.sh"
)
RUN = """#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
sha256sum --check --quiet SHA256SUMS
[[ -r /dev/kvm && -w /dev/kvm ]] || { echo 'KVM unavailable. No guest started.' >&2; exit 1; }
unset ANDROID_I_WANT_MY_TCG
export VM_API=35 VM_TAG=default VM_ABI=x86_64 VM_GPU=swiftshader
unset CARTIGAN_TEST_APK
export VM_LOG_DIR="$PWD/logs"
export PYTHONDONTWRITEBYTECODE=1
exec bash tools/boot.sh bash -euc '
  bash tools/control.sh
  python3 -B tools/test_apk.py --out "$VM_LOG_DIR/smoke-$CARTIGAN_AVD_NAME"
'
"""

def require(condition, reason):
    if not condition:
        raise ValueError(reason)

def verified_sources(kit):
    # Historical captures and the C11 APK are intentionally absent from source releases.
    manifest = (kit / "SHA256SUMS").read_bytes()
    require(sha256(manifest).hexdigest() == KIT_MANIFEST, "Review the changed VM kit first")
    expected = {name:digest for digest,name in (line.split("  ", 1) for line in manifest.decode().splitlines())}
    result = {}
    for name in SOURCES:
        data = (kit / name).read_bytes()
        require(sha256(data).hexdigest() == expected[name], f"Unexpected VM input {name}")
        result[name] = data.decode()
    return result

def verified_apk(project, path):
    require(path.is_file() and 0 < path.stat().st_size <= 12*1024*1024, "Expected one test APK")
    receipt = (project / "evidence/apk.txt").read_text()
    record = re.search(r"^APK +Cartigan-R(\d+)-Test\.apk SHA-256 ([a-f0-9]{64})$", receipt, re.M)
    require(record, "Missing sealed release receipt")
    version, digest = int(record[1]), record[2]
    image = path.read_bytes()
    require(sha256(image).hexdigest() == digest, "APK differs from this source release")
    check = subprocess.run([sys.executable, "-B", str(project/"tests/apk_verify.py"),
                            str(project), str(path), "--require-sdk"],
                           check=True, stdout=subprocess.PIPE, text=True, timeout=90)
    identity = f"dev.thor.cartigantest v{version}.0-test-r{version} ({version+21}),"
    require(identity in check.stdout and identity in receipt, "Version mismatch")
    require(f"Verified signer SHA-256 {SIGNER}" in check.stdout, "Unexpected APK signer")
    require(f"SHA-256 {digest}" in check.stdout, "APK changed during preflight")
    return image, digest, version

def stage(project, apk, target):
    files = verified_sources(project / "tools/vm-kit")
    image, digest, version = verified_apk(project, apk)
    boot = files["tools/boot.sh"]
    # Require a prepared SDK and KVM. Never download or opt into software CPU fallback.
    boot = (boot[:boot.index("if (( ${#missing[@]} ))")] +
            '(( ${#missing[@]} == 0 )) || fail "Prepare the missing SDK packages first"\n' +
            boot[boot.index('adb="$sdk/platform-tools/adb"'):])
    boot = boot.replace('timeout -k 2 15 "$adb" start-server',
                        'timeout -k 1 10 "$emu" -accel-check >>"$log" 2>&1 || fail "No usable hypervisor"\n'
                        'timeout -k 2 15 "$adb" start-server')
    boot = (boot[:boot.index('accel=off')] + 'accel=on\n' +
            boot[boot.index("printf 'Booting "):])
    boot = boot[:boot.index("# Keep only this freshly-created")] + boot[boot.index("printf 'Android ready"):]
    files["tools/boot.sh"] = boot
    # Constrain the disposable copy to the one receipt matching the verified release.
    test = files["tools/test_apk.py"]
    files["tools/test_apk.py"] = (
        test[:test.index("APK = ROOT")] +
        f'APK = ROOT / "candidate.apk"\nSHA = "{digest}"\nCODE,VERSION = {version+21},"{version}.0-test-r{version}"\n\n'
        + test[test.index("def require("):])
    guard = '        require(re.search(rf"versionCode={CODE}\\b",installed), "Unexpected installed version")'
    require(guard in files["tools/test_apk.py"], "Review package verification anchor")
    files["tools/test_apk.py"] = files["tools/test_apk.py"].replace(guard,guard+"""
        self.owner()
        paths = self.shell("pm", "path", self.pkg).strip().splitlines()
        require(len(paths) == 1 and paths[0].startswith("package:/data/app/") and
                paths[0].endswith("/base.apk"), "Expected one base package")
        # Shell-quote the package-manager path even in a clean emulator.
        import shlex
        actual = self.shell("sha256sum", shlex.quote(paths[0][8:])).split()
        require(actual and actual[0] == SHA, "Guest package mismatch")
        self.info["verified_guest_apk"] = SHA""")
    files["compare.sh"] = RUN
    target.mkdir(mode=0o700, exist_ok=False)
    payload = {name:source.encode() for name,source in files.items()}
    payload["candidate.apk"] = image
    for name,data in payload.items():
        out = target/name
        out.parent.mkdir(exist_ok=True)
        out.write_bytes(data)
    (target/"SHA256SUMS").write_text("".join(
        f"{sha256(data).hexdigest()}  {name}\n" for name,data in sorted(payload.items())))
    print(f"Staged R{version} and offline control. No guest started.")

if __name__ == "__main__":
    parser=ArgumentParser(description=__doc__)
    parser.add_argument("apk",type=Path)
    parser.add_argument("destination",type=Path)
    parser.add_argument("--project",type=Path,default=Path(__file__).resolve().parents[1])
    options=parser.parse_args()
    try:
        stage(options.project.resolve(), options.apk.resolve(), options.destination)
    except (OSError,ValueError,subprocess.SubprocessError) as e:
        parser.exit(1,f"Preflight stopped. {e}\n")
