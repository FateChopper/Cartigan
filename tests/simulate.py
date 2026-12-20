"""Upper AYN controls and on-screen Quick are independent in the dual simulator."""
import os
import sys
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

demo = Path(sys.argv[1] if len(sys.argv) > 1 else "Cartigan-R8-Dual.html")
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for width, height in [(320, 720), (864, 1080), (1366, 768), (844, 390)]:
        page = browser.new_page(viewport=dict(width=width, height=height), reduced_motion='reduce',
                                has_touch=True, offline=True)
        page.set_default_timeout(3200)
        errors = []
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.goto(demo.resolve().as_uri() + '#setup')
        grid = page.frame(name='cartigan-preview')
        grid.get_by_text('Skip setup', exact=True).click()
        panel = page.locator('#ayn-controls')
        selected = panel.locator('[aria-current=true]')
        ayn = page.locator('#sim-ayn')
        home = page.locator('#sim-home')
        sheet = grid.locator('#sheet')

        def keys(*sequence):
            grid.evaluate("keys=>keys.forEach(key=>receive('input',key))", sequence)

        def on_top():
            expect(panel).to_be_visible()
            expect(ayn).to_have_attribute('aria-pressed', 'true')
            assert page.evaluate("""()=>{
              const box=quickControls.getBoundingClientRect();
              const top=(frame.classList.contains('swap')?grid:stage).getBoundingClientRect();
              return box.top>=top.top && box.left>=top.left && box.right<=top.right &&
                box.bottom<=top.bottom && shortcuts.every(b=>b.clientWidth>=b.scrollWidth-1);
            }""")

        for swapped in [False, True]:
            if swapped:
                page.locator('#swap').click()
            keys('start')
            grid.locator('.settings-header nav').get_by_text('Device', exact=True).tap()
            grid.get_by_text('Displays & controls', exact=True).tap()
            grid.get_by_text('Test AYN button', exact=True).tap()
            expect(grid.get_by_text('Cancel test', exact=True)).to_be_visible()
            ayn.tap()
            expect(grid.get_by_text('Simulated input only', exact=True)).to_be_visible()
            expect(panel).to_be_hidden()
            home.click()

            # Explicit Quick still routes to the full panel.
            grid.locator('[data-act=quick]').first.click()
            expect(grid.locator('section.cq')).to_be_visible()
            expect(ayn).to_have_attribute('aria-pressed', 'false')
            home.click()
            expect(sheet).to_be_hidden()

            keys('a', 'right')
            title = grid.locator('.ld-slot.chosen')
            choice = title.get_attribute('data-id')
            for target in ['#grid', '#stage', '#sim-ayn']:
                page.locator(target).focus()
                page.keyboard.press('m')
                on_top()
                assert page.evaluate("frame.classList.contains('swap')") == swapped
                expect(sheet).to_be_hidden()
                page.keyboard.press('ArrowRight')
                expect(selected).to_have_text('Bluetooth')
                page.keyboard.press('Escape')
                expect(panel).to_be_hidden()
                expect(title).to_have_attribute('data-id', choice)

            ayn.tap()
            keys('left')
            expect(selected).to_have_text('Sound')
            keys('a')
            expect(panel).to_be_hidden()
            expect(page.locator('#ayn-layer output')).to_contain_text('Sound settings')
            expect(title).to_have_attribute('data-id', choice)
            home.click()
            grid.locator('.ld-folders').wait_for()
            keys('a')
            expect(title).to_have_attribute('data-id', choice)
            home.click()
            expect(page.locator('#swap')).to_have_attribute('aria-pressed', str(swapped).lower())

            keys('select')
            field = sheet.locator('input')
            field.fill('Retro')
            field.evaluate("el=>el.setSelectionRange(2,2)")
            ayn.tap()
            on_top()
            if page.locator('.controls [data-key=left]').is_visible():
                page.locator('.controls [data-key=left]').tap()
                expect(selected).to_have_text('Sound')
                for stick, target in [('l3', 'Wi-Fi'), ('r3', 'Bluetooth')]:
                    box = page.locator(f'.controls [data-key={stick}]').bounding_box()
                    x, y = box['x'] + box['width']/2, box['y'] + box['height']/2
                    page.mouse.move(x, y)
                    page.mouse.down()
                    page.mouse.move(x + 28, y, steps=3)
                    page.mouse.up()
                    expect(selected).to_have_text(target)
                page.locator('.controls [data-key=b]').first.tap()
            else:
                ayn.tap()
            expect(panel).to_be_hidden()
            expect(field).to_be_focused()
            page.keyboard.press('m')
            expect(field).to_have_value('Remtro')
            keys('b')

        page.locator('#sim-game').click()
        expect(page.locator('#playmat')).to_be_visible()
        ayn.evaluate('button=>button.click()')
        expect(panel).to_be_hidden()
        page.locator('#sim-game').click()
        page.locator('#sim-tv').click()
        page.locator('#frame.single').wait_for()
        ayn.tap()
        expect(panel).to_be_hidden()
        assert not errors, errors
        print('PASS AYN, full Quick, focus, swap, game and TV', width, height)
        page.close()
    browser.close()
