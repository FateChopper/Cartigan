"""Exercise the nested launch picker and manual replay from Settings on simulated displays."""
from playwright.sync_api import sync_playwright
from pathlib import Path
import sys,os
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.getenv("CHROME"))
 for w,h in [(390,844),(864,1080),(1366,768)]:
  p=b.new_page(viewport=dict(width=w,height=h),offline=True,reduced_motion="reduce")
  p.set_default_timeout(3200)
  p.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
  g=p.frame(name="cartigan-preview")
  def key(k):g.evaluate("k=>receive('input',k)",k)
  def press(s):g.get_by_text(s,exact=True).click()
  def check():
   state=lambda:g.evaluate("()=>[sheet.hidden,sheet.querySelector('h2')?.textContent,sheet.querySelector('button.current')?.innerText]")
   original=state()
   assert not original[0] and original[1]
   for action in ['swap','home','quick','pointer']:
    if action=='home': g.evaluate("receive('homePressed','')")
    elif action=='pointer':p.locator('#swap').click()
    else:key(action)
    assert state()==original,(w,action,original,state())
  for mode in ['first','replay']:
   if mode=='replay':
    key('start');press('Welcome tour')
   for s in ['Get started','Continue','Continue','Emulator defaults']:press(s)
   key('down');check()
   g.get_by_text('Game Boy Advance · 2',exact=True).click()
   check()
   press('RetroArch core');key('down');check()
   for title in ['RetroArch core','Game Boy Advance','Default launchers']:
    assert title in g.locator('#sheet h2').inner_text()
    key('b')
   assert g.locator('#sheet h2').inner_text()=='Ready to play'
   press('Open Home')
   key('start');key('swap')
   assert g.locator('#sheet').is_hidden()
   print(w,mode,'nested list, editor, core picker, Home, Quick, both swaps and cleanup passed',flush=True)
  p.close()
 b.close()
