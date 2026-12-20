#!/usr/bin/env python3
"""Build an in-place Cartigan Alpha update, or check its unsigned contents in CI."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'build'
TOOLS = ROOT / 'tools'
CHECK = runpy.run_path(str(ROOT / 'tests/apk_verify.py'))
CONFIG = CHECK['project_settings'](ROOT)
REV = int(CONFIG['versionCode']) - 21
APP_ID = 'dev.thor.cartiganpreview316'
CERT = '0c38c9592c98b973afaea4babbc863aaa6e967c7987e3c4e8c76810bcd3bf18d'
BASE_SHA = '81da41ef16b07bea4a8971ad33bfb6024016378730f90a50b90fa65cd06e32e5'
BASE_URL = ('https://github.com/FateChopper/Cartigan/releases/download/v0.0.3/'
            'Cartigan-0.0.3-Alpha-R352.apk')
require = CHECK['require']


def metadata(apk):
    badging = CHECK['output']('aapt2', 'dump', 'badging', apk)
    line = next(s for s in badging.splitlines() if s.startswith('package: '))
    fields = dict(re.findall(r"(\w+)='([^']*)'", line))
    return fields['name'], int(fields['versionCode']), fields['versionName']


def require_alpha(cert):
    require(cert == CERT, 'Signing certificate does not match Cartigan Alpha R352.')


def check_upgrade(old, new):
    require(old[0] == new[0] == APP_ID, 'Both packages must use the original Alpha ID.')
    require(373 <= old[1] < new[1], 'Version code must increase from an official Alpha.')
    for _, _, version in (old, new):
        require(re.fullmatch(r'\d+\.\d+\.\d+-alpha', version), 'Unexpected release channel.')
    require(new[1] != 376 or new[2] == '0.0.4-alpha', 'R355 must be Alpha 0.0.4.')


def baseline(previous, tmp):
    if previous is None:
        previous = tmp / 'R352.apk'
        with urlopen(BASE_URL, timeout=45) as response:
            previous.write_bytes(response.read((32 << 20) + 1))
    require(previous.stat().st_size <= 32 << 20, 'Oversized baseline APK.')
    require(CHECK['signer']('apksigner', previous) == CERT, 'Previous APK is not signed by Alpha.')
    old = metadata(previous)
    if old[1] == 373 or REV == 355:
        require(sha256(previous.read_bytes()).hexdigest() == BASE_SHA, 'Expected the published R352 APK.')
        require(old == (APP_ID, 373, '0.0.3-alpha'), 'Unexpected R352 metadata.')
    print('Verified previous Alpha', *old, flush=True)
    return old


def stage(tmp):
    src = tmp / 'app/src/main'
    shutil.copytree(ROOT / 'app/src/main', src)
    builder = tmp / 'tools/build-debug.sh'
    builder.parent.mkdir()
    shutil.copy2(TOOLS / builder.name, builder)
    subprocess.run(['node', TOOLS / 'prepare-web.cjs', src / 'assets'], check=True)
    subprocess.run(['bash', builder, '--unsigned'], cwd=tmp, check=True)
    return src, tmp / 'build/unsigned.apk'


def verify(src, apk, old, signed):
    CHECK['check_archive'](src, apk, CONFIG)
    CHECK['check_manifest']('aapt2', apk, src, CONFIG)
    CHECK['output']('zipalign', '-c', '-P', '16', '4', apk)
    manifest = CHECK['output']('aapt2', 'dump', 'xmltree', '--file', 'AndroidManifest.xml', apk)
    require('dev.thor.cartigantest' not in manifest, 'Test identity in Alpha manifest.')
    for label in ['Cartigan Alpha', 'android.permission.REQUEST_INSTALL_PACKAGES',
                  *[APP_ID + '.' + suffix for suffix in ('apps', 'games', 'startup', 'remote', 'update')],
                  *['dev.thor.home.' + name for name in ('AynKeyService', 'CartiganIme', 'Inbox', 'UpdateInstaller')]]:
        require(f'"{label}"' in manifest, f'Missing {label} in compiled manifest.')
    new = metadata(apk)
    require(new == (APP_ID, int(CONFIG['versionCode']), CONFIG['versionName']), 'Incorrect release metadata.')
    check_upgrade(old, new)
    if signed:
        require_alpha(CHECK['signer']('apksigner', apk))
    print('PASS  Alpha package, increasing version, shortcuts, services and update provider.')


def check_key(key, alias, env):
    require(key.is_file(), 'Missing original Alpha keystore. No replacement key will be generated.')
    options = ['-keystore', key, '-alias', alias, '-storepass:env', 'CARTIGAN_STORE_PASS']
    cert = subprocess.check_output(['keytool', '-exportcert', *options], env=env, timeout=30)
    require_alpha(sha256(cert).hexdigest())
    entry = subprocess.check_output(['keytool', '-J-Duser.language=en', '-J-Duser.country=US',
                                     '-list', '-v', *options], env=env, timeout=30)
    require(b'Entry type: PrivateKeyEntry' in entry, 'A public certificate alone cannot sign an update.')


def configure_tools():
    # Older signing machines may have SDK executables only on PATH.
    java = os.environ.get('JAVA_HOME')
    if not java and shutil.which('javac'):
        java = str(Path(shutil.which('javac')).resolve().parents[1])
    sdk = os.environ.get('ANDROID_HOME') or os.environ.get('ANDROID_SDK_ROOT')
    if not sdk and shutil.which('aapt2'):
        sdk = str(Path(shutil.which('aapt2')).resolve().parents[2])
    paths = []
    if java:
        os.environ['JAVA_HOME'] = java
        paths.append(str(Path(java) / 'bin'))
    if sdk:
        os.environ['ANDROID_HOME'] = sdk
        paths.append(str(Path(sdk) / 'build-tools/35.0.0'))
    os.environ['PATH'] = os.pathsep.join([*paths, os.environ['PATH']])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--previous', '--same-signer', type=Path, help='previous published Alpha APK')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--check-only', action='store_true', help='verify build, discard unsigned output')
    mode.add_argument('--check-key', action='store_true', help='check the local certificate offline and exit')
    parser.add_argument('--test-ui', action='store_true', help='test the staged WebView inside the unsigned build')
    args = parser.parse_args()
    if args.test_ui and not args.check_only:
        parser.error('--test-ui requires --check-only')
    configure_tools()
    legacy_key = os.environ.pop('CARTIGAN_TEST_KEY', '')
    key = Path(os.environ.pop('CARTIGAN_ALPHA_KEY', '') or legacy_key or OUT / 'preview.keystore').resolve()
    alias = os.environ.pop('CARTIGAN_KEY_ALIAS', 'androiddebugkey')
    # Preserve compatibility with the original preview builder's local keystore.
    password = os.environ.pop('CARTIGAN_STORE_PASS', 'android')
    key_password = os.environ.pop('CARTIGAN_KEY_PASS', password)
    if not args.check_only:
        env = dict(os.environ, CARTIGAN_STORE_PASS=password, CARTIGAN_KEY_PASS=key_password)
        check_key(key, alias, env)
        if args.check_key:
            print('The local certificate matches R352. A signed build must still pass verification.')
            return
    OUT.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=OUT) as folder:
        tmp = Path(folder)
        old = baseline(args.previous, tmp)
        src, unsigned = stage(tmp)
        verify(src, unsigned, old, False)
        if args.check_only:
            if args.test_ui:
                subprocess.run([sys.executable, ROOT / 'tests/settings_pages.py', unsigned], check=True)
            print('Unsigned build checked and discarded. Signing and device installation remain unverified.')
            return
        version = CONFIG['versionName'].removesuffix('-alpha')
        signed = tmp / f'Cartigan-{version}-Alpha-R{REV}.apk'
        subprocess.run(['apksigner', 'sign', '--ks', key, '--ks-key-alias', alias,
                        '--ks-pass', 'env:CARTIGAN_STORE_PASS', '--key-pass', 'env:CARTIGAN_KEY_PASS',
                        '--out', signed, unsigned], env=env, check=True)
        verify(src, signed, old, True)
        target = OUT / 'release' / signed.name
        target.parent.mkdir(exist_ok=True)
        signed.replace(target)
        print('Verified signed Alpha update', target)
        print('SHA-256', sha256(target.read_bytes()).hexdigest())


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f'Alpha build stopped. {error}')
