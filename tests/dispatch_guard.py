"""Offline Chromium lifecycle double. No guest, real game, roles or firmware."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import os
ROOT=Path(__file__).resolve().parents[1]
bridge=(ROOT/'tests/dock_bridge.py').read_text().split('page.add_init_script("""')[1].split('""")')[0]
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
 for mode in ('full','off','eco','reduced'):
  for swap in (True,False):
   p=browser.new_page(viewport=dict(width=960,height=540),offline=True,reduced_motion='reduce' if mode=='reduced' else 'no-preference')
   errors=[]
   p.on('pageerror',lambda e:errors.append(str(e)))
   p.add_init_script(bridge)
   p.goto((ROOT/'Cartigan-R8-Preview.html').as_uri())
   p.evaluate("""([mode,swapped])=>{
      receive('profile',JSON.stringify({boot:'Off',tourDone:true,swapped,motion:mode!=='off',eco:mode==='eco'}));
      dual(true);
      receive('roms',JSON.stringify(['Alpha','Bravo'].map(title=>({id:title,uri:title,title,system:'GBA'}))));
      key('a');key('right');calls.length=0;
      window.historyNow=()=>calls.filter(([n])=>n==='save').at(-1)?.[1]?.recent||[];
      window.start=()=>{key('a');receive('stageSeated',window.slot)};
      start()
   }""",[mode,swap])
   p.wait_for_function("launches().length===1",timeout=3000)
   one=p.evaluate("""()=>{
     window.first=launches()[0][1].token;
     receive('launched','Bravo');receive('roomReady','Alpha');receive('stageSeated',window.slot);
     key('left');key('a');act('open');receive('homePressed','');
     receive('launchFailed',JSON.stringify(['stale','stale']));
     receive('departed','stale');key('left');key('a');
     return [selected(),launches().length,historyNow(),!!first]
   }""")
   print(mode,swap,'rapid input',one,flush=True)
   assert one==['Bravo',1,[],True]
   result=p.evaluate("""()=>{
    receive('launchFailed',JSON.stringify([first,'Timed out']));
    return [selected(),historyNow(),toast.textContent]
   }""")
   assert result==['Bravo',[],'Timed out'],result
   p.evaluate("start()")
   p.wait_for_function("launches().length===2",timeout=3000)
   check=p.evaluate("""()=>{
    const second=launches()[1][1].token;
    receive('launchFailed',JSON.stringify([first,'too late']));receive('departed',first);key('left');
    if(selected()!=='Bravo'||historyNow().length||first===second)return false;
    receive('departed',second);receive('departed',second);receive('pause','');key('left');receive('resume','');
    const last=calls.filter(([n])=>n==='save').at(-1)[1];
    const state=[selected(),historyNow(),last.plays.Bravo];key('left');state.push(selected());return state;
   }""")
   assert check==['Bravo',['Bravo'],1,'Alpha'],check
   assert not errors,errors
   p.close()
 print('PASS both arrangements, 4 motion modes, stale errors, retry, history, resume and control restoration')
 p=browser.new_page(offline=True,viewport=dict(width=460,height=345))
 p.clock.install()
 p.add_init_script(bridge)
 p.goto((ROOT/'Cartigan-R8-Preview.html').as_uri())
 p.evaluate("""()=>{
   receive('profile',JSON.stringify({tourDone:true,boot:'Off',signature:'W'.repeat(20),widgets:Widgets.names}));
   receive('roms','[]');receive('battery','100');
   window.writes=0;
   new MutationObserver(()=>writes++).observe(document.querySelector('#ld-time'),{childList:true});
   receive('pause','');
 }""")
 p.clock.fast_forward(34000)
 state=p.evaluate("""()=>{const box=document.querySelector('.ld-status');return [writes,document.querySelector('.ld').dataset.spin,box.scrollWidth,box.clientWidth]}""")
 print('Paused clock writes / spin / status width / available',state)
 assert state[:2]==[0,'false'] and state[2]<=state[3]+1
 p.evaluate("receive('resume','')")
 assert p.evaluate("document.querySelector('.ld').dataset.spin==='true'")
 browser.close()
