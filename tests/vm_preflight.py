"""Offline tests only. No guest or ADB actions, even on a KVM host."""
from pathlib import Path
from tempfile import TemporaryDirectory
import runpy
import subprocess
import sys

project = Path(__file__).resolve().parents[1]
if len(sys.argv) != 2:
    raise SystemExit("Pass the exact APK for this source release")
prepare = runpy.run_path(str(project/"tools/prepare_vm.py"))
stage = prepare["stage"]
apk = Path(sys.argv[1]).resolve()

with TemporaryDirectory() as d:
    root = Path(d)
    out = root/"comparison"
    stage(project, apk, out)
    subprocess.run(["sha256sum","--check","--quiet","SHA256SUMS"], cwd=out, check=True)
    for file in out.rglob("*.sh"):
        subprocess.run(["bash","-n",file],check=True)
    for file in out.rglob("*.py"):
        compile(file.read_bytes(),str(file),"exec")
    boot=(out/"tools/boot.sh").read_text()
    assert boot.index('-accel-check') < boot.index('start-server')
    assert 'accel=on' in boot and '-accel "$accel"' in boot
    assert all(token not in boot for token in (
        "sdkmanager", "accel=off", "ANDROID_I_WANT_MY_TCG", "settings put", "svc power", "dismiss-keyguard"))
    runner=(out/"compare.sh").read_text()
    assert runner.index('/dev/kvm') < runner.index('tools/boot.sh')
    assert runner.index('tools/control.sh') < runner.index('tools/test_apk.py')
    smoke=runpy.run_path(str(out/"tools/test_apk.py"))
    assert smoke["SHA"] == prepare['sha256'](apk.read_bytes()).hexdigest()
    assert smoke["APK"].read_bytes() == apk.read_bytes()
    assert 'verified_guest_apk' in (out/'tools/test_apk.py').read_text()
    copy=root/"mismatch.apk"
    copy.write_bytes(apk.read_bytes()[:-1])
    try:
        stage(project, copy, root/"bad")
        raise AssertionError("Corrupted APK accepted")
    except ValueError as error:
        assert "differs" in str(error) and not (root/"bad").exists()
    (out/"tools/boot.sh").write_text("changed")
    try:
        prepare["verified_sources"](out)
        raise AssertionError("Changed kit accepted")
    except ValueError as error:
        assert "changed VM kit" in str(error)
    print("PASS pinned receipt, verified package, script syntax, KVM guard, control order and negative controls")

