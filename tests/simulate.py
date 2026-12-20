"""Click the actual preview controls, including while the touch layout is active."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
 for width,height in [(390,844),(864,1080),(1366,768)]:
  p=b.new_page(viewport=dict(width=width,height=height),reduced_motion='reduce')
  p.set_default_timeout(4000)
  errors=[]
  p.on('pageerror',lambda e:errors.append(str(e)))
  p.goto(Path('Cartigan-R8-Dual.html').resolve().as_uri()+'#setup')
  g=p.frame(name='cartigan-preview')
  g.get_by_text('Skip setup',exact=True).click()
  for swap in [False,True]:
   if swap:p.locator('#swap').click()
   g.evaluate("receive('input','start')")
   g.get_by_text("Displays & controls",exact=True).click()
   g.get_by_text("Test AYN button",exact=True).click()
   g.get_by_text("Cancel test",exact=True).wait_for()
   p.locator("#sim-ayn").click()
   g.get_by_text("Simulated input only",exact=True).wait_for()
   p.locator("#sim-home").click()
   p.locator('#sim-ayn').click()
   g.locator('section.cq').wait_for()
   p.locator('#sim-home').click()
   assert g.locator('#sheet').is_hidden()
   g.evaluate("receive('input','a');receive('input','right')")
   g.locator('.ld-slot.chosen').wait_for()
   choice=g.locator('.ld-slot.chosen').get_attribute('data-id')
   p.locator('#sim-home').click()
   g.locator('.ld-folders').wait_for()
   g.evaluate("receive('input','a')")
   assert g.locator('.ld-slot.chosen').get_attribute('data-id')==choice
   p.locator('#sim-home').click()
   assert p.locator('#swap').get_attribute('aria-pressed')==str(swap).lower()
   assert not errors,errors
   print(width,height,swap,'passed',flush=True)
  p.close()
 b.close()
