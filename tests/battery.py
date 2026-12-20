"""Exercise the battery bridge and both layouts without device hardware."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

assets = Path(__file__).resolve().parents[1] / 'app/src/main/assets'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""window.scenes=[];window.Thor={buzz(){},send(k,d){
      if(k==='scene')scenes.push(JSON.parse(d));
    }}""")
    page.goto((assets/'index.html').as_uri())
    page.evaluate("""()=>{
      receive('profile',JSON.stringify({boot:'Off',motion:true,music:false,tourDone:true}));
      receive('roms','[]');
      const tile=document.querySelector('.ld-folder');
      const battery=document.querySelector('.ld-power');
      const check=(ok,msg)=>{if(!ok)throw Error(msg)};
      check(tile&&battery.hidden,'Unknown reading');
      receive('battery','12');
      check(!battery.hidden&&battery.textContent==='12%','Legacy event');
      receive('battery',JSON.stringify({level:12,charging:true}));
      check(battery.querySelector('.ld-bolt')&&battery.style.getPropertyValue('--fill')==='#d34735','Low charging');
      receive('battery',JSON.stringify({level:13,charging:false}));
      check(!battery.querySelector('.ld-bolt')&&tile.isConnected,'Home retained on unplug');
      receive('dual','true');
      scenes.length=0;
      const sample=JSON.stringify({level:41,charging:true});
      receive('battery',sample);receive('battery',sample);
      check(scenes.length===1&&scenes[0].charging&&scenes[0].battery===41,'Paired update deduplicated');
    }""")
    page.goto((assets/'stage.html').as_uri())
    page.evaluate("""()=>{
      const node=document.querySelector('#charge');
      window.pulses=0;
      const animate=node.animate.bind(node);
      node.animate=(...args)=>{pulses++;return animate(...args)};
      window.sample=(battery,charging,spin=true,widgets=['Battery'])=>
        showHero({id:'x',title:'Testing',battery,charging,spin,widgets});
      const check=(ok,msg)=>{if(!ok)throw Error(msg)};
      sample(14,false);
      check(!pulses&&node.textContent==='14%','Initial sample');
      sample(14,true);
      const cue=document.querySelector('.power-cue');
      check(cue?.dataset.power==='in'&&cue.textContent==='Charging14%','Charging detail');
      check(getComputedStyle(cue).pointerEvents==='none','Gesture pass-through');
      sample(15,true);
      check(document.querySelector('.power-cue')===cue,'No duplicate cue on new reading');
      check(pulses===1&&node.querySelector('.ld-bolt'),'One plug animation');
      sample(16,false);
      check(!cue.isConnected&&document.querySelector('.power-cue').dataset.power==='out','Rapid unplug');
      check(pulses===2&&!node.querySelector('.ld-bolt'),'Unplug animation');
      sample(16,true,false);
      check(pulses===2&&node.dataset.charging==='true'&&!document.querySelector('.power-cue'),'Motion off');
      sample(-1,true);
      check(node.hidden,'Unknown battery');
      sample(101,true);
      check(node.hidden,'Invalid battery');
      sample(99,true,true,[]);
      check(node.hidden,'Disabled widget');
      sample(100,false);
      check(!node.hidden&&pulses===2,'No replay on re-enable');
    }""")
    page.evaluate("sample(99,true);sample(100,false)")
    assert page.locator('.power-cue').inner_text().replace('\\n','').startswith('Fully charged')
    page.locator('.power-cue').wait_for(state='detached',timeout=3300)
    page.emulate_media(reduced_motion='reduce')
    assert page.evaluate("sample(80,true);pulses===4&&!document.querySelector('.power-cue')&&!!document.querySelector('#charge .ld-bolt')")
    assert not errors, errors
    print('PASS battery transitions, static state, old events, level bounds, paired deduplication and Home identity')
    browser.close()
