"""Assert one solid mesh per featured view without duplicating grid art."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import os
import sys


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(viewport=dict(width=960,height=540), offline=True)
    page.set_default_timeout(6500)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
    page.get_by_text('Skip setup',exact=True).click()
    page.wait_for_selector('.ld-folder.chosen')
    page.evaluate("receive('input','a')")
    page.wait_for_selector('.ld-grid .ld-slot.chosen')
    def check_mesh(where):
        assert page.locator(where+' .pack-edge').count()==14, where
        assert page.locator('.pack-edge').count()==14, where
        assert page.locator('.ld-grid .game-pack').count()==0
        assert page.locator(where+' .game-pack').evaluate("""el => {
            const depth = sel => new DOMMatrixReadOnly(getComputedStyle(el.querySelector(sel)).transform).m43;
            const r=el.getBoundingClientRect();
            const visible = r.width>40 && r.height>40 && r.left>=0 && r.right<=innerWidth;
            return visible && depth('.ld-cart')>0 && depth('.ld-reverse')<0;
        }"""),where
    check_mesh('.ld-hero')
    if os.getenv('CAPTURE'): page.screenshot(path='solo.png')
    page.evaluate("act('view')")
    page.wait_for_selector('.ld-shelf .chosen')
    check_mesh('.ld-shelf .chosen')
    if os.getenv('CAPTURE'): page.screenshot(path='shelf.png')
    page.evaluate("""()=>{
        window.art = document.querySelector('.ld-slot.chosen .ld-cover img');
        receive('input','right');
    }""")
    check_mesh('.ld-shelf .chosen')
    assert page.evaluate("art && art.isConnected && !art.closest('.chosen')")
    assert page.locator('.ld-slot:not(.chosen) .ld-reverse').count()==0
    assert not errors,errors
    page.close()
    page = browser.new_page(viewport=dict(width=1366,height=768),offline=True,reduced_motion='reduce')
    page.set_default_timeout(8000)
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(Path(sys.argv[-1]).resolve().as_uri()+'#setup')
    grid = page.frame(name='cartigan-preview')
    grid.get_by_text('Skip setup',exact=True).click()
    page.locator('#sim-tv').click()
    grid.wait_for_selector('.ld-tv .ld-hero')
    assert grid.locator('.ld-tv .ld-hero .pack-edge').count()==14
    assert grid.locator('.ld-tv .ld-grid .pack-edge').count()==0
    assert not errors,errors
    print('Verified single-screen, dock and focused shelf models and retained off-focus artwork')
    browser.close()
