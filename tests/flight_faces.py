"""Check the actual drag handoff and a full 4 × 3 Glide without timing races."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(viewport={'width': 620, 'height': 540}, offline=True)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script('window.Thor={send(){},buzz(){}}')
    page.goto((Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri())
    page.evaluate("""() => {
      const games = Array.from({length:12}, (_,i) => ({
        id:'cart'+i, title:'Cartridge '+i, system:'3DS', uri:'example:'+i
      }));
      receive('profile',JSON.stringify({tourDone:true, boot:'Off', music:false, sfx:false}));
      receive('dual','true');
      receive('roms',JSON.stringify(games));
      window.one = selector => document.querySelector('#home ' + selector);
      window.freeze = time => {
        for (const a of one('.ld').getAnimations({subtree:true})) {
          if (a instanceof CSSAnimation || a instanceof CSSTransition) continue;
          a.pause();
          a.currentTime = time;
        }
      };
      window.bounds = selector => {
        const box = one(selector).getBoundingClientRect();
        return [box.x,box.y,box.width,box.height];
      };
      document.addEventListener('pointerup', () => {
        window.before = bounds('.ld-folder.chosen .ld-file');
      }, {capture:true, once:true});
      document.addEventListener('pointerup', () => {
        freeze(0);
        window.after = bounds('.flight-pocket');
      }, {once:true});
    }""")
    file = page.locator('.ld-folder.chosen .ld-file').bounding_box()
    x, y = file['x'] + file['width']/2, file['y'] + file['height']/2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x, y - file['height'] * .55, steps=3)
    page.mouse.up()
    assert not errors, errors
    before, after = page.evaluate('[before,after]')
    assert before[1] < file['y'] and all(abs(a-b) < .35 for a,b in zip(before,after)), (before,after)
    page.evaluate("""() => {
      const check = (ok, message) => { if (!ok) throw Error(message); };
      const key = k => receive('input',k);
      for (const time of [160,210,270,358]) {
        freeze(time);
        const face = one('.ld-slot.chosen .ld-cart');
        check(getComputedStyle(face.querySelector('.rim-rear')).display === 'none',
          'A flattened rear can obscure the cover');
        check(+getComputedStyle(one('.ld-workspace.is-open')).opacity > .8,
          'Blank tray during handoff');
      }
      FolderFlight.cancel();
      key('right');
      key('b');
      freeze(253);
      check(document.querySelectorAll('#home .flight-print').length === 12, 'Truncated return');
      check(getComputedStyle(one('.ld-folder.chosen .ld-file')).opacity === '0', 'Double pocket');
      key('a');
      check(one('.ld-slot.chosen').dataset.index === '1', 'Reversal changed selection');
      FolderFlight.cancel();
      key('b');
      FolderFlight.cancel();
      check(getComputedStyle(one('.ld-folder.chosen .ld-file')).opacity === '1', 'Hidden landing');
      check(!one('.dealing,.folder-flight,.flight-outgoing,.pull-ready,[style*="--pull"]'), 'Residue');
    }""")
    assert not errors, errors
    browser.close()

print('PASS drag-to-flight continuity, cover visibility, 12 returning cases and one landing')
