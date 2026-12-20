"""Read-only checks for Cartigan Alpha APKs, independent of the build script.

Usage: python3 apk_verify.py PROJECT APK [--require-sdk] [--same-signer OTHER_APK]
Put Android SDK Build Tools 35 on PATH. Missing SDK checks are reported explicitly.
"""
import argparse
from hashlib import sha256
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import subprocess
import sys
from xml.etree import ElementTree
from zipfile import BadZipFile, ZipFile

ANDROID = '{http://schemas.android.com/apk/res/android}'
KEY_FILE = re.compile(
    r'\.(?:jks|jceks|bks|keystore|pkcs12|p12|pfx|pk8|pem|key)$|'
    r'^(?:id_rsa|id_ed25519|key\.properties|local\.properties|\.env)$', re.I)
PRIVATE_KEY = re.compile(rb'-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def project_settings(project):
    gradle = (project / 'app/build.gradle').read_text(encoding='utf-8')
    fields = {}
    for key in ('applicationId', 'namespace', 'versionCode', 'versionName', 'minSdk', 'targetSdk'):
        matches = re.findall(rf"""^\s*{key}\s+['"]?([\w.-]+)""", gradle, re.M)
        require(len(matches) == 1, f'Expected a single Gradle {key}')
        fields[key] = matches[0]
    require(fields['applicationId'] == 'dev.thor.cartiganpreview316', 'Unexpected application ID')
    require(fields['namespace'] == 'dev.thor.home', 'Unexpected Java namespace')
    return fields


def check_archive(src, apk, config):
    expected = {'assets/' + p.relative_to(src / 'assets').as_posix(): sha256(p.read_bytes()).digest()
                for p in (src / 'assets').rglob('*') if p.is_file()}
    required = {'AndroidManifest.xml', 'resources.arsc', 'classes.dex',
                'assets/index.html', 'assets/stage.html', 'assets/brand.webp', 'res/xml/shortcuts.xml'}
    found, dex = {}, []
    with ZipFile(apk) as package:
        names = package.namelist()
        require(len(names) == len(set(names)), 'Duplicate APK entries')
        require(required.issubset(names), f'Missing required entries {sorted(required - set(names))}')
        require(sum(f.file_size for f in package.infolist()) < 128 << 20, 'Oversized Cartigan package')
        for entry in package.infolist():
            path = PurePosixPath(entry.filename)
            require(not path.is_absolute() and '..' not in path.parts and '\\' not in entry.filename
                    and not stat.S_ISLNK(entry.external_attr >> 16), 'Unsafe APK entry')
            if entry.is_dir():
                continue
            data = package.read(entry)  # Checks CRC even for non-asset entries.
            require(data, f'Empty file {path}')
            require(not KEY_FILE.search(path.name) and not PRIVATE_KEY.search(data)
                    and not data.startswith((b'\xfe\xed\xfe\xed', b'\xce\xce\xce\xce')),
                    f'Possible private key or credentials file in {path}')
            if entry.filename.startswith('assets/'):
                found[entry.filename] = sha256(data).digest()
            if re.fullmatch(r'classes\d*\.dex', entry.filename):
                require(data.startswith(b'dex\n'), f'Invalid DEX header in {path}')
                dex.append(data)
    different = sorted(k for k in expected.keys() | found.keys() if expected.get(k) != found.get(k))
    require(not different, f'Asset mismatch ({len(different)}) {different[:10]}')
    for name in expected:
        require(re.fullmatch(r'assets/(?:[a-z]+\.(?:js|css|html)|brand\.webp)', name),
                f'Unservable WebView asset {name}')
    for page in ('index.html', 'stage.html'):
        markup = (src / 'assets' / page).read_text(encoding='utf-8')
        for url in re.findall(r'<(?:link|script)\b[^>]*\b(?:href|src)="([^"]+)"', markup):
            require('assets/' + url in found, f'{page} references missing {url}')
        if page == 'index.html':
            revision = str(int(config['versionCode']) - 21)
            require(f'R{revision} Alpha</title>' in markup, 'WebView revision differs from Gradle version')
    for activity in ('MainActivity', 'BrowserActivity', 'BrowserDeck', 'AynPanel', 'PocketActivity', 'RemoteActivity', 'Inbox'):
        descriptor = f"L{config['namespace'].replace('.', '/')}/{activity};".encode()
        require(any(descriptor in data for data in dex), f'DEX missing {activity}')
    print(f'PASS  {len(found)} exact asset matches, {len(dex)} DEX file(s), CRC and key-file checks')


def output(*args):
    run = subprocess.run(args, capture_output=True, text=True, timeout=90)
    require(run.returncode == 0, f'{Path(args[0]).name} failed. {(run.stderr or run.stdout)[:480]}')
    return run.stdout


def check_manifest(tool, apk, src, config):
    def xmltree(name):
        args = ('--file', name, apk) if Path(tool).name.startswith('aapt2') else (apk, name)
        return output(tool, 'dump', 'xmltree', *args)

    badging = output(tool, 'dump', 'badging', apk)
    package = next((s for s in badging.splitlines() if s.startswith('package: ')), '')
    values = dict(re.findall(r"(\w+)='([^']*)'", package))
    for label, field in [('name', 'applicationId'), ('versionCode', 'versionCode'), ('versionName', 'versionName')]:
        require(values.get(label) == config[field], f"Unexpected {field} {values.get(label)!r}, expected {config[field]}")
    require(re.search(rf"^(?:sdkVersion|minSdkVersion):'{config['minSdk']}'", badging, re.M), 'minSdk mismatch')
    require(f"targetSdkVersion:'{config['targetSdk']}'" in badging, 'targetSdk mismatch')
    namespace = config['namespace']
    require(f"launchable-activity: name='{namespace}.MainActivity'" in badging, 'Incorrect launcher activity')
    source = ElementTree.parse(src / 'AndroidManifest.xml')
    expected = {node.attrib[ANDROID+'name'] for node in source.findall('uses-permission')}
    actual = set(re.findall(r"^uses-permission: name='([^']+)'", badging, re.M))
    require(actual == expected, 'APK permissions differ from source manifest')
    manifest = xmltree('AndroidManifest.xml')
    for component in ['MainActivity', 'PocketActivity', 'OpenApps', 'StartupMode', 'GamesActivity', 'BrowseGames', 'RemoteActivity', 'Inbox']:
        require(f'"{namespace}.{component}"' in manifest, f'Missing manifest component {component}')
    require('"android.intent.category.HOME"' in manifest, 'Missing Android Home role intent')
    shortcut = xmltree('res/xml/shortcuts.xml')
    require(f'"{namespace}.OpenApps"' in shortcut and f'"{config["applicationId"]}"' in shortcut,
            'Incorrect Apps shortcut destination')
    require(f'"{namespace}.BrowseGames"' in shortcut, 'Incorrect game shelf destination')
    require(f'"{namespace}.StartupMode"' in shortcut, 'Incorrect startup shortcut destination')
    print(f"PASS  {values['name']} v{values['versionName']} ({values['versionCode']}), "
          f"SDK {config['minSdk']}–{config['targetSdk']}, permissions, launcher and shortcut")


def signer(tool, apk):
    details = output(tool, 'verify', '--print-certs', apk)
    certs = re.findall(r'^Signer #\d+ certificate SHA-256 digest: ([a-fA-F0-9]{64})$', details, re.M)
    require(len(certs) == 1, 'Expected exactly one verified signer')
    return certs[0].lower()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('project', type=Path)
    parser.add_argument('apk', type=Path)
    parser.add_argument('--require-sdk', action='store_true', help='Fail if any Android build tool is absent')
    parser.add_argument('--same-signer', type=Path, help='Verify both signatures and match the certificate')
    args = parser.parse_args()
    apk = args.apk.resolve()
    src = args.project / 'app/src/main'
    config = project_settings(args.project)
    check_archive(src, apk, config)
    aapt = shutil.which('aapt2') or shutil.which('aapt')
    apksigner = shutil.which('apksigner')
    align = shutil.which('zipalign')
    if aapt:
        check_manifest(aapt, apk, src, config)
    if align:
        output(align, '-c', '-P', '16', '4', apk)
        print('PASS  ZIP alignment')
    if apksigner:
        fingerprint = signer(apksigner, apk)
        print(f'PASS  Verified signer SHA-256 {fingerprint}')
        if args.same_signer:
            require(fingerprint == signer(apksigner, args.same_signer.resolve()), 'Signing certificates differ')
            print('PASS  Matching signing certificates')
    missing = [k for k, v in [('manifest (aapt)', aapt), ('alignment', align), ('signature', apksigner)] if not v]
    if missing:
        reason = 'Unavailable SDK checks: ' + ', '.join(missing)
        require(not args.require_sdk and not (args.same_signer and not apksigner), reason)
        print('SKIP  ' + reason, file=sys.stderr)
    print(f'APK   {apk.name} SHA-256 {sha256(apk.read_bytes()).hexdigest()}')


if __name__ == '__main__':
    try:
        main()
    except (BadZipFile, OSError, RuntimeError, ValueError, ElementTree.ParseError, subprocess.TimeoutExpired) as error:
        print(f'FAIL  {error}', file=sys.stderr)
        sys.exit(1)
