"""Click TV dock and undock in the portable preview. Hardware checks are separate."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import os
out=Path('evidence/tv')
out.mkdir(parents=True,exist_ok=True)
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
 for w,h in [(1366,768),(390,844),(864,1080)]:
  p=b.new_page(viewport={'width':w,'height':h},reduced_motion='reduce')
  p.set_default_timeout(4500)
  errors=[]
  p.on('pageerror',lambda e:errors.append(str(e)))
  p.goto(Path('Cartigan-R8-Dual.html').resolve().as_uri()+'#setup')
  g=p.frame(name='cartigan-preview')
  g.get_by_text('Skip setup',exact=True).click()
  dock=p.locator('#sim-tv')
  swap=p.locator('#swap')
  def snap(label):
   p.wait_for_timeout(180)
   p.screenshot(path=out/f'{w}-{label}.png',full_page=True)
  for rev in [False,True]:
   if rev:swap.click()
   dock.click()
   g.locator('.ld-tv').wait_for()
   assert swap.is_disabled() and not p.locator('#stage').is_visible()
   assert g.locator('.ld-hero-action').is_visible()
   if not rev:snap('folders')
   g.locator('.ld-hero-action').click()
   g.locator('.ld-slot.chosen').wait_for()
   g.evaluate("receive('input','right')")
   chosen=g.locator('.ld-slot.chosen').get_attribute('data-id')
   if not rev:snap('games')
   assert g.locator('.ld-hero-action').get_attribute('aria-label')=='Launch '+g.locator('.ld-slot.chosen').get_attribute('aria-label')
   dock.click()
   g.locator('.ld-dual').wait_for()
   assert swap.is_enabled() and swap.get_attribute('aria-pressed')==str(rev).lower()
   assert g.locator('.ld-slot.chosen').get_attribute('data-id')==chosen
   dock.click()
   g.locator('.ld-tv').wait_for()
   assert g.locator('.ld-slot.chosen').get_attribute('data-id')==chosen
   g.locator('.ld-hero-action').click()
   g.get_by_text('Preview only',exact=False).wait_for()
   dock.click()
   p.locator('#sim-home').click()
   g.locator('.ld-folders').wait_for()
   assert not errors,errors
   print(w,h,'swap',rev,'passed',flush=True)
  p.close()
 b.close()
