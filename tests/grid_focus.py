"""Offline regression for fast paired grid navigation. Supply the single HTML."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport={'width':640,'height':480})
    errors = []
    page.on('pageerror',lambda e: errors.append(str(e)))
    page.add_init_script("""window.Thor={
      send(cmd,body){if(cmd==='scene') window.scene=JSON.parse(body)},buzz(){}
    }""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    page.evaluate("""()=>{
      const profile={tourDone:true, boot:'Off', eco:true, music:false,
        layout:{handGamesCols:6, handGamesRows:5}};
      const games=Array.from({length:15000},(_,i)=>({
        id:'rom'+i, title:'Game '+String(i).padStart(5,'0'),
        system:['3DS','NDS','PS2','GBA'][i%4], uri:'example:'+i
      }));
      window.profile=profile; window.games=games;
      receive('profile',JSON.stringify(profile)); receive('dual','true');
      receive('roms',JSON.stringify(games));
    }""")
    page.locator('.ld-dual .ld-grid').wait_for(timeout=5000)
    result = page.evaluate("""()=>{
      const make = document.createElement.bind(document);
      let parses=0;
      document.createElement=(tag,...args)=>{
        if(tag==='template') parses++;
        return make(tag,...args);
      };
      const select = selector=>document.querySelector('#home '+selector);
      const key=k=>receive('input',k);
      function verify(index, grid) {
        const button=select('.ld-grid .chosen');
        if(!button || button.dataset.index!==String(index) ||
          select('.ld-sr').textContent!==scene.title ||
          select('[aria-pressed="true"]')!==button) throw Error('Selection mismatch '+index);
        if(grid && (button.dataset.id!==scene.id || button.dataset.act!=='open' ||
          select('.ld-slot:not(.chosen)[data-act="open"]'))) throw Error('Activation mismatch');
      }
      const metrics=[];
      for(const grid of [false,true]){
        if(grid)key('a');
        const row=select('.ld-grid'), nodes=Array.from(row.children);
        const before=parses, start=performance.now();
        for(let i=0;i<80;i++){
          key('right');key('left');
        }
        metrics.push({grid,ms:Math.round(performance.now()-start),parses:parses-before});
        verify(0,grid);
        if(nodes.some((n,i)=>n!==row.children[i]))throw Error('Tile was replaced');
        key('right');verify(1,grid);key('left');
      }
      const prior=parses;
      select('.ld-slot[data-index="4"]').click();verify(4,true);
      const taps=parses-prior;
      key('r');verify(34,true);
      if(parses===prior+taps)throw Error('Page not refreshed');
      key('l');verify(4,true);
      games[4].title='Game 00004 (updated)';
      receive('roms',JSON.stringify(games));
      verify(4,true);
      if(!select('.ld-slot.chosen').textContent.includes('updated'))throw Error('Stale rescan');
      key('b');verify(0,false);
      return {metrics,taps};
    }""")
    browser.close()
    print(result,flush=True)
    assert not errors,errors
    assert not result['taps'] and not any(t['parses'] for t in result['metrics'])
    print('PASS 15,000 games, same-page selection, activation, paging and rescan')
