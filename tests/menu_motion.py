"""Single preview. Check animation lifetimes without assuming a display refresh rate."""
from pathlib import Path
import os
import sys

from playwright.sync_api import sync_playwright


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport={'width': 620, 'height': 540})
    page.add_init_script("window.Thor = {buzz(){}, send(){}}")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    page.evaluate("""() => {
      receive('profile', JSON.stringify({tourDone:true, boot:'Off', music:false,
        sfx:false, transition:'Glide', layout:{handGamesCols:6, handGamesRows:5}}));
      receive('dual','true');
      receive('roms', JSON.stringify(Array.from({length:60}, (_,i)=>({
        id:'rom'+i, title:'Game '+i, system:'GBA', uri:'example:'+i}))));
    }""")
    page.locator('.ld-dual .ld-grid').wait_for(timeout=5000)
    durations = page.evaluate("""() => {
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
      if(tray.querySelectorAll('.ld-slot').length!==30) throw Error('Expected dense grid');
      const times={};
      for(const style of ['Glide','Fan','Ripple','Unfold']){
        Motion.transition(style,1);
        const handles=tray.getAnimations({subtree:true}).filter(a=>!a.animationName && !a.transitionProperty);
        const duration=Math.max(...handles.map(a=>a.effect.getComputedTiming().endTime));
        if(handles.length!==31 || duration>300) throw Error(style+' '+handles.length+' '+duration);
        times[style]=duration;
        Motion.skip();
        if(handles.some(a=>a.playState!=='idle')) throw Error('Stale '+style+' animation');
      }
      return times;
    }""")
    page.emulate_media(reduced_motion='reduce')
    assert page.evaluate("""() => {
      receive('input','start');
      return document.querySelector('#sheet > section').getAnimations().length===0;
    }""")
    browser.close()
    print('PASS menu updates, focus, reduced motion and full-page timings (ms)', durations)
