"""Recreate the January 1 Classic working tree from an intact main checkout.

Run python development/r371/restore-f752d1d9.py NEW_DIRECTORY with Python
3.10+ and GNU patch. Creates NEW_DIRECTORY/Cartigan only in a new directory.
No network, signing, installation, release, or changes to the main checkout.
"""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
root = here.parents[1]
records = [
    ('verification-ff143e83.json','37401f6aaf8567ce554fb4a03036e584e9fe7bf861a1e4cf4d64ef42c18cf7da'),
    ('regression-ff143e83.json','95f89073bbeff89b4cd37d006736e06f841b086e7f48ef83e07f37465ab6c313'),
    ('verification-5b984ad3.json','3be66bc096a3f4cfcff4898275d0879b433b49680d784ffce2da4d4f89e0a819'),
    ('inputs-0884b6b4.json','82e344ce97f90b27543b39aee591a692d63677a8c95c8eb1dd2064846af69b60'),
    ('inputs-f752d1d9.json','87491e24d0081e1879fac4cd4b42711a7d3735ea614bbf2ee6fcce4d0afc8c4e'),
]
archive = here / 'Cartigan-R371-Work-ff143e83.zip'

def checked(path, expected):
    value = path.read_bytes()
    if sha256(value).hexdigest()!=expected:
        raise SystemExit('Unexpected bytes in '+str(path))
    return value

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination',type=Path)
    dest=parser.parse_args().destination.resolve()
    if dest.exists() or root in dest.parents:
        raise SystemExit('Select a new directory outside this checkout.')
    if not shutil.which('patch'):
        raise SystemExit('GNU patch is required.')
    orig,follow,first,last,wake=[json.loads(checked(here/p,h)) for p,h in records]
    checked(archive,'9e4452a61f5f5c151f9bdb52f792051fe300d14a47c80aece290c370715943e6')
    dest.mkdir(parents=True)
    source=dest/'Cartigan'
    with ZipFile(archive) as z:
        for info in z.infolist():
            if not (dest/info.filename).resolve().is_relative_to(source):
                raise SystemExit('Unexpected archive path')
        z.extractall(dest)
    def verify(exports):
        subprocess.run([sys.executable,'tools/export.py'],cwd=source,check=True)
        for path,digest in exports.items():
            if path=='build/web/site.html':
                checked(here/'draft-ff143e83.html',digest)
            else:
                checked(source/path,digest)
        print('Verified Dual',exports['build/web/Cartigan-R371-Dual.html'],flush=True)
    verify(orig['archiveRebuild'])
    for name in ['PROJECT_RULES.md','AUDIT_LOG.md','SWARM_STATUS.json']:
        shutil.copyfile(root/name,source/name)
    for change in [orig['continuation'],follow['pending'],first['pending'],last,wake]:
        for spec in change['patchesInOrder']:
            parent=root if spec['from']=='main' else source
            patch=checked(parent/spec['path'],spec['sha256'])
            subprocess.run(['patch','--batch','--forward','--fuzz=0','-p1'],
                           cwd=source,input=patch,check=True)
        for path,digest in change['inputs'].items():
            checked(source/path,digest)
        verify(change['exports'])
    print('Rebuilt the unsigned Classic working source. Acceptance tests are separate.')

if __name__=='__main__':
    main()
