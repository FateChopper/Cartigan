"""Exercise the public dual file with real pointer and key events, offline."""
from playwright.sync_api import sync_playwright, expect
from pathlib import Path
import os,sys
url=Path(sys.argv[1]).resolve().as_uri()
capture=Path(sys.argv[2]) if len(sys.argv)>2 else None
if capture:capture.mkdir(exist_ok=True,parents=True)
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.getenv('CHROME'))
 for w,h in [(1440,950),(390,844),(1280,720),(320,568),(1024,768),(768,1024),(568,320),(640,360),(844,390),(1920,1080)]:
  errors=[]
  page=b.new_page(reduced_motion='reduce',offline=True,viewport={'width':w,'height':h})
  page.on('pageerror',lambda e:errors.append(str(e)))
  page.on('request',lambda r: errors.append('network: '+r.url) if r.url.startswith(('http://','https://')) else None)
  page.set_default_timeout(3500)
  def shot(name):
   if capture:
    page.wait_for_timeout(220)
    page.screenshot(path=capture/f'{w}-{name}.jpg',quality=93)
  def bounds():
   issues=page.evaluate("""()=>{const problems=[],screens=[...document.querySelectorAll('iframe')];
   for (const n of document.querySelectorAll('header button,footer button,iframe,header h1')){
    if(n.offsetWidth===0||getComputedStyle(n).visibility==='hidden')continue;
    const r=n.getBoundingClientRect();
    if(r.left<-.75||r.right>innerWidth+.75)problems.push([n.id,r.x,r.width]);
    if(n.tagName==='IFRAME') continue;
    for(const f of screens){const b=f.getBoundingClientRect();
     if(b.width>0 && r.top<b.bottom&&r.bottom>b.top&&r.left<b.right&&r.right>b.left)problems.push([n.id,'overlap'])}
   }
   if(document.documentElement.scrollWidth>innerWidth+1)problems.push(['overflow',document.documentElement.scrollWidth]);
   return problems}""")
   assert not issues,(w,h,issues)
  page.goto(url)
  g=page.frame(name='cartigan-preview')
  s=page.frame(name='cartigan-stage')
  g.locator('.ld-folder.chosen').first.wait_for()
  expect(g.locator('#sheet')).to_be_hidden()
  expect(s.locator('#name')).to_have_text('Game Library')
  shot('start')
  bounds()
  for n in ['#grid','#stage']:
   r=page.locator(n).bounding_box()
   assert r['y']+r['height']<=h+1,(w,h,r)
  page.locator('#map-open').click()
  expect(page.locator('#keymap')).to_be_visible()
  shot('keys')
  page.keyboard.press('Escape')
  expect(page.locator('#keymap')).to_be_hidden()
  page.wait_for_timeout(40)
  page.locator('#stage').focus()
  page.keyboard.press('?')
  expect(page.locator('#keymap')).to_be_visible()
  page.keyboard.press('?')
  expect(page.locator('#keymap')).to_be_hidden()
  for target in ('#grid','#stage','#sim-ayn'):
   page.locator(target).focus()
   page.keyboard.press('m')
   expect(g.locator('section.cq')).to_be_visible()
   upper=page.locator('#grid').bounding_box()
   lower=page.locator('#stage').bounding_box()
   assert upper['y'] < lower['y'] or upper['x']+upper['width'] <= lower['x'],(w,h,upper,lower)
   page.keyboard.press('Escape')
   expect(g.locator('#sheet')).to_be_hidden()
   page.wait_for_timeout(50)
  page.locator('#zoom').click()
  shot('focus')
  bounds()
  page.locator('#swap').click()
  expect(page.locator('#swap')).to_have_attribute('aria-pressed','true')
  bounds()
  page.locator('#swap').click()
  page.locator('#zoom').click()
  page.locator('#sim-tv').click()
  expect(g.locator('.ld-tv')).to_be_visible()
  shot('tv')
  bounds()
  page.locator('#sim-tv').click()
  expect(g.locator('.ld-folder.chosen')).to_be_visible()
  if w in (1440,390):
   for label in ('Media lounge','Player lounge','Game desk','Game finder','Welcome tour'):
    g.evaluate("receive('input','start')")
    g.get_by_text(label,exact=True).first.click()
    shot(label.split()[0]+label.split()[-1])
    if label=='Media lounge':
     page.keyboard.press('x')
     expect(g.locator('.mr-deck')).to_be_visible()
     shot('records')
     page.keyboard.press('Escape')
     expect(g.locator('.ml')).to_be_visible()
    if label=='Welcome tour':
     g.get_by_text('Skip setup',exact=True).click()
    page.locator('#sim-home').click()
  assert not errors,errors
  print('PASS',w,h,'paired Home, Controls, AYN from 3 focus points, zoom, swap, dock, restore',flush=True)
  page.close()
 b.close()
