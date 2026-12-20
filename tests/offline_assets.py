"""Check Android asset routes, portable frame integrity, and every inline script."""
from base64 import b64decode,b64encode
from hashlib import sha256
from pathlib import Path
import re,sys
project=Path(__file__).resolve().parents[1]
assets=project/'app/src/main/assets'
files=Path(sys.argv[1]) if len(sys.argv)>1 else project
main=(assets.parent/'java/dev/thor/home/MainActivity.java').read_text()
rule=re.search(r'path.matches\("([^"]+)"\)',main)[1]
dual=(files/'Cartigan-R352-Dual.html').read_text()
single=(files/'Cartigan-R352-Preview.html').read_text()
n=0
allpaths=set()
for frame,src in [('stage','stage.html'),('grid','index.html')]:
 page=b64decode(re.search(frame+r"\.srcdoc=page\('([^']+)'\)",dual)[1],validate=True).decode()
 if frame=='grid':assert page==single
 raw=(assets/src).read_text()
 paths=re.findall('(?:href|src)="([^"]+)"',raw)+[src]
 for path in paths:
  assert re.fullmatch(rule,path) and (assets/path).is_file(),path
  allpaths.add(path)
  if path.endswith('.css'):assert '<style>'+(assets/path).read_text()+'</style>' in page,path
 assert not re.findall(r'<script src=|<link rel="stylesheet"',page)
 codes=re.findall(r'<script>(.*?)</script>',page,re.S)
 assert len(codes)==raw.count('<script src=')
 for code in codes:
  integrity=b64encode(sha256(code.encode()).digest()).decode()
  assert "'sha256-"+integrity+"'" in page
  n+=1
assert {'refinestage.css','refinegrid.css'}<=allpaths
assert 'brand.webp' in main and (assets/'brand.webp').stat().st_size>0
print('PASS',len(allpaths),'routable Android HTML, CSS and JS assets plus brand.webp,',n,'inline script hashes, matching single and grid documents')
