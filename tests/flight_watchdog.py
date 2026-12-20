"""Run against paired HTML. Advance only the cleanup alarm, never the suspended animation."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, viewport={'width':920, 'height':1100})
    errors = []
    page.on('pageerror', lambda err: errors.append(str(err)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',tourDone:true,music:false,sfx:false}));""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    frame = page.frame(name='cartigan-preview')
    frame.locator('.ld-folder.chosen').wait_for()
    frame.evaluate("""()=>{
      const set=window.setTimeout, clear=window.clearTimeout;
      const animate=Element.prototype.animate;
      const timers=new Map();
      window.setTimeout=(fn,ms,...args)=>{
        if(fn.name!=='finishFlight')return set(fn,ms,...args);
        const id=Symbol();
        timers.set(id,{fn,ms});
        return id;
      };
      window.clearTimeout=id=>{if(!timers.delete(id))clear(id);};
      Element.prototype.animate=function(...args){
        const animation=animate.apply(this,args);
        animation.pause();
        return animation;
      };
      window.requestAnimationFrame=()=>0;
      window.inputFlight=key=>receive('input',key);
      window.checkFlight=()=>[timers.size,document.querySelectorAll('.folder-flight').length,
          document.querySelectorAll('.flight-outgoing').length];
      window.checkTimer=()=>[...timers.values()][0];
    }""")
    # A resized display has no landing contact. Intercept the actual
    # haptic timer to make this independent of CPU / compositor speed.
    assert frame.evaluate("""()=>{
      const set=window.setTimeout, clear=window.clearTimeout;
      const contacts=new Map(), taps=[];
      const oldBridge=window.Thor;
      try {
        window.Thor={buzz:ms=>taps.push(ms),send(){}};
        Sound.configure({haptics:true,vibration:60,sfx:false});
        window.setTimeout=(fn,ms,...args)=>{
          if(ms!==280&&ms!==211)return set(fn,ms,...args);
          const id=Symbol();
          contacts.set(id,ms);
          return id;
        };
        window.clearTimeout=id=>{if(!contacts.delete(id))clear(id);};
        for(const [key,delay] of [['a',280],['b',211]]){
          inputFlight(key);
          if(!checkFlight()[1]||![...contacts.values()].includes(delay))return false;
          dispatchEvent(new Event('resize'));
          if(contacts.size||checkFlight()[1])return false;
        }
        return taps.length===2;
      } finally {
        window.setTimeout=set;
        window.clearTimeout=clear;
        window.Thor=oldBridge;
      }
    }""")
    assert frame.evaluate("""()=>{
      inputFlight('a');
      const first=checkTimer();
      inputFlight('b');inputFlight('a');
      first.fn();
      return checkFlight();
    }""") == [1,1,1]
    assert frame.evaluate('checkTimer().ms') in range(391,480)
    assert frame.evaluate('checkTimer().fn();checkFlight()') == [0,0,0]
    assert frame.evaluate("inputFlight('b');checkTimer().ms") in range(336,480)
    assert frame.evaluate('checkTimer().fn();checkFlight()') == [0,0,0]
    for event in ('finish', 'cancel'):
        assert frame.evaluate("""event=>{
            inputFlight('a');
            document.querySelector('.flight-pocket').getAnimations()[0].dispatchEvent(new Event(event));
            return checkFlight();
        }""", event) == [0,0,0]
        assert frame.evaluate("inputFlight('b');FolderFlight.cancel();checkFlight()") == [0,0,0]
    assert frame.evaluate("""()=>{
        inputFlight('a');
        Object.defineProperty(document,'hidden',{value:true,configurable:true});
        document.dispatchEvent(new Event('visibilitychange'));
        return checkFlight();
    }""") == [0,0,0]
    assert not errors, errors
    browser.close()
print('PASS folder cleanup on dropped frames, rapid reversals, finish, cancellation and visibility loss')
