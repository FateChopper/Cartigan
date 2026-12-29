"""From a lab directory with a clean checkout at repo/, run with Python 3 and curl.
The site now loads progress/page/progress.js and its matching WASM file.
It resolves the document base element when following links. Use an empty qa/ output folder.
Downloads local copies for SHA-256 checks. It never signs code or changes the checkout.
"""
from pathlib import Path as P
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime,timezone
import hashlib,json,time,sys,subprocess,re,os
from urllib.parse import urljoin
base='https://fatechopper.github.io/Cartigan/'
expected=P('repo')
out=P('qa/live')
d='development/r371/'
stem=d+'Cartigan-R371-Work-b8d40d54.zip'
draft=d+'draft-b8d40d54.html'
baseline=json.load(open(expected/(d+'verification-51405d2d.json')))
files=[r['path'] for r in baseline['http']['files']]+[d+'verification-51405d2d.json',d+'verify-pages-51405d2d.py',d+'slot-hold-51405d2d.patch',draft,d+'upper-b8d40d54.webp',d+'lower-b8d40d54.webp',stem,stem+'.sha256']
files=list(dict.fromkeys([x for x in files if x!="progress/progress.js"]+['progress/page/progress.js', 'progress/page/progress_bg.wasm', 'site/page/page.js', 'site/page/page_bg.wasm', 'site/style.css', 'progress/brand.webp', 'site/img/icon.svg', 'site/img/icon.png', 'site/fonts/nunito-latin-wght-normal.woff2', 'site/worlds/hills.webp', 'site/worlds/sea.webp', 'site/img/upper-light.webp', 'site/img/lower-light.webp', 'site/worlds/leaf.webp', 'site/worlds/berry.webp', 'site/worlds/sun.webp', 'site/worlds/neon.webp', 'site/worlds/dusk.webp', 'site/main.js', 'progress/type.css', 'progress/0.32.0lower.webp', 'progress/0.32.0top.webp', 'progress/0.33.0lower.webp', 'progress/0.33.0top.webp', 'progress/0.34.0lower.webp', 'progress/0.34.0top.webp', 'progress/0.35.0lower.webp', 'progress/0.35.0top.webp']))
assert len(set(files))==len(files)==147
apk='downloads/Cartigan-0.0.9-Alpha-R370.apk'
source='downloads/Cartigan-R370-Source.zip'
minute=str(int(time.time()//60))
extra=['','progress/page/progress.js?v=38','progress/page/progress_bg.wasm?v=38','site/page/page.js?v=38','site/page/page_bg.wasm?v=38','progress/','progress/r370/','play.html?rev=370-883590a6','progress/r370.html?rev=883590a6']+['progress/r'+str(n)+'.html?v=isolated' for n in range(366,370)]+['progress/r370/log.json?t='+minute,'progress/r370/progress.js?v=b8d40d54',draft,stem,apk,source]
def sha(b):return hashlib.sha256(b).hexdigest()
def now():return datetime.now(timezone.utc).isoformat(timespec='seconds')
def fetch(r):
 url=base+r; name=r.split('?')[0];name+='index.html' if not name or name.endswith('/') else ''
 assert (expected/name).is_file(),name
 goal=sha((expected/name).read_bytes())
 for k in range(3):
  x=subprocess.run(['curl','-sSL','--max-time','80','--retry','1','-w','%{http_code}',url],capture_output=True)
  body=x.stdout[:-3]
  row={'path':name,'code':x.stdout[-3:].decode('ascii','replace'),'actual':sha(body)}
  if not x.returncode and row['code']=='200' and goal==row['actual']:
   path=out/name;path.parent.mkdir(exist_ok=True,parents=True);path.write_bytes(body)
   return row
  print('mismatch',url,k,row,'expected',goal,flush=True)
  time.sleep(3+k*4)
 raise RuntimeError(url)
def hrefs():
 table={}
 for f in ['index.html','play.html','progress/index.html','progress/r370/index.html','progress/r370.html',draft]:
  b=re.search(r'<base\s+href="([^"]+)"',(out/f).read_text())
  linkbase=urljoin(base+f,b[1]) if b else base+f
  href=[urljoin(linkbase,x) for x in re.findall(r'<a\s+[^>]*?href="([^"]{1,180})"',(out/f).read_text())]
  assert base+apk in href,(f,'apk')
  if f in ('index.html','progress/index.html'):
   assert base+'play.html?rev=370-883590a6' in href and not any('rev=380-' in x for x in href),f
  if f.endswith('index.html'):assert base+source in href,(f,'source')
  if f=='progress/r370/index.html':assert base+draft in href and base+stem in href
  table[f]=[x for x in href if x.startswith(base) and any(w in x for w in ['R370','r370','development/r371','play.html'])]
 assert (out/'play.html').read_bytes()==(out/'progress/r370.html').read_bytes()
 for f in (stem,apk,source): assert sha((out/f).read_bytes())==(out/(f+'.sha256')).read_text().split()[0],f
 return table
def main():
 if '--state' in sys.argv:
  states=[d+'verify-pages-b8d40d54.py','PROJECT_RULES.md','AUDIT_LOG.md','SWARM_STATUS.json',d+'verification-b8d40d54.json','progress/r370/index.html','progress/r370/log.json',draft,apk,source,stem]
  with ThreadPoolExecutor(5) as t:rows=list(t.map(fetch,states))
  print('final state',len(rows),now());return
 if '--paths' in sys.argv:
  for f in files: assert (expected/f).is_file() or f.startswith(stem),f
  print('inventory',len(files));return
 start=now()
 with ThreadPoolExecutor(6) as t:
  rows=list(t.map(fetch,files))
  print('paths OK',len(rows),flush=True)
  urls=list(t.map(fetch,extra))
  checks=[dict(url=base+p,digest=item['actual'],document=item['path']) for p,item in zip(extra,urls)]
 report={'http':{'base':base,'method':baseline['http']['method'],'matched':len(rows),'total':len(files),'start':start,'checked':now(),'files':rows},'links':{'GET':checks,'hrefs':hrefs()}}
 P('qa/http29.json').write_text(json.dumps(report,indent=2)+'\n')
 print('HTTPS GETs',len(rows),len(checks),now())
if __name__=='__main__':main()
