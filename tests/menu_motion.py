"""Single preview. Check animation lifetimes without assuming a display refresh rate."""
from pathlib import Path
import os
import sys

from playwright.sync_api import sync_playwright


def check_grid(page, cols, rows):
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    page.evaluate("""([cols,rows]) => {
      receive('profile', JSON.stringify({tourDone:true, boot:'Off', music:false,
        sfx:false, transition:'Glide', layout:{handGamesCols:cols, handGamesRows:rows}}));
      receive('dual','true');
      receive('roms', JSON.stringify(Array.from({length:cols*rows*2+1}, (_,i)=>({
        id:'rom'+i, title:'Game '+i, system:'GBA', uri:'example:'+i}))));
    }""", [cols, rows])
    page.locator('.ld-dual .ld-grid').wait_for(timeout=5000)
    return page.evaluate("""async ([cols,rows]) => {
      const key=k=>receive('input',k);
      const section=()=>document.querySelector('#sheet > section');
      const panel=()=>section().getAnimations().filter(a=>a.animationName==='menu-appear');
      key('start');
      if(panel().length!==1) throw Error('Missing panel entrance');
      const row=label=>Array.from(section().querySelectorAll(':scope>button'))
          .find(b=>b.firstElementChild.textContent===label);
      row('Sound & haptics').click();
      if(panel().length!==1) throw Error('Missing submenu entrance');
      for(let i=0; i<4; i++){
        row('Haptics').click();
        if(panel().length || getComputedStyle(section()).opacity!=='1' ||
            document.activeElement!==row('Haptics')) throw Error('Toggle re-entered or lost focus');
      }
      key('b'); key('b'); key('a'); Motion.skip(); key('right');
      const shell=document.querySelector('#home .ld-grid .chosen .ld-cart');
      if(shell.getAnimations().some(a=>!a.animationName)) throw Error('Duplicate case lift');
      const tray=document.querySelector('#home .ld-tray');
      const size=cols*rows;
      if(tray.querySelectorAll('.ld-slot').length!==size) throw Error('Expected full grid');
      const active=()=>tray.getAnimations({subtree:true}).filter(a=>!a.animationName && !a.transitionProperty);
      const selected=()=>Number(tray.querySelector('.chosen').dataset.index);
      const slide=backwards=>{
        const handles=active();
        if(handles.length!==1 || handles[0].effect.target!==tray) throw Error('Expected one tray slide');
        const start=handles[0].effect.getKeyframes()[0].transform;
        if(!start.startsWith('translateX(') || start.includes('-')!==backwards) throw Error('Bad slide '+start);
        return handles[0];
      };
      key('r');
      const turn=slide(false);
      key('right');
      if(slide(false)!==turn || selected()!==size+2) throw Error('Focus interrupted page turn');
      key('l');
      if(slide(true).effect.getTiming().duration>140 || turn.playState!=='idle' || selected()!==2)
        throw Error('Reversal lost focus or restarted a full turn');
      // Finish without skipping. The next page should get its full effect back.
      const reverse=slide(true);
      await new Promise(resolve=>{
        reverse.addEventListener('finish',resolve,{once:true});
        reverse.finish();
      });
      key('down');
      const times={};
      for(const style of ['Glide','Fan','Ripple','Unfold']){
        Motion.transition(style,1);
        const handles=active();
        const duration=Math.max(...handles.map(a=>a.effect.getComputedTiming().endTime));
        const accents=handles.filter(a=>a.effect.target!==tray);
        const expected=style==='Glide'?0:cols;
        if(handles.length!==1+expected || accents.length!==expected || duration>300 ||
            accents.some(a=>Math.floor(a.effect.target.dataset.index/cols)!==1))
          throw Error(style+' '+handles.length+' '+duration);
        if(style==='Glide' && duration<=140) throw Error('Unexpected short turn after settling');
        times[style]=duration;
        Motion.transition(style,1);
        if(slide(false).effect.getTiming().duration>140 || handles.some(a=>a.playState!=='idle'))
          throw Error('Stale '+style+' animation on repeat');
        Motion.skip();
        if(active().length) throw Error('Skip left a live slide');
      }
      key('r'); key('r'); Motion.clear();
      Motion.transition('Fan',1);
      if(selected()!==2*size || active().length!==2) throw Error('Short final page');
      Motion.transition('Off');
      if(active().length) throw Error('Off left animations running');
      return times;
    }""", [cols, rows])


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport={'width': 620, 'height': 540})
    page.add_init_script("window.Thor = {buzz(){}, send(){}}")
    durations = {f'{cols}x{rows}': check_grid(page, cols, rows) for cols, rows in [(4, 3), (6, 5)]}
    page.emulate_media(reduced_motion='reduce')
    assert page.evaluate("""() => {
      Motion.transition('Glide',1);
      if(document.querySelector('#home .ld-tray').getAnimations().length) return false;
      receive('input','start');
      return document.querySelector('#sheet > section').getAnimations().length===0;
    }""")
    browser.close()
    print('PASS menu updates, focus, reduced motion and full-page timings (ms)', durations)
