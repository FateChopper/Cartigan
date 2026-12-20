"""Use the normal unsigned assembly for both installs in the disposable Android test."""
from pathlib import Path
import runpy
import sys

lab = Path(sys.argv[1])
last = None
for revision, root in [(355, Path('build/alpha004')), (356, Path.cwd())]:
    builder = runpy.run_path(str(root / 'tools/build-preview.py'))
    builder['require'](builder['REV'] == revision, 'Unexpected VM input revision')
    src, apk = builder['stage'](lab / str(revision))
    check = builder['CHECK']
    check['check_archive'](src, apk, builder['CONFIG'])
    check['check_manifest']('aapt2', apk, src, builder['CONFIG'])
    current = builder['metadata'](apk)
    if last:
        builder['check_upgrade'](last, current)
    last = current
