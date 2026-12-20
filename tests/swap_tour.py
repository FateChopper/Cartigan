"""Check real tour navigation, both screen assignments and launch controls."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright, expect


def verify_controls(grid, upper):
    # Use iframe-local layout coordinates so a scaled demo cannot mask clipping.
    expect(grid.locator('#toast')).to_have_class('announce-only')
    geometry = grid.evaluate("""() => {
        const box = node => node.getBoundingClientRect().toJSON();
        const buttons = [...document.querySelectorAll('#home button.ld-tool')];
        return {
            width: innerWidth, height: innerHeight,
            buttons: buttons.map(box), actions: buttons.map(button=>button.dataset.act),
            bars: document.querySelectorAll('#home header,#home nav,#home footer').length,
            reachable: buttons.map(button => {
                const r = box(button);
                return button.contains(document.elementFromPoint(r.x+r.width/2, r.y+r.height/2));
            })
        };
    }""")
    boxes = geometry['buttons']
    assert not geometry['bars'] and all(geometry['reachable']), geometry
    # The sample library fits in one lower 4x3 page. In the wider,
    # two-row upper assignment it needs a pair of paging controls.
    expect(grid.locator('html')).to_have_attribute('data-screen','upper' if upper else 'lower')
    expected = ['custom','quick','search','settings']
    if upper:
        expected += ['prev','next']
    assert sorted(geometry['actions']) == sorted(expected), geometry
    for box in boxes:
        assert box['left'] >= -0.5 and box['right'] <= geometry['width'] + 0.5, geometry
        assert box['top'] >= -0.5 and box['bottom'] <= geometry['height'] + 0.5, geometry
    assert all(b['height'] >= 48 and b['width'] >= 48 for b in boxes), geometry
    for k,a in enumerate(boxes):
        for b in boxes[k+1:]:
            assert a['right']<=b['left'] or b['right']<=a['left'] or a['bottom']<=b['top'] or b['bottom']<=a['top'],geometry
    print('Action sizes', [(round(b['width']),round(b['height'])) for b in boxes], flush=True)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for w,h in [(864,1080),(390,844),(1366,768)]:
        print('Testing', w,h,flush=True)
        page = browser.new_page(viewport=dict(width=w,height=h))
        page.set_default_timeout(6500)
        errors = []
        page.on('pageerror',lambda exc: errors.append(str(exc)))
        page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
        grid = page.frame(name='cartigan-preview')
        skip = grid.get_by_text('Skip setup',exact=True)
        skip.wait_for()
        swap = page.locator('#swap')
        for state in ('true','false'):
            swap.click()
            expect(swap).to_have_attribute('aria-pressed',state)
            expect(skip).to_be_visible()
        grid.get_by_text('Get started', exact=True).click()
        heading = grid.locator('.tour h2')
        focus = grid.locator('.tour button.current span')
        expect(heading).to_have_text('Find your look')
        grid.evaluate("receive('input','down')")
        expect(focus).to_have_text('Mint Waves')
        for state in ('true','false'):
            swap.click()
            expect(swap).to_have_attribute('aria-pressed',state)
            expect(heading).to_have_text('Find your look')
            expect(focus).to_have_text('Mint Waves')
            grid.evaluate("receive('input','up')")
            expect(focus).to_have_text('Continue')
            grid.evaluate("receive('input','down')")
        grid.evaluate("receive('input','up'); receive('input','a')")
        expect(heading).to_have_text('Bring your games')
        grid.evaluate("receive('input','b'); receive('input','b')")
        skip.click()
        for state in ('true','false'):
            swap.click()
            expect(swap).to_have_attribute('aria-pressed', state)
            grid.wait_for_timeout(300)
            verify_controls(grid, upper=state=='true')
        assert not errors, errors
        page.close()
    browser.close()
