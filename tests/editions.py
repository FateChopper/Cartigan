"""Exercise the paired theme renderer and its CSS variables in the frozen demo."""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright
out=Path('evidence/editions')
out.mkdir(parents=True,exist_ok=True)
with sync_playwright() as p:
 b=p.chromium.launch(executable_path=os.getenv('CHROME'))
 page=b.new_page(viewport={'width':750,'height':900},reduced_motion='reduce',offline=True)
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
 g=page.frame(name='cartigan-preview')
 s=page.frame(name='cartigan-stage')
 g.get_by_text('Skip setup',exact=True).click()
 s.wait_for_selector('.folio')
 names=g.evaluate('Themes.names')
 assert len(names)==31
 assert names[-9:]==['Cloud Harbor','Dusk Harbor','Sakura Local','Lantern Line','Mint Waves','Night Glass','Opal Tide','Pocket Glass','Moonlit Glass']
 assert g.evaluate('Themes.wallpapers.length')==28
 assert g.evaluate('Themes.wallpapers.slice(-5)')==names[-5:]
 assert g.evaluate('Themes.names.map(Themes.swatch)')==s.evaluate('Themes.names.map(Themes.swatch)')
 for f in (g,s):
  assert f.evaluate("""async()=>{
   const studio=['Cloud Harbor','Dusk Harbor','Cosmos','Ultraviolet','Sakura Local','Lantern Line','Mint Waves','Night Glass','Opal Tide','Pocket Glass','Moonlit Glass']
   for(const name of studio){
    const im=new Image()
    im.src=Themes.swatch(name).slice(5,-2)
    await im.decode()
    const doc=new DOMParser().parseFromString(decodeURIComponent(im.src.split(',')[1]),'image/svg+xml')
    if(!im.naturalWidth || doc.documentElement.getAttribute('viewBox')!=='0 0 1920 1080')return false
   }
   return true
  }""")
 seen=set()
 for i,name in enumerate(names):
  for f in (g,s):
   motif=f.evaluate("""name=>{
    Themes.apply(name,'','Auto',false)
    let root=document.documentElement
    if(!getComputedStyle(root).getPropertyValue('--facet'))throw Error('No theme shape')
    return root.dataset.edition
   }""",name)
   if name!='High contrast':assert f.locator('#tb-sky svg').count()==1
   if name in names[-9:]:
    # These scenes are fitted to the physical screens. Selecting the same
    # theme while moving the cursor must not rebuild the wallpaper.
    assert f.evaluate("""name=>{
     const root=document.documentElement, sky=document.querySelector('#tb-sky')
     const svg=sky.querySelector('svg'), box=svg.viewBox.baseVal
     const width=root.dataset.screen==='lower'?1240:1920
     Themes.apply(name,'','Auto',false)
     return svg===sky.querySelector('svg') && box.width===width && box.height===1080 &&
       root.dataset.wallpaper===name && sky.dataset.moving==='no' &&
       !svg.querySelector('image,script,foreignObject,filter') &&
       !svg.outerHTML.includes('NaN')
    }""",name)
  seen.add(motif)
  page.screenshot(path=out/f'{i:02d}.jpg',quality=88)
  print(i,name,motif,flush=True)
 for f in (g,s):
  assert f.evaluate("""()=>{
   const sky=document.querySelector('#tb-sky')
   Themes.apply('Pearl Mint','','Dusk Harbor',false)
   if(!sky.querySelector('svg') || document.documentElement.dataset.wallpaper!=='Dusk Harbor')return false
   const uri=URL.createObjectURL(new Blob(['<svg xmlns="http://www.w3.org/2000/svg"/>'],{type:'image/svg+xml'}))
   Themes.apply('Cloud Harbor','','Custom',false,uri,12)
   const ok=sky.querySelector('img')?.src===uri && sky.style.getPropertyValue('--dim')==='0.12'
   Themes.apply('Cloud Harbor','','Auto',false)
   URL.revokeObjectURL(uri)
   return ok && !!sky.querySelector('svg') && !sky.querySelector('img')
  }""")
 assert len(seen)==31 and not errors,errors
 b.close()
