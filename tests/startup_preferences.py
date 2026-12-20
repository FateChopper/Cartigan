"""Check Android startup before, during and after a delayed or invalid profile."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

assets=Path(__file__).resolve().parents[1]/'app/src/main/assets'
with sync_playwright() as api:
    browser=api.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True, reduced_motion='reduce')
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.calls=[];
        window.Thor={buzz(){calls.push(['buzz'])},send(cmd,data,id){calls.push([cmd,JSON.parse(data),id]);}};
        window.readProfile=(data,id)=>receive('profile',JSON.stringify(data),id);
        window.device=()=>calls.filter(([cmd])=>['keyboardStyle','mode','lights'].includes(cmd));
        window.last=type=>calls.filter(([cmd])=>cmd===type).at(-1)[1];
        window.contexts=0;
        window.AudioContext=class extends AudioContext {
            constructor(...args){super(...args);contexts++}
        };""")
    page.goto((assets/'index.html').as_uri())
    assert page.evaluate('calls.map(x=>x[0])')==['ready']
    page.evaluate("""()=>{
        receive('apps',JSON.stringify([{title:'Mail',uri:'test.mail',id:'test.mail',system:'Android'}]),0);
        receive('dual','true');receive('battery','92');receive('dock','true');
        receive('pause','');receive('resume','');receive('input','start');
        receive('dock','false');
    }""")
    page.wait_for_timeout(180)
    assert page.evaluate('calls.map(x=>x[0])')==['ready']
    assert page.evaluate("receive('profile','broken',1)") is False
    assert page.evaluate("""()=>{
        const render=renderHome;
        try {
            window.renderHome=()=>{throw new Error('simulated failure')};
            return readProfile({},2);
        } finally { window.renderHome=render; }
    }""") is False
    assert page.evaluate('device().length===0 && contexts===0')
    assert page.evaluate("""readProfile({boot:'Off',music:false,tourDone:true,keycapTheme:'Graphite',wallPace:'Slow',eco:true,upperIcons:'Half',
        themedVolume:false,lights:true,lightLevel:22,accent:'#1166aa',theme:'Night Glass'},3)""")
    assert page.evaluate("""device().length===3 && device().every(([,p,id])=>id===3)
        && last('keyboardStyle').theme===2 && last('keyboardStyle').accent==='#1166aa'
        && !last('mode').nativeMotion && last('mode').wallPace==='Slow' && last('mode').upperIcons==='Half'
        && !last('mode').themedVolume && last('mode').dark && last('lights').on
        && last('lights').level===22 && contexts===0""")
    page.evaluate("receive('input','l3')")
    assert page.evaluate("document.querySelector('#home').innerText.includes('Mail')")
    assert page.evaluate("readProfile([],4)") is False
    assert page.evaluate("device().length===3")
    assert page.evaluate("readProfile({},5)")
    assert page.evaluate("""device().length===6 && device().slice(-3).every(([,p,id])=>id===5)
        && last('keyboardStyle').theme===0 && last('mode').themedVolume && !last('lights').on""")
    assert not errors,errors
    browser.close()
print('PASS delayed startup, interrupted and invalid profiles, early app list, saved devices, muted audio and fresh defaults')
