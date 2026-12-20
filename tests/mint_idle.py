"""Exercise Mint Waves on the delivered offline Dual HTML.

Run python3 tests/mint_idle.py <dual.html> with CHROME set to Chromium.
Frame intervals describe this browser run, not physical Thor performance.
"""
import hashlib
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright

# Observe the source SVGs, not just their reusable containers. A screen swap
# can legitimately request a different drawing, navigation must keep that
# drawing and its geometry in place. One input per real frame in both roles.
NAVIGATE = """async count => {
  const grid = document.querySelector('#grid').contentWindow;
  const stage = document.querySelector('#stage').contentWindow;
  const pair = [grid, stage].map(w => w.document);
  const roots = pair.map(d => d.querySelector('#tb-sky [data-mint]'));
  const model = stage.document.querySelector('#object .ld-model');
  const chosen = () => grid.document.querySelector('.ld-slot.chosen').dataset.id;
  const next = () => new Promise(resolve => requestAnimationFrame(resolve));
  const intervals = [], ids = new Set();
  let writes = 0, prior = chosen(), start = prior;
  const watcher = new MutationObserver(records => writes += records.length);
  for (const root of roots) watcher.observe(root, {childList:true,subtree:true});
  let t = await next();
  for (let i = 0; i < count; i++) {
    grid.receive('input', i % 20 < 10 ? 'right' : 'left');
    const now = await next();
    intervals.push(now - t);
    t = now;
    const id = chosen();
    ids.add(id);
    if (!id || id === prior || stage.document.querySelector('.showcase').dataset.game !== id)
      throw Error('Input lost or companion out of sync at frame ' + i);
    if (grid.document.querySelectorAll('.ld-slot.chosen').length !== 1)
      throw Error('Missing or duplicate selection');
    if (!model.isConnected || stage.document.querySelector('#object .ld-model') !== model)
      throw Error('Cartridge replaced during navigation');
    if (roots.some((root, j) => !root.isConnected || pair[j].querySelector('#tb-sky [data-mint]') !== root))
      throw Error('Mint drawing replaced during navigation');
    prior = id;
  }
  writes += watcher.takeRecords().length;
  watcher.disconnect();
  if (writes || prior !== start || ids.size < 3) throw Error(JSON.stringify({writes,start,prior,ids:[...ids]}));
  intervals.sort((a,b) => a - b);
  return {frames:intervals.length, titles:ids.size, writes,
          medianMs:+intervals[Math.floor(intervals.length/2)].toFixed(1),
          p95Ms:+intervals[Math.ceil(intervals.length*.95)-1].toFixed(1)};
}"""

# Catch even a short seated state while the driver is busy. Do not alter
# animation speed, the application's launch deadline, or the security policy.
WATCH_LAUNCH = """() => {
  const grid = document.querySelector('#grid').contentDocument;
  const stage = document.querySelector('#stage').contentDocument;
  const scene = stage.querySelector('.showcase');
  const roots = [grid, stage].map(d => d.querySelector('#tb-sky [data-mint]'));
  const model = stage.querySelector('#object .ld-model');
  const phases = [];
  const observer = new MutationObserver(records => {
    for (const record of records) phases.push(record.oldValue || 'rest');
  });
  observer.observe(scene, {attributes:true,attributeFilter:['data-insertion'],attributeOldValue:true});
  window.endMintTrace = () => {
    observer.disconnect();
    phases.push(scene.dataset.insertion || 'rest');
    return {phases, intact:model.isConnected && roots.every(root=>root.isConnected)};
  };
}"""

MOTION = """async () => {
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
  const running = el => el.getAnimations({subtree:true})
    .filter(a=>a.playState === 'running').map(a=>a.animationName || 'WebAnimation');
  return {waves:running(document.querySelector('#tb-sky')),
          spin:running(document.querySelector('.ld-model') || document.createElement('div'))};
}"""

html = Path(sys.argv[1]).resolve()
print('Mint idle check', hashlib.sha256(html.read_bytes()).hexdigest(), flush=True)
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport={'width': 900, 'height': 1110})
    page.set_default_timeout(10000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""if (window === window.top) localStorage.setItem('thorbit-r3',
        JSON.stringify({tourDone:true,boot:'Off',music:false,sfx:false}));""")
    page.goto(html.as_uri())
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')

    def mint(swapped):
        for frame, role in [(grid, 'upper' if swapped else 'lower'),
                            (stage, 'lower' if swapped else 'upper')]:
            root = frame.locator('html')
            expect(root).to_have_attribute('data-theme', 'Mint Waves')
            expect(root).to_have_attribute('data-wallpaper', 'Mint Waves')
            expect(root).to_have_attribute('data-screen', role)
            expect(frame.locator('#tb-sky [data-mint]')).to_have_count(1)
            expect(frame.locator('#tb-sky svg').first).to_be_visible()

    mint(False)
    page.locator('[data-key="a"]').first.click()
    stage.locator('#object .ld-cover img').wait_for()
    for swapped in (False, True):
        mint(swapped)
        report = page.evaluate(NAVIGATE, 100)
        print('Swapped' if swapped else 'Standard', report, flush=True)
        selected = grid.locator('.ld-slot.chosen')
        title = selected.get_attribute('aria-label')
        expect(stage.locator('#name')).to_have_text(title)
        page.evaluate(WATCH_LAUNCH)
        if swapped:
            page.locator('[data-key="a"]').first.click()
        else:
            stage.locator('#object').click()
        toast = grid.locator('#toast')
        expect(toast).to_contain_text('Preview only')
        expect(toast).to_contain_text(title)
        trace = page.evaluate('endMintTrace()')
        assert trace == {'phases':['rest','travel','seated','rest'], 'intact':True}, trace
        page.locator('#swap').click()
        mint(not swapped)
        expect(selected).to_have_attribute('aria-label', title)
        page.get_by_role("button",name="Right",exact=True).click()
        expect(selected).not_to_have_attribute('aria-label', title)
        expect(stage.locator('#name')).to_have_text(selected.get_attribute('aria-label'))
        print('Launch phases', trace['phases'], 'swap and input passed', flush=True)

    # The cartridge-motion and animated-scenery switches are independent.
    for mode, override in [('Eco', {'eco':True}), ('Scenery off', {'animated':False}),
                           ('Motion off', {'motion':False}), ('Reduced motion', {})]:
        page.emulate_media(reduced_motion='reduce' if mode == 'Reduced motion' else 'no-preference')
        config = dict(theme='Mint Waves', wallpaper='Mint Waves', boot='Off',
                      tourDone=True, music=False, sfx=False, **override)
        grid.evaluate("profile=>receive('profile',JSON.stringify(profile))", config)
        mint(False)
        grid.evaluate("receive('input','a')")
        stage.locator('#object .ld-cover img').wait_for()
        for frame in (stage, grid):
            state = frame.evaluate(MOTION)
            if mode != 'Motion off':
                assert not state['waves'], (mode, frame.name, state)
            if frame == stage:
                assert bool(state['spin']) == (mode == 'Scenery off'), (mode, frame.name, state)
        print(mode, 'passed', flush=True)
    assert not errors, errors
    browser.close()
