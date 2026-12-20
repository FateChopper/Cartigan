"""Rendered Media lounge controls and hit testing. Provide single and optional dual HTML."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import os,sys
measure="""()=>{
 const root=document.querySelector('.ml'), b=[...root.querySelectorAll('button')], r=b.map(x=>x.getBoundingClientRect()), issues=[];
 const size=innerHeight>=232?44:innerHeight>=180?36:31;
 const self=(x,q)=>x.contains(document.elementFromPoint(q.x+q.width/2,q.y+q.height/2));
 const inside=q=>q.x>=-0.5&&q.y>=-0.5&&q.right<=innerWidth+.5&&q.bottom<=innerHeight+.5;
 const overlaps=(a,b)=>Math.min(a.right,b.right)>Math.max(a.left,b.left)+.5&&Math.min(a.bottom,b.bottom)>Math.max(a.top,b.top)+.5;
 const name=x=>x.getAttribute('aria-label')||x.innerText;
 b.forEach((x,i)=>{
  const q=r[i];
  if(!inside(q)||q.width<size-.1||q.height<size-.1||!self(x,q))issues.push([name(x),...[q.x,q.y,q.width,q.height].map(Math.round)]);
  for(let j=0;j<i;++j)if(overlaps(q,r[j]))issues.push([name(x),'over',name(b[j])]);
 });
 const art=root.querySelector('.ml-album').getBoundingClientRect(), title=root.querySelector('strong').getBoundingClientRect();
 if(overlaps(art,title))issues.push(['title over album']);
 if(!inside(art)||!inside(title))issues.push(['metadata bounds']);
 if(r.some(q=>overlaps(art,q)||overlaps(title,q)))issues.push(['metadata overlaps button']);
 for(const x of root.querySelectorAll('.ml-transport b'))if(!x.offsetWidth)issues.push(['missing shoulder']);
 const btn=root.querySelector('button.current');
 return [innerWidth,innerHeight,Math.round(Math.min(...r.map(q=>Math.min(q.width,q.height)))),btn?.getAttribute('aria-label')||btn?.innerText,issues]
}"""
errors=[]
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ['CHROME'])
 for file in sys.argv[1:]:
  p=b.new_page(offline=True,reduced_motion='reduce',viewport={'width':600,'height':855})
  p.set_default_timeout(4000)
  p.goto(Path(file).resolve().as_uri())
  p.evaluate("localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',music:false,theme:'Sakura Local',tourDone:true}))")
  p.reload()
  g=p.frame(name='cartigan-preview') or p
  g.locator('#home button:visible').first.wait_for()
  g.evaluate("act('media')")
  sizes=[(308,152),(320,180),(320,195),(348,196),(320,232),(320,240),(374,236),(360,300),(364,303),(400,358),(440,384),(500,420),(600,480),(960,540),(1080,960),(1280,720),(416,420),(440,540),(384,778),(390,844)] if g is p else [(390,844),(600,855),(864,1080)]
  for w,h in sizes:
   p.set_viewport_size({'width':w,'height':h})
   for swap in range(1 if g is p else 2):
    if g is not p:
     p.locator('#swap').click()
     if not g.locator('.ml-deck').count():g.evaluate("act('media')")
     g.locator('.ml-deck').wait_for()
    data=g.evaluate(measure)
    print(data,flush=True)
    if data[-1]:errors.append(data)
    if os.getenv('CAPTURE'):
     p.screenshot(path=str(Path(os.environ['CAPTURE'])/f'{"single" if g is p else "pair"}-{w}-{h}-{swap}.jpg'))
  for key,selector in [('left','[aria-label="Previous track"]'),('right','[aria-label="Play music"]'),('right','[aria-label="Next track"]'),('up','.ml-title button'),('up','.ml-head button'),('down','.ml-title button')]:
   g.evaluate("x=>receive('input',x)",key)
   assert g.locator('.ml '+selector+'.current').count()==1,(key,selector)
  g.evaluate("receive('input','x')")
  g.locator('.mr-room').wait_for()
  g.evaluate("receive('input','b')")
  g.locator('.ml-title button.current').wait_for()
  p.close()
 b.close()
assert not errors,errors
