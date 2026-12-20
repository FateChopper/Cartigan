"""Check the actual animation targets, not a desktop estimate of Thor FPS."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright

source = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'

# Read synchronously at the moment of each controller action. Waiting until a
# screenshot is ready can miss short, expensive SVG fill transitions entirely.
check = """reduced => {
  const sheet = document.querySelector('#sheet');
  const press = key => receive('input',key);
  const inspect = selector => {
    const page = sheet.querySelector(selector);
    if (!page) throw Error('Missing '+selector);
    const animations = sheet.getAnimations({subtree:true});
    if (animations.length > (reduced ? 0 : 2)) throw Error('Excess Quick motion');
    for (const {effect} of animations) {
      const target = effect.target;
      if (!target.matches('.cq-rail,.cq-controls,.cq-controls i,.ld-file,.qp-art'))
        throw Error('Moving label, button or SVG: '+target.tagName);
      if (target.matches('.cq-controls')) {
        const first = new DOMMatrix(effect.getKeyframes()[0].transform);
        if (Math.abs(first.m41) > Math.min(9,innerWidth*.01)) throw Error('Page shift exceeds safe edge');
      }
      if (effect.getTiming().duration > 200) throw Error('Long Quick animation');
      for (const frame of effect.getKeyframes()) {
        const allowed = ['offset','computedOffset','easing','composite','transform','opacity'];
        for (const property in frame)
          if (!allowed.includes(property)) throw Error('Paint or layout: '+property);
      }
    }
    if (page.scrollTop || page.scrollLeft) throw Error('Quick scrolled during navigation');
    return animations.length;
  };
  press('quick');
  if (!inspect('.console-quick') && !reduced) throw Error('No opening motion');
  for (const key of ['down','up','right','down','down','up','left','r','l']) {
    press(key);
    inspect('.console-quick');
  }
  press('select');
  if (!inspect('.cq-jump') && !reduced) throw Error('No folder cue');
  press('right');
  inspect('.cq-jump');
  press('b');
  press('r3');
  if (!inspect('.qp') && !reduced) throw Error('No recent game cue');
  press('b');
  press('b');
  if (!sheet.hidden) throw Error('Back did not close Quick');
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for width, height in [(1920,1080), (800,480), (440,384), (412,365), (340,240)]:
        page = browser.new_page(offline=True, viewport=dict(width=width,height=height))
        page.add_init_script("""window.Thor={buzz(){},send(action,json){
          if(action==='quickSurface' && JSON.parse(json).open)
            receive('quickReady',JSON.parse(json).ticket);
        }}""")
        page.goto(source.as_uri())
        page.evaluate("""receive('profile',JSON.stringify({
          tourDone:true,boot:'Off',animated:true,motion:true,music:false,sfx:false
        })); receive('dual','true'); receive('roms','[]')""")
        page.evaluate(check,False)
        # Let the observer pause the background after the new sheet attaches.
        page.evaluate("receive('input','quick')")
        assert page.evaluate("""()=>{
          const sky = document.querySelector('#tb-sky');
          const tracks = sky.getAnimations({subtree:true});
          return tracks.length > 0 && tracks.every(a=>a.playState==='paused');
        }""")
        page.evaluate("receive('input','b')")
        assert page.evaluate("""document.querySelector('#tb-sky')
          .getAnimations({subtree:true}).some(a=>a.playState==='running')""")
        page.emulate_media(reduced_motion='reduce')
        page.evaluate(check,True)
        page.close()
    browser.close()
print('PASS Quick opening, controller focus, tabs, folders and recent games at 5 sizes with motion on and reduced')
