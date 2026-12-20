"""Deliberately remove support for several CSS features. Not a real WebView run."""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright
preview=Path(sys.argv[1] if len(sys.argv)>1 else 'Cartigan-R8-Preview.html')
out=Path('evidence/legacy');out.mkdir(parents=True,exist_ok=True)
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.getenv('CHROME'))
 p=b.new_page(viewport={'width':960,'height':540},reduced_motion='reduce',offline=True)
 p.set_default_timeout(4500)
 errors=[]
 p.on('pageerror',lambda e:errors.append(str(e)))
 p.add_init_script("""const test=CSS.supports.bind(CSS);
 CSS.supports=(...args)=>!args.some(x=>/color-mix|cqw|cqh|:has/.test(x))&&test(...args);
 localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',tourDone:true}))""")
 p.goto(preview.resolve().as_uri())
 p.evaluate("""() => {for (const s of document.querySelectorAll('style')) {
   s.textContent=s.textContent.replaceAll('color-mix(', 'unsupported-color(').replaceAll(':has(', ':no-has(')
    .replaceAll('cqw','noqueryw').replaceAll('cqh','noqueryh').replaceAll('@container','@noquery');
 }}""")
 for w,h,dock in [(960,540,False),(827,720,False),(390,600,True),(1280,720,True)]:
  p.set_viewport_size(dict(width=w,height=h))
  p.evaluate("s=>receive('dock',s)",str(dock).lower())
  def key(k):p.evaluate("k=>receive('input',k)",k)
  def snap(name):
   p.wait_for_timeout(220)
   p.screenshot(path=out/f'{w}-{name}.png')
  snap('folders')
  sizes=p.locator('.ld-folder .ld-file').evaluate_all("""els=>els.map(e=>[e.offsetWidth,e.offsetHeight])""")
  print(w,h,dock,'folder bounds',sizes,flush=True)
  assert sizes and all(min(size)>14 for size in sizes)
  key('a')
  if w==960:key('right')
  snap('games')
  assert p.locator('.ld-slot.chosen').get_attribute('aria-label')=='Ember Vale'
  assert p.locator('.ld-workspace.is-open').evaluate("el=>[el,el.querySelector('.ld-grid')].some(node=>node&&getComputedStyle(node).backgroundColor.startsWith('rgb('))")
  key('quick')
  for i in range(3):
   snap('quick'+str(i))
   assert p.locator('.cq-controls button:visible i').evaluate_all("""els=>els.length===4 && els.every(e=>getComputedStyle(e).backgroundColor.startsWith('rgb('))""")
   assert p.locator(".cq").evaluate("el=>getComputedStyle(el).backgroundColor.startsWith('rgb(')")
   key('r')
  key('b');key('b')
 assert not errors,errors
 print('Legacy feature simulation passed')
 b.close()
