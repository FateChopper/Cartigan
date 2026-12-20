"""Capture the PCM discontinuity on a quick three-score change, without hardware."""
from pathlib import Path
import sys, os
from playwright.sync_api import sync_playwright
base=Path(__file__).resolve().parent
asset=Path(sys.argv[1]) if len(sys.argv)>1 else (base.parent if base.name=='tests' else base/'Cartigan')/'app/src/main/assets/audio.js'
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    failures=[]
    for n in (.51,.52,.525,.53,.59):
        page=browser.new_page()
        page.evaluate("""()=>{
            const c=window.c=new OfflineAudioContext(2,48000*2,48000)
            window.AudioContext=class {constructor(){return new Proxy(c,{
              get(t,k){if(k==='state')return 'running';let a=t[k];return typeof a==='function'?a.bind(t):a},
              set(t,k,val){if(k!=='onstatechange')t[k]=val;return true}
            })}};
            window.setInterval=fn=>window.schedule=fn;
            window.setTimeout=(fn,ms)=>{ /* let offline render finish naturally */ };
        }""")
        page.add_script_tag(path=str(asset.resolve()))
        r=page.evaluate("""async (third)=>{
           const s=window.Sound;
           s.configure({music:true,track:'Tidepool',musicVolume:75});
           const t1=c.suspend(.47);
           const t2=c.suspend(third);
           const rendered=c.startRendering();
           await t1;
           s.configure({track:'Bamboo Rain'});
           await c.resume();
           await t2;
           const cut=Math.round(c.currentTime*48000);
           s.configure({track:'Firefly Hill'});
           await c.resume();
           const x=(await rendered).getChannelData(0);
           const deltas=Array.from(x.slice(cut-128,cut+128),(v,i)=>Math.abs(v-x[cut-129+i]));
           return {peak:Math.max(...deltas),cut:deltas[128],other:Math.max(...deltas.filter((_,i)=>i!==128)),idx:deltas.indexOf(Math.max(...deltas))-128}
        }""",n)
        ratio=round(r['cut']/max(0.00001,r['other']),2)
        print(n,'sample discontinuity ratio',ratio)
        if ratio>4:
            failures.append((n,r))
        page.close()
    browser.close()
    assert not failures, failures
