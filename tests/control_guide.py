"""Control tips stay legible without dragging the sheet on small screens."""
import os
import sys
from pathlib import Path

from playwright.sync_api import expect, sync_playwright


index = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
entry = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else index
sizes = [(320, 240), (280, 230), (440, 384), (559, 315), (960, 540), (720, 621)]

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce')
    page.set_default_timeout(2500)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script('window.Thor={buzz(){},send(){}}')
    page.goto(entry.as_uri())
    guide = page.locator('.control-guide')
    page_number = guide.locator('output')

    def press(*keys):
        page.evaluate("keys=>keys.forEach(key=>receive('input',key))", keys)

    for theme in ('Mint Waves', 'Night Glass'):
        page.evaluate("""theme=>{
          receive('profile', JSON.stringify({theme,tourDone:true,boot:'Off',music:false,sfx:false}));
          receive('dual','true');
          receive('roms','[]');
        }""", theme)
        press('start', 'l', 'down', 'down', 'down', 'a')
        expect(guide.locator('button.current')).to_contain_text('Next')
        page.evaluate('document.fonts.ready')
        for width, height in sizes:
            page.set_viewport_size({'width': width, 'height': height})
            for number in range(1, 9):
                expect(page_number).to_have_text(f'{number} / 8')
                assert guide.evaluate("""panel=>{
                    const body=panel.querySelector('.guide-body');
                    const fits=[panel,body].every(node=>node.scrollWidth<=node.clientWidth+1 &&
                        node.scrollHeight<=node.clientHeight+1);
                    const accessible=[...panel.querySelectorAll('button')].every(button=>{
                        const r=button.getBoundingClientRect();
                        return r.top>=0 && r.bottom<=innerHeight &&
                          button.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
                    });
                    return fits && accessible && panel.querySelectorAll('button.current').length===1;
                }"""), (theme, width, height, number)
                press('r' if number % 2 else 'right')
            expect(guide.get_by_role('img')).to_be_visible()
        press('a', 'down')
        expect(guide.locator('button.current')).to_contain_text('Back')
        press('left')
        expect(guide.get_by_role('img')).to_be_visible()
        press('l')
        expect(page_number).to_have_text('8 / 8')
        guide.get_by_text('Next', exact=True).tap()
        expect(page_number).to_have_text('1 / 8')
        guide.get_by_text('Prev', exact=True).tap()
        expect(page_number).to_have_text('8 / 8')
        guide.get_by_text('Back', exact=True).tap()
        expect(page.locator('.preferences > button.current span')).to_have_text('Controls')
        press('a', 'b')
        expect(page.locator('.preferences > button.current span')).to_have_text('Controls')
        press('b')
    assert not errors, errors
    browser.close()
print('PASS Controls guide on six layouts and two themes, page keys, touch and return focus')
