"""Integration of all nine tools, native action guards and paired preview."""
import sys, os
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
targets={'find':'Game finder','shelf':'Smart shelves','desk':'Game desk','music':'Music room','journal':'Play journal','pad':'Controller lab','home':'Home style','theme':'Change theme','display':'Display studio'}
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ['CHROME'])
 for dual,path in enumerate(sys.argv[1:3]):
  page=b.new_page(offline=True,has_touch=True,reduced_motion='reduce',viewport={'width':920,'height':1100} if dual else {'width':320,'height':240})
  errors=[]
  page.on('pageerror',lambda e:errors.append(str(e)))
  page.set_default_timeout(7500)
  page.add_init_script("""if(window===top&&!localStorage.getItem('thorbit-r3'))localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',tourDone:true,music:false,motion:false,recent:['demo1','demo2'],hubTiles:['x','find','find','__proto__'],theme:'Mint Waves'}))""")
  url='https://cartigan.test/'+Path(path).name
  page.route(url,lambda route:route.fulfill(body=Path(path).read_bytes(),content_type='text/html'))
  page.goto(url)
  def grid():return page.frame(name='cartigan-preview') if dual else page.main_frame
  def stage():return page.frame(name='cartigan-stage')
  def key(k):grid().evaluate("k=>receive('input',k)",k)
  def sel(s):return grid().locator(s)
  def check(name):expect(sel('#sheet h2').first).to_contain_text(name)
  def saved():return grid().evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")
  def press(name):sel('#sheet button').get_by_text(name,exact=True).first.click()
  sel('.ld-folder.chosen').first.wait_for()
  grid().evaluate("receive('stageHub','wrong')")
  expect(sel('#sheet')).to_be_hidden()
  if dual:
   stage().locator('#object[aria-label^="Open Console hub"]').tap()
  else:sel('body').press('h')
  check('Console hub')
  for w,h in ([(920,1100)] if dual else [(320,240),(414,360),(660,510),(1080,750),(1920,1080),(390,820)]):
   page.set_viewport_size(dict(width=w,height=h))
   page.wait_for_timeout(110)
   layout=sel('.deck20').evaluate("""s=>({horizontal:s.scrollWidth-s.clientWidth,vertical:s.scrollHeight-s.clientHeight,buttons:s.querySelectorAll('[data-tool]').length,cut:[...s.querySelectorAll('[data-tool] span')].filter(n=>n.scrollWidth-n.clientWidth>2).map(n=>n.textContent)})""")
   assert layout['horizontal']<=2 and layout['buttons']==9 and not layout['cut'],(w,h,layout)
   if w!=390:assert layout['vertical']<=3,(w,h,layout)
  for tool,title in targets.items():
   sel('[data-tool="'+tool+'"]').click()
   check(title)
   if dual and tool=='desk':
    key('right')
    expect(stage().locator('#name')).to_have_text('Ember Vale')
    grid().evaluate("receive('battery','55')")
    expect(stage().locator('#name')).to_have_text('Ember Vale')
   key('b')
   check('Console hub')
   expect(sel('.deck20 .current')).to_have_attribute('data-tool',tool)
  key('b')
  key('start');key('down');key('x');check('Console hub')
  key('b');check('Settings')
  expect(sel('.current span').first).to_have_text('Appearance')
  key('b')
  if dual:
   key('swap')
   stage().locator('#object[aria-label^="Open Console hub"]').click()
  else:key('hub')
  key('x');key('right');key('a')
  check('Arrange hub')
  key('b')
  expect(sel('[data-tool]').first).to_have_attribute('data-tool','find')
  key('x');key('right');key('a');key('start')
  assert saved()['hubTiles'][:2]==['shelf','find']
  page.wait_for_timeout(350)  # Let the file-origin storage service finish the last write.
  page.reload()
  sel('.ld-folder.chosen').first.wait_for()
  if dual:page.locator('#hub-mark').click()
  else:key('hub')
  expect(sel('[data-tool]').first).to_have_attribute('data-tool','shelf')
  expect(sel('.deck-lead')).to_contain_text('Ember Vale')
  key('r')
  expect(sel('.deck-lead')).to_contain_text('Orbital Drift')
  sel('.deck-lead').click()
  expect(sel('#sheet')).to_be_hidden()
  grid().wait_for_function("JSON.parse(localStorage.getItem('thorbit-r3')).recent[0]==='demo2'")
  assert not errors,errors
  print('PASS', 'dual' if dual else 'single','nine tool roundtrips, grid, focus, stale tap, reorder, reload, launch')
  page.close()
 b.close()
