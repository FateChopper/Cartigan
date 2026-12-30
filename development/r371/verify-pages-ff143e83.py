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
stem=d+'Cartigan-R371-Work-ff143e83.zip'
draft=d+'draft-ff143e83.html'
baseline=json.load(open(expected/(d+'verification-b8d40d54.json')))
files=['AUDIT_LOG.md', 'PROJECT_RULES.md', 'REQUIREMENTS.md', 'SWARM_STATUS.json', 'checklist.html', 'development/r371/Cartigan-R371-Work-0cc57cc5.zip', 'development/r371/Cartigan-R371-Work-0cc57cc5.zip.sha256', 'development/r371/Cartigan-R371-Work-51405d2d.zip', 'development/r371/Cartigan-R371-Work-51405d2d.zip.sha256', 'development/r371/Cartigan-R371-Work-b8d40d54.zip', 'development/r371/Cartigan-R371-Work-b8d40d54.zip.sha256', 'development/r371/Cartigan-R371-Work-ce14d33c.zip', 'development/r371/Cartigan-R371-Work-ce14d33c.zip.sha256', 'development/r371/Cartigan-R371-Work-df31d330.zip', 'development/r371/Cartigan-R371-Work-df31d330.zip.sha256', 'development/r371/controller-check-ce14d33c.json', 'development/r371/draft-0cc57cc5.html', 'development/r371/draft-51405d2d.html', 'development/r371/draft-b8d40d54.html', 'development/r371/draft-ce14d33c.html', 'development/r371/draft-df31d330.html', 'development/r371/folder-0cc57cc5.webp', 'development/r371/lower-51405d2d.webp', 'development/r371/lower-b8d40d54.webp', 'development/r371/lower-ce14d33c.webp', 'development/r371/lower-df31d330.webp', 'development/r371/quick-0cc57cc5.webp', 'development/r371/slot-hold-51405d2d.patch', 'development/r371/upper-51405d2d.webp', 'development/r371/upper-b8d40d54.webp', 'development/r371/upper-ce14d33c.webp', 'development/r371/upper-df31d330.webp', 'development/r371/verification-0cc57cc5.json', 'development/r371/verification-51405d2d.json', 'development/r371/verification-b8d40d54.json', 'development/r371/verification-ce14d33c.json', 'development/r371/verification-df31d330.json', 'development/r371/verify-pages-51405d2d.py', 'development/r371/verify-pages-b8d40d54.py', 'downloads/Cartigan-0.0.9-Alpha-R370.apk', 'downloads/Cartigan-0.0.9-Alpha-R370.apk.sha256', 'downloads/Cartigan-R370-Source.zip', 'downloads/Cartigan-R370-Source.zip.sha256', 'index.html', 'play.html', 'progress/0.1.0lower.webp', 'progress/0.1.0top.webp', 'progress/0.10.0lower.webp', 'progress/0.10.0top.webp', 'progress/0.11.0lower.webp', 'progress/0.11.0top.webp', 'progress/0.12.0lower.webp', 'progress/0.12.0top.webp', 'progress/0.13.0lower.webp', 'progress/0.13.0top.webp', 'progress/0.13.1lower.webp', 'progress/0.13.1top.webp', 'progress/0.13.2lower.webp', 'progress/0.13.2top.webp', 'progress/0.14.0lower.webp', 'progress/0.14.0top.webp', 'progress/0.14.1lower.webp', 'progress/0.14.1top.webp', 'progress/0.15.0lower.webp', 'progress/0.15.0top.webp', 'progress/0.16.0lower.webp', 'progress/0.16.0top.webp', 'progress/0.17.0lower.webp', 'progress/0.17.0top.webp', 'progress/0.18.0lower.webp', 'progress/0.18.0top.webp', 'progress/0.19.0lower.webp', 'progress/0.19.0top.webp', 'progress/0.2.0lower.webp', 'progress/0.2.0top.webp', 'progress/0.2.1lower.webp', 'progress/0.2.1top.webp', 'progress/0.20.0lower.webp', 'progress/0.20.0top.webp', 'progress/0.21.0lower.webp', 'progress/0.21.0top.webp', 'progress/0.22.0lower.webp', 'progress/0.22.0top.webp', 'progress/0.23.0lower.webp', 'progress/0.23.0top.webp', 'progress/0.24.0lower.webp', 'progress/0.24.0top.webp', 'progress/0.25.0lower.webp', 'progress/0.25.0top.webp', 'progress/0.3.0lower.webp', 'progress/0.3.0top.webp', 'progress/0.32.0lower.webp', 'progress/0.32.0top.webp', 'progress/0.33.0lower.webp', 'progress/0.33.0top.webp', 'progress/0.34.0lower.webp', 'progress/0.34.0top.webp', 'progress/0.35.0lower.webp', 'progress/0.35.0top.webp', 'progress/0.4.0lower.webp', 'progress/0.4.0top.webp', 'progress/0.5.0lower.webp', 'progress/0.5.0top.webp', 'progress/0.6.0lower.webp', 'progress/0.6.0top.webp', 'progress/0.7.0lower.webp', 'progress/0.7.0top.webp', 'progress/0.7.1lower.webp', 'progress/0.7.1top.webp', 'progress/0.8.0lower.webp', 'progress/0.8.0top.webp', 'progress/0.9.0lower.webp', 'progress/0.9.0top.webp', 'progress/366lower.webp', 'progress/366top.webp', 'progress/367lower.webp', 'progress/367top.webp', 'progress/368lower.webp', 'progress/368top.webp', 'progress/369lower.webp', 'progress/369top.webp', 'progress/370lower.webp', 'progress/370top.webp', 'progress/brand.webp', 'progress/classic370.webp', 'progress/index.html', 'progress/log.json', 'progress/page/progress.js', 'progress/page/progress_bg.wasm', 'progress/r366.html', 'progress/r367.html', 'progress/r368.html', 'progress/r369.html', 'progress/r370.html', 'progress/r370/index.html', 'progress/r370/log.json', 'progress/r370/progress.js', 'progress/type.css', 'site/fonts/nunito-latin-wght-normal.woff2', 'site/img/icon.png', 'site/img/icon.svg', 'site/img/lower-light.webp', 'site/img/upper-light.webp', 'site/main.js', 'site/page/page.js', 'site/page/page_bg.wasm', 'site/style.css', 'site/worlds/berry.webp', 'site/worlds/dusk.webp', 'site/worlds/hills.webp', 'site/worlds/leaf.webp', 'site/worlds/neon.webp', 'site/worlds/sea.webp', 'site/worlds/sun.webp']+[draft,d+'upper-ff143e83.webp',d+'lower-ff143e83.webp',stem,stem+'.sha256']
assert len(set(files))==len(files)==159
apk='downloads/Cartigan-0.0.9-Alpha-R370.apk'
source='downloads/Cartigan-R370-Source.zip'
minute=str(int(time.time()//60))
extra=['','progress/page/progress.js?v=46','progress/page/progress_bg.wasm?v=46','site/page/page.js?v=46','site/page/page_bg.wasm?v=46','progress/','progress/r370/','play.html?rev=370-883590a6','progress/r370.html?rev=883590a6']+['progress/r'+str(n)+'.html?v=isolated' for n in range(366,370)]+['progress/r370/log.json?t='+minute,'progress/r370/progress.js?v=ff143e83',draft,stem,apk,source]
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
  states=[d+'recovery-ff143e83.patch',d+'verify-pages-ff143e83.py','PROJECT_RULES.md','AUDIT_LOG.md','SWARM_STATUS.json',d+'verification-ff143e83.json','progress/r370/index.html','progress/r370/log.json',draft,apk,source,stem,stem+'.sha256','progress/r370/progress.js',d+'upper-ff143e83.webp',d+'lower-ff143e83.webp']
  with ThreadPoolExecutor(5) as t:rows=list(t.map(fetch,states))
  print('final state',len(rows),now());return
 if '--paths' in sys.argv:
  for f in files: assert (expected/f).is_file() or f.startswith(stem),f
  print('inventory',len(files));return
 start=now()
 with ThreadPoolExecutor(8) as t:
  rows=list(t.map(fetch,files))
  print('paths OK',len(rows),flush=True)
  urls=list(t.map(fetch,extra))
  checks=[dict(url=base+p,digest=item['actual'],document=item['path']) for p,item in zip(extra,urls)]
 report={'http':{'base':base,'method':baseline['http']['method'],'matched':len(rows),'total':len(files),'start':start,'checked':now(),'files':rows},'links':{'GET':checks,'hrefs':hrefs()}}
 P('qa/http30.json').write_text(json.dumps(report,indent=2)+'\n')
 print('HTTPS GETs',len(rows),len(checks),now())
if __name__=='__main__':main()
