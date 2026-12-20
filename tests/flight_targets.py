"""Glide must not move a live hit box or drop a selected, unillustrated game."""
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
      key('a');
      const tiles=[...document.querySelectorAll('#home .ld-tray .ld-slot')];
      ok(tiles.length===24 && one('.dealing'),'No dense deal');
      const anims=tiles.map(tile=>tile.querySelector('.ld-cart').getAnimations()
        .find(a=>a.effect.getKeyframes().some(f=>f.translate && f.rotate)));
      ok(anims.every(Boolean),'Expected one arriving case per tile');
      const delay=i=>anims[i].effect.getTiming().delay;
      ok(delay(0)<delay(1),'Selection should arrive first');
      for(const ms of [0,154,192,258,307,374]){
        for(const a of anims){a.pause();a.currentTime=ms;}
        for(const tile of tiles){
          const b=tile.getBoundingClientRect();
          const target=document.elementFromPoint(b.x+b.width/2,b.y+b.height/2);
          ok(target?.closest('.ld-slot')===tile,'Moved touch target '+tile.dataset.id+' @ '+ms);
          ok(!tile.getAnimations().length,'Animated a live control');
        }
      }
      // An immediate direction press must clear all motion and preserve selection.
      key('right');
      ok(!one('.dealing,.folder-flight,.flight-outgoing') && one('.ld-slot.chosen')===tiles[1],
           'Interrupted deal');
      for(let n=1;n<17;n++) key('right');
      const chosen=one('.ld-slot.chosen .ld-cart');
      ok(chosen===tiles[17].querySelector('.ld-cart') && !chosen.querySelector('img'),'Fixture drift');
      key('b');
      const prints=[...document.querySelectorAll('#home .flight-print')];
      ok(prints.length===8,'Unbounded return flight');
      ok(one('.flight-print.lead .ld-cart')===chosen,'Lost the selected cartridge');
      ok(!one('.flight-print button, .flight-print [data-act]'),'Cloned an action');
      key('a');
      ok(!one('.flight-print') && one('.ld-slot.chosen').dataset.index==='17','Lost focus on reversal');
      key('b');
      window.dispatchEvent(new Event('resize'));
      ok(!one('.dealing,.folder-flight,.flight-outgoing'),'Resize left a ghost');
      ok(!window.launched,'Unexpected launch');
    }""")
    assert not errors, errors
    browser.close()
print('PASS 144 Glide hit tests, D-pad interrupt, artwork-free return, reversal and resize')
