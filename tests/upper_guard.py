"""Simulate out-of-order Android target-display acknowledgements. No device I/O."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path=os.environ.get("CHROME"))
 page=browser.new_page(reduced_motion='reduce',offline=True,viewport=dict(width=620,height=540))
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.add_init_script("""window.requests=[];
 window.Thor={send(cmd,body){if(cmd==='quickSurface')requests.push(JSON.parse(body))},buzz(){}};
 window.key=k=>receive('input',k);""")
 page.goto(Path(sys.argv[1]).resolve().as_uri())
 for swap in [False,True]:
  page.evaluate("""swapped=>{
    receive('profile',JSON.stringify({tourDone:true,swapped,boot:'Off',music:false}));
    receive('dual','true');
    receive('roms','[]');
  }""",swap)
  page.wait_for_selector('#home button')
  panel=page.locator('section.cq')
  for source in ["key('quick')","act('quick')","key('start');[...sheet.querySelectorAll('button')].find(b=>b.querySelector('span')?.innerText==='Quick panel').click()"]:
   ticket=page.evaluate(source+";requests.at(-1).ticket")
   page.wait_for_timeout(70)
   assert not panel.count()
   page.evaluate("t=>receive('quickDenied',t)",ticket)
   assert not panel.count()
   page.evaluate("receive('homePressed','')")
   ticket2=page.evaluate("key('quick');requests.at(-1).ticket")
   assert ticket2!=ticket and ticket2
   page.evaluate("t=>receive('quickReady',t)",ticket)
   assert not panel.count()
   page.evaluate("t=>receive('quickReady',t)",ticket2)
   assert panel.is_visible()
   page.evaluate("t=>receive('quickDenied',t)",ticket2)
   assert not panel.count()
  for k in ["key('b')","key('quick')","receive('homePressed','')","receive('pause','');receive('resume','')"]:
   page.evaluate("key('quick');window.t=requests.at(-1).ticket;"+k+";receive('quickReady',window.t)")
   assert not panel.count() and page.evaluate("!requests.at(-1).open")
  for action in ['quickDenied','pause']:
   page.evaluate("""() => {
     key('quick');
     window.ticket=requests.at(-1).ticket;
     receive('quickReady',ticket);
     key('r3');key('select');
     window.oldPad=document.querySelector('section.cq-keys input');
   }""")
   assert page.locator('.cq-keys input').is_visible()
   page.evaluate("action => receive(action, ticket)",action)
   assert not page.locator('section.cq,section.cq-inbox,section.cq-keys').count()
   assert page.evaluate("!requests.at(-1).open")
   page.evaluate("""action => {
     if(action==='pause')receive('resume','');
     oldPad.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));
     receive('quickReady',ticket);
   }""",action)
   assert page.locator('#sheet').is_hidden()
  print('Keyboard release and stale submit passed. Swapped',swap)
  print('Upper confirmation, denied display, stale ack, Back, toggle, Home and pause passed. Swapped',swap)
 assert not errors,errors
 browser.close()
