"""Interrupt a real Glide in both directions and compare the last and first frames."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport={'width':1240,'height':1080})
    errors = []
    page.on('pageerror', lambda err: errors.append(str(err)))
    page.add_init_script("""window.Thor={
      send(cmd,body){if(cmd==='launch')window.launched=JSON.parse(body)},buzz(){}
    }""")
    page.goto((Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri())
    page.evaluate("""()=>{
      window.profile={tourDone:true,boot:'Off',music:false,sfx:false,
        layout:{handGamesCols:6,handGamesRows:4}};
      const games=Array.from({length:24},(_,i)=>({
        id:'rom'+i, title:'Title '+String(i).padStart(2,'0'), system:'3DS', uri:'example:'+i
      }));
      receive('profile',JSON.stringify(profile));receive('dual','true');
      receive('roms',JSON.stringify(games));
    }""")
    page.locator('.ld-dual .ld-grid').wait_for(timeout=6000)
    page.evaluate("""()=>{
      const key=k=>receive('input',k);
      const one=s=>document.querySelector('#home '+s);
      const ok=(cond,why)=>{if(!cond)throw Error(why)};
      const freeze=ms=>{
        for(const a of document.querySelector('#home').getAnimations({subtree:true})){
          if(a instanceof CSSAnimation || a instanceof CSSTransition)continue;
          a.pause();a.currentTime=ms;
        }
      };
      const state=opening=>{
        const targets=['.flight-pocket','.flight-pocket .ld-pocket','.flight-pocket .ld-samples','.flight-plane',
          opening?'.ld-tray .ld-slot.chosen .ld-cart':'.flight-print.lead'];
        return targets.map((sel,i)=>{
          const el=one(sel),r=el.getBoundingClientRect(),s=getComputedStyle(el);
          const alpha=Number(s.opacity)*(i===4&&opening?Number(getComputedStyle(one('.ld-workspace.is-open')).opacity):1);
          return [r.x,r.y,r.width,r.height,alpha];
        });
      };
      const near=(a,b,ms)=>{
        a.forEach((v,i)=>v.forEach((value,j)=>{
          const delta=Math.abs(value-b[i][j]);
          ok(delta<(j===4 ? .005 : .3), 'Discontinuity at '+ms+'ms part '+i+' property '+j+' by '+delta);
        }));
      };
      for(const t of [1,55,100,148,171,212,266,320]){
        for(const opening of [true,false]){
          key(opening?'a':'b');
          freeze(t);
          const before=state(opening);
          key(opening?'b':'a');
          freeze(0);
          const after=state(!opening);
          near(before,after,t);
          FolderFlight.cancel();
          key(opening?'a':'b');
          FolderFlight.cancel();
        }
      }
      key('a');FolderFlight.cancel();
      for(let n=0;n<17;n++)key('right');
      key('b');FolderFlight.cancel();
      let opening=true;
      key('a');
      for(const t of [188,79,133,56,90]){
        freeze(t);
        const before=state(opening);
        key(opening?'b':'a');
        opening=!opening;
        freeze(0);
        near(before,state(opening),t);
        ok(document.querySelectorAll('.folder-flight').length===1,'Stacked reversals');
      }
      key('a');
      ok(one('.ld-slot.chosen').dataset.id==='rom17','Lost dense selection');
      key('right');
      ok(!one('.folder-flight,.dealing,.flight-outgoing')&&!window.launched,'Direction failed to interrupt');
      ok(one('.ld-slot.chosen').dataset.id==='rom18','Direction pressed during reversal was lost');
    }""")
    assert not errors, errors
    browser.close()
print('PASS 21 frame-continuous folder reversals, dense focus retention and D-pad interrupt')
