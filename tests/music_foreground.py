"""Android lifecycle messages replayed against offline Chromium's actual audio graph."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright
with sync_playwright() as w:
 b=w.chromium.launch(executable_path=os.environ.get('CHROME'),args=['--autoplay-policy=no-user-gesture-required'])
 if not sys.argv[1:]:raise SystemExit("Pass at least one preview HTML")
 for file in sys.argv[1:]:
  p=b.new_page(offline=True,reduced_motion='reduce')
  p.set_default_timeout(3500)
  errors=[];p.on('pageerror',lambda e:errors.append(str(e)))
  p.add_init_script("""{
   window.graphs=[];window.notes=0;
   window.AudioContext=class extends AudioContext{
    constructor(opts){super(opts);graphs.push(this)}
    createOscillator(){notes++;return super.createOscillator()}
   };
   try { localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',music:true,track:'Seafoam Steps',tourDone:true})); } catch{}
  }""")
  p.goto(Path(file).resolve().as_uri())
  g=p.frame(name='cartigan-preview') or p
  g.locator('#home button').first.wait_for()
  g.evaluate('Sound.unlock()')
  g.wait_for_function("graphs.length===1 && graphs[0].state==='running' && notes>0")
  for i in range(3):
   base=g.evaluate("""()=>{receive('pause');const n=notes;Sound.play('error');Sound.configure({music:true});Sound.unlock();return n}""")
   p.wait_for_timeout(290)
   state=g.evaluate("[graphs[0].state,notes,Sound.sample(),document.hidden]")
   print(Path(file).name,i,'after visible native pause',state,'new voices',state[1]-base,flush=True)
   assert state==['suspended',base,False,False],state
   g.evaluate("receive('resume')")
   g.wait_for_function("n=>graphs[0].state==='running' && notes>n",arg=base)
   assert g.evaluate("graphs.length===1 && Sound.nowPlaying()==='Seafoam Steps'")
  g.evaluate("()=>{for(let i=0;i<4;i++){receive('pause');receive('resume')}}")
  p.wait_for_timeout(400)
  assert g.evaluate("graphs.length===1 && graphs[0].state==='running'")
  # A direct sound-engine resume must respect mute.
  g.evaluate("()=>{Sound.configure({sfx:false,music:false});Sound.setPaused(true);Sound.setPaused(false)}")
  p.wait_for_timeout(140)
  assert g.evaluate("graphs.length===1 && graphs[0].state==='suspended'")
  assert not errors,errors
  print('PASS',Path(file).name,'visible pause, retained score, rapid resume, one audio context, simulated lifecycle only',flush=True)
  p.close()
 b.close()
