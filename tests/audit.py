"""Independent release audit for the Cartigan Test APK. Run from project root.

Requires JDK 17 and Android platform 35/build-tools 35.0.0 on PATH.
Use --artifacts-only before signoffs. This tests host artifacts, not devices.
"""
from argparse import ArgumentParser
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

APK = Path('evidence/Cartigan-R8-Test.apk')
DUAL = Path('Cartigan-R8-Dual.html')
SINGLE = Path('Cartigan-R8-Preview.html')
SOURCE = Path('app/src/main')
# Previous Test signer, verified independently on C10.
CERT = '201084acba6890a6c168f9400f522ab52edfa4ced071937cc482e56478cb3ebe'


def require(ok, problem):
    if not ok:
        raise SystemExit('AUDIT FAILED: '+problem)


def command(*args):
    return subprocess.check_output(args, text=True)


def check_hashes():
    expected = {p: sha256(p.read_bytes()).hexdigest() for p in (APK, DUAL, SINGLE)}
    lines = Path('evidence/SHA256SUMS').read_text().splitlines()
    require(sorted(lines) == sorted(f'{h}  {p}' for p,h in expected.items()),
            'manifest incomplete or frozen files changed')
    for path, digest in expected.items():
        print(digest, path)
    return expected


def check_package():
    report = command('apksigner','verify','--verbose','--print-certs', APK)
    require('Verified using v3 scheme (APK Signature Scheme v3): true' in report
            and 'Signer #1 certificate SHA-256 digest: '+CERT in report
            and 'Number of signers: 1' in report.splitlines(), 'unexpected Test signer')
    command('zipalign','-c','-P','16','4', APK)
    info = command('aapt','dump','badging', APK).splitlines()[0]
    gradle = Path('app/build.gradle').read_text()
    code = re.search(r'versionCode\s+(\d+)', gradle)[1]
    version = re.search(r"versionName\s+'([^']+)'", gradle)[1]
    require(info.startswith(f"package: name='dev.thor.cartigantest' versionCode='{code}' versionName='{version}'"),
            'Test package version mismatch')
    print('Test signer, zip alignment, package and version verified', version)
    with ZipFile(APK) as apk, TemporaryDirectory() as tmp:
        names = apk.namelist()
        require(len(names) == len(set(names)), 'duplicate APK paths')
        require(apk.testzip() is None, 'APK entry failed CRC')
        local = {p.relative_to(SOURCE).as_posix(): p for p in (SOURCE/'assets').rglob('*') if p.is_file()}
        require(local.keys() == {n for n in names if n.startswith('assets/')}, 'different assets')
        for name, path in local.items():
            require(apk.read(name) == path.read_bytes(), 'stale asset '+name)
        print(len(local), 'assets match APK bidirectionally')
        out = Path(tmp)
        for builder in ['tools/bundle.py', 'tools/dual.py']:
            command(sys.executable, builder, out)
        for preview in (SINGLE, DUAL):
            require((out/preview).read_bytes() == preview.read_bytes(), 'stale preview '+str(preview))
        print('independently bundled previews match both frozen files')
        sdk = Path(os.environ['ANDROID_HOME'])/'platforms/android-35/android.jar'
        classes = out/'classes'
        classes.mkdir()
        command('javac','--release','17','-classpath',sdk,'-d',classes,*sorted((SOURCE/'java').rglob('*.java')))
        command('jar','cf',out/'classes.jar','-C',classes,'.')
        command('d8','--lib',sdk,'--min-api','29','--output',out,out/'classes.jar')
        dex = {p.name:p for p in out.glob('*.dex')}
        require(dex and dex.keys() == {n for n in names if n.endswith('.dex')}, 'different dex files')
        for name, path in dex.items():
            require(apk.read(name) == path.read_bytes(), 'rebuilt dex differs from frozen APK '+name)
        print('independent Java compilation and dex match APK')
    return version.split('-')[-1].upper()


def check_evidence(hashes, candidate):
    teams = {
        3: ('performance', 'Android bridge state tests passed', 'Dock bridge passed'),
        4: ('hardware', 'TV host', 'Home manifest', 'Button probe passed', CERT),
        6: ('emulators', 'launcher entries, core parity', 'Dock bridge passed'),
        7: ('privacy', 'consent and storage guards present', 'Scrape now bridge passed'),
        10: ('qa', "'swapped': False", "'swapped': True"),
    }
    for number, (name,*checks) in teams.items():
        report = Path('evidence',name+'.log').read_text()
        for path, digest in hashes.items():
            require(digest in report and f'{path}: OK' in report, name+' does not verify '+str(path))
        for proof in checks:
            require(proof in report, f'{name} missing evidence {proof}')
        marker = f'Department {number} {candidate} HOST APPROVED'
        require(marker in report, 'missing signoff '+marker)
        print('Matched hashes, raw test markers and signoff for',name)
    for side in [0,1]:
        samples = json.loads(Path(f'evidence/continuity/continuity-{side}.json').read_text())
        frames = samples['frames']
        travel = [f for f in frames if f['phase']=='travel']
        seated = [f for f in frames if f['phase']=='seated']
        require(not samples['issues'] and len(travel)>=5 and seated and
                all(f['artMatches'] and f['game']=='Ember Vale' for f in travel+seated) and
                all(f['visible'] < 1 for f in seated), f'continuity failure side {side}')
        print('Checked raw continuity samples',side,len(frames),'frames',len(travel),'travel')


if __name__ == '__main__':
    parser = ArgumentParser(description=__doc__)
    parser.add_argument('--artifacts-only',action='store_true')
    args = parser.parse_args()
    hashes = check_hashes()
    candidate = check_package()
    if not args.artifacts_only:
        check_evidence(hashes, candidate)
    require(check_hashes() == hashes, 'files changed during audit')
    print('Artifact checks PASS' if args.artifacts_only else 'Systems evidence checks PASS. Human review of scope still required.')
