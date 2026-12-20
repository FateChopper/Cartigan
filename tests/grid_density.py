import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright
checks="""() => {
let failures=[];
const grid = document.querySelector('.ld-grid');
const all=Array.from(grid.children);
const buttons=[...document.querySelectorAll('.ld-tool')];
const collide=(a,b)=>Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)>1 && Math.min(a.right,b.right)-Math.max(a.left,b.left)>1;
for(let cols=grid.querySelector('.ld-slot')?3:2;cols<=6;cols++)for(let rows=1;rows<=5;rows++){
  grid.dataset.cols=cols;grid.dataset.rows=rows;
  grid.style.setProperty('--cols',cols);grid.style.setProperty('--rows',rows);
  all.forEach((b,k)=>b.style.display=k<rows*cols?'':'none');
  let err=new Set();
  for(const b of all.slice(0,rows*cols)){
    const cell=b.getBoundingClientRect();
    const im=b.querySelector('.ld-cart,.ld-file').getBoundingClientRect();
    const c=b.querySelector('.ld-caption').getBoundingClientRect();
    if(c.bottom>cell.bottom+1||im.top<cell.top-1)err.add('outside cell');
    if(c.top<im.bottom-1)err.add('self overlap');
    if(buttons.some(t=>collide(t.getBoundingClientRect(),cell)))err.add('overlaps edge target');
    if(!b.contains(document.elementFromPoint((cell.left+cell.right)/2,(cell.top+cell.bottom)/2)))err.add('blocked');
  }
  if(err.size) failures.push([cols,rows,...err]);
}
return failures
}"""
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
 p=b.new_page(viewport=dict(width=1240,height=1080),reduced_motion='reduce',offline=True)
 p.add_init_script("window.Thor={send(){},buzz(){}}")
 p.goto(Path(sys.argv[1]).resolve().as_uri())
 g=p
 p.evaluate("""receive('profile',JSON.stringify({tourDone:true,boot:'Off',eco:true})); receive('dual','true');
 receive('roms',JSON.stringify(['Alpine Rush','Ember Vale','Orbital Drift','Tropic Rally','Moonlit Harbor','Bloom Brigade','Circuit 84','Cloudbound','Bamboo Run','Deep Dive','Star Cabin','Desert Echo'].map((title,i)=>({id:'a'+i,title,system:['3DS','Switch','Dreamcast','NDS','PS2','GBA'][i%6],uri:'a'+i}))));""")
 p.locator('.ld-dual .ld-grid').wait_for(timeout=4000)
 failures=[]
 for name in ['folders','games']:
  if name=='games':g.evaluate("receive('input','a')")
  for w,h in [(1240,1080),(460,400),(390,340),(309,269),(286,249),(672,378),(320,180)]:
   p.set_viewport_size(dict(width=w,height=h))
   p.wait_for_timeout(75)
   if w in [1240,460]:p.screenshot(path=f'stress-{w}-{name}.png')
   issues=g.evaluate(checks)
   if issues:failures.append((name,w,h,issues))
   print(name,w,h,issues or 'passed',flush=True)
   g.evaluate("""()=>{const grid=document.querySelector('.ld-grid');grid.dataset.cols='3';grid.dataset.rows='2';grid.style.setProperty('--cols','3');grid.style.setProperty('--rows','2');[...grid.children].forEach(b=>b.style.display='')}""")
 b.close()
 assert not failures,failures
