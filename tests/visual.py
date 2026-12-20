from playwright.sync_api import sync_playwright
from pathlib import Path
import os,sys,json
out=Path('evidence/screens');out.mkdir(parents=True,exist_ok=True)
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
 page=b.new_page(viewport={'width':920,'height':1090})
 page.set_default_timeout(4000)
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.on('console',lambda m:errors.append(m.text) if m.type=='error' else None)
 page.goto(Path('Cartigan-R8-Dual.html').resolve().as_uri())
 for name,theme in [('Auto','Pearl Mint'),('Twilight Lake','Dusk'),('Cloud Picnic','Pearl Mint'),('Midnight Silk','Midnight')]:
  for swapped in (False,True):
   if name=='Auto':
    page.evaluate('(p)=>localStorage.setItem("thorbit-r3",JSON.stringify(p))',dict(tourDone=False,swapped=swapped,boot='Off'))
    page.reload()
    page.wait_for_timeout(2180)
    page.screenshot(path=out/('welcome'+str(int(swapped))+'.png'))
   page.evaluate('(p)=>localStorage.setItem("thorbit-r3",JSON.stringify(p))',dict(theme=theme,wallpaper=name,tourDone=True,swapped=swapped,boot='Off'))
   page.reload()
   grid=page.frame(name='cartigan-preview');stage=page.frame(name='cartigan-stage')
   def snap(s):
    page.wait_for_timeout(390)
    page.screenshot(path=out/(name.split()[0]+str(int(swapped))+s+'.png'))
   grid.wait_for_selector('.ld-tray')
   snap('home')
   grid.evaluate("receive('input','a')")
   snap('open')
   if name!='Midnight Silk':
    grid.evaluate("receive('input','b');receive('input','y')")
    snap('custom')
    grid.evaluate("receive('input','b');act('media')")
    snap('media')
    grid.evaluate("receive('input','b');act('quick')")
    snap('quick')
   if 'fast' in sys.argv: break
  print(name,errors,flush=True)
  if 'fast' in sys.argv:break
 assert not errors,errors
 b.close()
