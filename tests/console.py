"""Exercise real controller, touch and live native count paths in an offline Chromium host."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright

out=Path('evidence/console')
out.mkdir(exist_ok=True,parents=True)
bounds="""() => {
  const q=document.querySelector('section.cq');
  const shown=[...q.querySelectorAll('button')].filter(b=>b.offsetWidth);
  const issue=[];
  if(q.querySelectorAll('.cq-controls button:not([hidden])').length!==4)issue.push('bank size');
  const edge=document.querySelector('.ld-tv')?parseInt(getComputedStyle(document.documentElement).getPropertyValue('--tv-inset'))*Math.min(innerWidth,innerHeight)*.01:0;
  for(const el of shown){
    const b=el.getBoundingClientRect();
    if(Math.min(b.x,b.y,innerWidth-b.right,innerHeight-b.bottom)<edge-1)issue.push('unsafe '+el.innerText);
    if(!el.contains(document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)))issue.push('blocked '+el.innerText);
    for(const n of el.children){
      const r=n.getBoundingClientRect();
      if(!r.width)continue;
      if(r.top<b.top-1||r.bottom>b.bottom+1||r.left<b.left-1||r.right>b.right+1)issue.push('overflow '+el.innerText);
    }
  }
  if(q.querySelector('.cq-bell').getBoundingClientRect().right<innerWidth*.8)issue.push('bell');
  if(!shown.some(b=>b.classList.contains('current')))issue.push('focus');
  return issue;
}"""
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
 errors=[]
 for w,h in [(864,1080),(390,844),(1366,768)]:
  p=b.new_page(viewport=dict(width=w,height=h),offline=True,reduced_motion='reduce')
  p.set_default_timeout(3500)
  p.on('pageerror',lambda e:errors.append(str(e)))
  p.goto(Path('Cartigan-R8-Dual.html').resolve().as_uri()+'#setup')
  g=p.frame(name='cartigan-preview')
  g.get_by_text('Skip setup',exact=True).click()
  key=lambda k:g.evaluate("k=>receive('input',k)",k)
  key('a');key('right')
  selected=lambda:g.locator('.ld-slot.chosen').get_attribute('data-id')
  original=selected()
  def top():
   return p.locator('#grid').bounding_box()['y']<p.locator('#stage').bounding_box()['y']
  for side in [False,True]:
   assert side==top()
   p.locator('#sim-ayn').click()
   assert top() and p.locator('#swap').get_attribute('aria-pressed')==str(side).lower()
   assert g.locator('.cq').is_visible()
   for n in range(3):
    assert not (issues:=g.evaluate(bounds)),(w,side,n,issues)
    if w==864:p.screenshot(path=out/f'panel-{side}-{n}.png')
    key('r')
   key('down');key('up');key('up')
   assert g.locator('.cq-bell.current').count()
   assert g.locator('.cq-bell span').is_visible()
   key('a')
   assert g.locator('.cq-inbox').is_visible() and top()
   key('b')
   assert g.locator('.cq-bell.current').count()
   key('down');key('down')
   assert g.locator('.current').inner_text().startswith('Bluetooth')
   key('x')
   assert g.locator('.cq-inbox').is_visible() and top()
   key('b')
   assert g.locator('.current').inner_text().startswith('Bluetooth')
   key('b')
   assert top()==side and selected()==original
   key('quick');key('y')
   assert top()!=side and selected()==original and g.locator('#sheet').is_hidden()
  key('quick')
  p.locator('#sim-tv').click()
  assert not g.locator('.cq-foot button').first.is_visible()
  for _ in range(3):key('down')
  key('down');assert g.locator('.cq-foot button.current').inner_text().startswith('Back')
  key('y');assert g.locator('.cq').is_visible()
  p.locator('#sim-tv').click()
  key('b')
  assert not top() and selected()==original
  key('y')
  assert g.locator('#sheet').is_visible() and not g.locator('.cq').count()
  print(w,'paired quick routing, swap, notifications return, dock, selection and Y isolation passed',flush=True)
  p.close()
 p=b.new_page(viewport=dict(width=960,height=540),reduced_motion='reduce',offline=True)
 p.on('pageerror',lambda e:errors.append(str(e)))
 p.add_init_script("""window.calls=[]; window.Thor={send:(name,json)=>{const v=JSON.parse(json);calls.push([name,v]);if(name==='quickSurface'&&v.open)receive('quickReady',v.ticket);},buzz(){}};
 window.key=k=>receive('input',k);""")
 p.goto(Path('Cartigan-R8-Preview.html').resolve().as_uri())
 p.evaluate("""receive('profile',JSON.stringify({tourDone:true,boot:'Off',tvInset:6}));receive('dual','true');key('quick');""")
 assert p.evaluate("calls.some(([s,v])=>s==='quickSurface'&&v.open)")
 p.evaluate("receive('alertCount','7');receive('tileStates','On|Off')")
 assert p.locator('.cq-bell small').inner_text()=='7'
 p.evaluate("key('r');key('a')")
 assert p.evaluate("calls.filter(([s])=>s==='quickSurface').length===1")
 assert p.locator('.cq-bell small').inner_text()=='7'
 p.evaluate("receive('dock','true');receive('alertCount','99')")
 assert p.locator('.cq-bell small').is_hidden()
 for w,h in [(390,600),(640,640),(960,540),(640,360),(1280,720),(1920,1080),(1024,768),(320,480)]:
  p.set_viewport_size(dict(width=w,height=h))
  for n in range(3):
   p.evaluate("key('r')")
   assert not (issues:=p.evaluate(bounds)),(w,n,issues)
 p.evaluate("key('x');key('b')")
 assert p.evaluate("!calls.some(([s])=>s==='inbox')&&calls.filter(([s,v])=>s==='quickSurface'&&!v.open).length===1")
 assert not errors,errors
 print('Mock native bridge, TV privacy, one open/close pair and safe bounds passed')
 b.close()
