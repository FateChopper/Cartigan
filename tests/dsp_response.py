"""Compare the production Android EQ targets with Chromium's actual BiquadFilter response."""
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from playwright.sync_api import sync_playwright

main = Path(__file__).resolve().parents[1]/'app/src/main'
profiles = ['bass', 'detail', 'soft', 'arcade']
frequencies = sorted({20, 60, 100, 230, 320, 910, 1000, 3200, 3770, 10000, 14000, 20000}
                     | {round(20*1000**(i/144)) for i in range(145)})
driver = '''
package dev.thor.home;
class Check {
    public static void main(String[] args) {
        for (int i=1; i<args.length; i++) {
            int center = Integer.parseInt(args[i]) * 1000;
            System.out.println(ToneSessions.level(args[0], center, (short)-1500, (short)1500));
        }
    }
}
'''
measure = """async ({profile,frequencies,rate,manual})=>{
    const ctx = new OfflineAudioContext(2,rate/2,rate), filters=[], gains=[];
    window.AudioContext = function(){
        return new Proxy(ctx,{get(target,key){
            if(key==='state')return 'running';
            if(key==='createBiquadFilter')return ()=>{
                const node=ctx.createBiquadFilter();filters.push(node);return node;
            };
            if(key==='createGain')return ()=>{
                const node=ctx.createGain();gains.push(node);return node;
            };
            const v=target[key];
            return typeof v==='function'?v.bind(target):v;
        }});
    };
    if(Sound.setDSP(profile)!==profile)throw Error(profile);
    Sound.configure({eq:{bands:manual}});
    Sound.unlock();
    await ctx.startRendering();
    if(filters.length!==5)throw Error('Missing five-band chain');
    const hz=new Float32Array(frequencies), magnitude=new Float32Array(hz.length);
    const total=hz.map(()=>gains[2].gain.value);
    for(const f of filters){
        f.getFrequencyResponse(hz,magnitude,new Float32Array(hz.length));
        magnitude.forEach((v,i)=>total[i]*=v);
    }
    return Array.from(total,v=>20*Math.log10(v));
}"""

with TemporaryDirectory() as folder, sync_playwright() as api:
    check = Path(folder)/'Check.java'
    check.write_text(driver)
    subprocess.run(['javac','--release','17','-d',folder,check,main/'java/dev/thor/home/ToneSessions.java'], check=True)
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'), chromium_sandbox=True)
    for profile in profiles:
        out = subprocess.check_output(['java','-cp',folder,'dev.thor.home.Check',profile,*map(str,frequencies)])
        native = [int(line)/100 for line in out.splitlines()]
        assert len(native)==len(frequencies) and max(native)<=0
        for rate,manual in [(48000,[]),(44100,[]),(48000,[6]*5),(48000,[6,-6,6,-6,6])]:
            page = browser.new_page(offline=True)
            page.add_script_tag(path=str(main/'assets/audio.js'))
            web = page.evaluate(measure,dict(profile=profile,frequencies=frequencies,rate=rate,manual=manual))
            page.close()
            assert max(web)<=.01, (profile,rate,max(web),manual)
            if not manual:
                error = max(abs(a-b) for a,b in zip(web,native))
                print(profile,rate,'max difference',round(error,4),'dB, peak',round(max(web),2),'dB')
                assert error < (.01 if rate==48000 else .1), (profile,rate,error)
    browser.close()
