"""Fast per-revision static checks for the Cartigan Android sources.
Run alongside the Playwright checks. These do not install or run an APK.
"""
import re
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent / 'Cartigan'
if not (ROOT / 'app').is_dir():
    ROOT = Path(__file__).resolve().parents[1]
A = '{http://schemas.android.com/apk/res/android}'

def require(ok, message):
    if not ok:
        raise AssertionError('Android review: ' + message)

def review(page, grid, rev):
    rev = int(str(rev).lstrip('Rr'))
    patch = rev - 349 if rev < 353 else max(4, rev - 351)
    version, code = (f'0.0.{patch}-alpha' if rev >= 350 else f'{rev}.0-test-r{rev}'), rev + 21
    main = ROOT / 'app/src/main'
    java = main / 'java/dev/thor/home'
    gradle = (ROOT / 'app/build.gradle').read_text()
    builder = (ROOT / 'tools/build-debug.sh').read_text()
    config = dict(re.findall(r"""^\s*(versionCode|versionName|namespace|applicationId|minSdk|targetSdk|compileSdk)\s+['"]?([\w.-]+)""",gradle, re.M))
    expected = dict(versionCode=str(code), versionName=version, namespace='dev.thor.home',
                    applicationId='dev.thor.cartiganpreview316', minSdk='29', targetSdk='35', compileSdk='35')
    require(config == expected, f'Gradle mismatch {config} vs {expected}')
    for token in [f'--version-code {code} ', f'--version-name {version} ',
                  '--rename-manifest-package dev.thor.cartiganpreview316 ', '--min-sdk-version 29 ', '--target-sdk-version 35 ']:
        require(token in builder, f'missing build flag or name {token}')
    require(f'Cartigan • R{rev} ' in (main/'assets/index.html').read_text(), 'embedded HTML version mismatch')
    require(f'Cartigan-R{rev}-Alpha' in (ROOT/'.github/workflows/android.yml').read_text(), 'CI version mismatch')
    manifest = ET.parse(main/'AndroidManifest.xml')
    app = manifest.find('application')
    require(app.get(A+'usesCleartextTraffic') == app.get(A+'allowBackup') == 'false', 'application flags')
    activities = {s.get(A+'name'): s for s in app.findall('activity')}
    launcher = activities['.MainActivity']
    orientation = launcher.get(A+'screenOrientation')
    require(orientation in ('sensorLandscape', 'landscape', 'userLandscape'), 'launcher is not landscape')
    categories = {s.get(A+'name') for s in launcher.findall('intent-filter/category')}
    require({'android.intent.category.HOME','android.intent.category.LAUNCHER'} <= categories, 'missing launcher intent')
    for name in ['.PocketActivity', '.GamesActivity', '.RemoteActivity']:
        require(activities[name].get(A+'exported') == 'false', f'activity exported {name}')
    permissions = {s.get(A+'name') for s in manifest.findall('uses-permission')}
    known = {'android.permission.' + p for p in ('ACCESS_WIFI_STATE','INTERNET','VIBRATE','WRITE_SETTINGS','MODIFY_AUDIO_SETTINGS','REQUEST_INSTALL_PACKAGES')}
    require(permissions <= known, 'new permission needs review ' + str(permissions-known))
    actual = {s.get(A+'targetPackage') for s in ET.parse(main/'res/xml/shortcuts.xml').iter('intent')}
    require(actual == {config['applicationId']}, f'bad shortcut package {actual}')
    activity = (java/'MainActivity.java').read_text()
    hardware = (java/'Hardware.java').read_text()
    compact = re.sub(r'\s+', '', activity)
    docks = compact.count('emit("dock",Boolean.toString(docked||hardware.externalDisplay))')
    require(docks >= 2, 'dock state not sent on startup and display change')
    require('Display.FLAG_PRIVATE' in hardware and 'Display.STATE_OFF' in hardware and 'Display.FLAG_PRESENTATION' in hardware, 'display selection controls')
    require('w==1240&&h==1080' in re.sub(r'\s+','',hardware), 'lower panel identification')
    webViews = compact.count('setJavaScriptEnabled(true)')
    require(webViews >= 2 and all(compact.count(call) >= webViews for call in (
        'setAllowFileAccess(false)', 'setAllowContentAccess(false)', 'setWebViewClient(localClient())')), 'WebView isolation')
    if 'new CompanionDesk(' in hardware:
        require((java/'CompanionDesk.java').exists(), 'unresolved CompanionDesk')
    return dict(scope='source', versionCode=code, orientation=orientation, dockRoutes=docks,
                permissions=len(permissions), webViews=webViews, activities=len(activities))

if __name__ == '__main__':
    import sys
    print(review(None, None, sys.argv[1]))
