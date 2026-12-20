#!/usr/bin/env python3
"""Build the current revision under an independent Android application ID.

Run python3 tools/build-preview.py from a Cartigan source distribution using the
same JDK 17 and Android SDK 35 environment as tools/build-debug.sh. A local test
key in build/ is generated on the first build unless CARTIGAN_TEST_KEY is set.
Pass --review to build a separate Cartigan Review app with its own update channel
and the local Review key. It cannot upgrade the published alpha.
No package or label substitutions are made in the original source tree.
"""
import os
import sys
from pathlib import Path
import re
import runpy
import shutil
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'build'
TOOLS = ROOT / 'tools'
CHECK = runpy.run_path(str(ROOT / 'tests/apk_verify.py'))
CONFIG = CHECK['project_settings'](ROOT)
TEST_ID = CONFIG['applicationId']
REV = int(CONFIG['versionCode']) - 21
# R316 and R317 share the same test signing certificate. Keep the installed
# profile across upgrades on this signing line. New keys need a separate ID.
REVIEW = '--review' in sys.argv
APP_ID = 'dev.thor.cartiganreview353' if REVIEW else 'dev.thor.cartiganpreview316'
TITLE = 'Cartigan Review' if REVIEW else 'Cartigan Alpha'


def patch(file, replacements):
    text = file.read_text(encoding='utf-8')
    for old, new in replacements.items():
        if old not in text:
            raise ValueError(f'{file.name} is missing {old!r}')
        text = text.replace(old, new)
    file.write_text(text, encoding='utf-8')


def stage(tmp):
    src = tmp / 'app/src/main'
    shutil.copytree(ROOT / 'app/src/main', src)
    builder = tmp / 'tools/build-debug.sh'
    builder.parent.mkdir()
    shutil.copy2(TOOLS / builder.name, builder)
    patch(builder, {TEST_ID: APP_ID, 'Cartigan Test': TITLE})
    patch(src / 'AndroidManifest.xml', {TEST_ID: APP_ID, 'Cartigan Test': TITLE})
    patch(src / 'res/xml/shortcuts.xml', {TEST_ID: APP_ID})
    # Keep the original launcher excluded as an emulator and exclude this variant too.
    patch(src / 'assets/routes.js', {
        f"id==='{TEST_ID}'": f"id==='{TEST_ID}'||id==='{APP_ID}'",
        f"'dev.thor.home','{TEST_ID}'": f"'dev.thor.home','{TEST_ID}','{APP_ID}'",
    })
    # Distinguish each optional service from its existing R238 counterpart.
    labels = re.compile(r'Cartigan(?=\s+(?:keyboard|·\s+AYN|notifications|Apps|Games)\b)')
    for file in src.rglob('*'):
        if file.suffix in ('.xml', '.java', '.js'):
            text = file.read_text(encoding='utf-8')
            updated = labels.sub(TITLE, text)
            if updated != text:
                file.write_text(updated, encoding='utf-8')
    subprocess.run(['node', TOOLS / 'prepare-web.cjs', src / 'assets'], check=True)
    return src, builder


def verify(src, apk):
    cfg = dict(CONFIG, applicationId=APP_ID)
    CHECK['check_archive'](src, apk, cfg)
    CHECK['check_manifest']('aapt2', apk, src, cfg)
    CHECK['output']('zipalign', '-c', '-P', '16', '4', apk)
    print('Verified signing certificate SHA-256', CHECK['signer']('apksigner', apk))
    manifest = CHECK['output']('aapt2', 'dump', 'xmltree', '--file', 'AndroidManifest.xml', apk)
    shortcut = CHECK['output']('aapt2', 'dump', 'xmltree', '--file', 'res/xml/shortcuts.xml', apk)
    if TEST_ID in manifest + shortcut or f'"{TITLE}"' not in manifest:
        raise ValueError('Preview labels or package substitutions incomplete')
    for suffix in ['apps', 'games', 'startup', 'remote']:
        if f'"{APP_ID}.{suffix}"' not in manifest:
            raise ValueError(f'Missing task affinity for {suffix}')
    for service in ['AynKeyService', 'CartiganIme', 'Inbox']:
        if f'"dev.thor.home.{service}"' not in manifest:
            raise ValueError(f'Missing service {service}')


def main():
    OUT.mkdir(exist_ok=True)
    os.environ['PATH'] = os.pathsep.join([
        str(Path(os.environ['JAVA_HOME']) / 'bin'),
        str(Path(os.environ['ANDROID_HOME']) / 'build-tools/35.0.0'),
        os.environ['PATH'],
    ])
    if REVIEW:
        key = (OUT / 'review.keystore').resolve()
    else:
        key = Path(os.environ.get('CARTIGAN_TEST_KEY', OUT / 'preview.keystore')).resolve()
    os.environ['CARTIGAN_TEST_KEY'] = str(key)
    with TemporaryDirectory(dir=OUT) as folder:
        tmp = Path(folder)
        src, builder = stage(tmp)
        subprocess.run(['bash', builder], cwd=tmp, check=True)
        apk = tmp / f'build/Cartigan-R{REV}-Test.apk'
        verify(src, apk)
        kind = 'Review' if REVIEW else 'Preview'
        target = OUT / f'Cartigan-R{REV}-{kind}.apk'
        apk.replace(target)
        print('Verified side-by-side Android app', target)


if __name__ == '__main__':
    main()
