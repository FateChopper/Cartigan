"""Exercise the dual simulator with mouse drags, scenes, swaps and TV docking."""
import os
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright, expect


def drag(page, selector, x_offset):
    stick = page.locator(selector)
    stick.scroll_into_view_if_needed()
    box = stick.bounding_box()
    x, y = box["x"] + box["width"]/2, box["y"] + box["height"]/2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x+x_offset, y)
    page.mouse.up()
    assert stick.evaluate("el=>!el.style.getPropertyValue('--x')")


def fits(grid, selector):
    section = grid.locator(selector)
    expect(section).to_be_visible()
    geometry = section.evaluate("""el => {
        const last = el.querySelector('button:last-child').getBoundingClientRect();
        return {
            width: el.clientWidth, height: el.clientHeight,
            scrollWidth: el.scrollWidth, scrollHeight: el.scrollHeight,
            frameWidth: innerWidth, frameHeight: innerHeight,
            lastTop: last.top, lastBottom: last.bottom
        };
    }""")
    assert geometry['scrollHeight'] <= geometry['height'] + 1, (selector, geometry)
    assert geometry['scrollWidth'] <= geometry['width'] + 1, (selector, geometry)
    assert -1 <= geometry['lastTop'] < geometry['lastBottom'] <= geometry['frameHeight'] + 1, (selector, geometry)


def check(page, path, width):
    errors = []
    page.on('pageerror', lambda err: errors.append(str(err)))
    page.set_default_timeout(3500)
    page.goto(path.resolve().as_uri()+'#setup')
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')

    def profile():
        return grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")

    def key(which):
        page.locator('.controls [data-key="'+which+'"]').first.click()

    swap = page.locator('#swap')
    scene = page.locator('#scenes')
    dock = page.locator('#sim-tv')
    grid.get_by_text("Skip setup", exact=True).wait_for()
    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
    fits(grid,'.tour')
    scene.click()
    expect(grid.locator('.tour')).to_be_visible()
    if width <= 620:
        page.locator('#zoom').click()
    for _ in range(2):
        swap.click()
        expect(grid.locator(".tour")).to_be_visible()
    key('b')
    expect(grid.locator('.ld-folders')).to_be_visible()
    expect(grid.locator('#toast')).to_be_hidden(timeout=1000)
    page.locator('button[data-finish=iris]').click()
    expect(page.locator('body')).to_have_attribute('data-finish','iris')
    key('a')
    title = stage.locator('#name')
    expect(title).to_have_text('Alpine Rush')
    drag(page,'.stick:not(.right)',45)
    expect(title).to_have_text('Ember Vale')
    page.wait_for_timeout(490)
    expect(title).to_have_text('Ember Vale')
    drag(page,'.stick.right',45)
    chosen = grid.locator('.ld-slot.chosen')
    assert chosen.get_attribute('aria-label') not in ['Alpine Rush','Ember Vale']
    game = chosen.get_attribute('data-id')
    chosen_title = chosen.get_attribute('aria-label')
    expect(title).to_have_text(chosen_title)
    initial = profile()
    scene.click()
    expect(grid.locator('#sheet h2')).to_have_text('Scene studio')
    fits(grid,'.studio-grid')
    key('right')
    key('a')
    expected = dict(theme='Night Glass',track='Polar Lights',boot='Starmap',
                    transition='Fan',shell='Glass',style='Magnetic',wallpaper='Auto',accent='')
    assert profile() == {**initial, **expected}
    for frame in [grid,stage]:
        expect(frame.locator('html')).to_have_attribute('data-theme',expected['theme'])
    expect(chosen).to_have_attribute('data-id',game)
    scene.click()
    fits(grid,'.studio-grid')
    grid.get_by_text("Undo last scene",exact=True).click()
    assert profile() == initial
    for swapped in [True, False, True, False]:
        swap.click()
        expect(swap).to_have_attribute('aria-pressed',str(swapped).lower())
        dock.click()
        expect(grid.locator('.ld-tv')).to_be_visible()
        expect(chosen).to_have_attribute('data-id',game)
        expect(swap).to_be_disabled()
        dock.click()
        expect(swap).to_have_attribute('aria-pressed',str(swapped).lower())
        expect(title).to_have_text(chosen_title)
        expect(chosen).to_have_attribute('data-id',game)
    page.locator('#device-home').click()
    key('a')
    expect(chosen).to_have_attribute('data-id',game)
    page.locator('.return').click()
    expect(grid.locator('.ld-folders')).to_be_visible()
    scene.click()
    grid.locator('.studio-next').click()
    grid.get_by_text('Ultraviolet',exact=True).first.click()
    page.reload()
    expect(page.locator('body')).to_have_attribute('data-finish','iris')
    expect(page.frame(name='cartigan-preview').locator('html')).to_have_attribute('data-theme','Ultraviolet')
    assert not errors, errors


with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.getenv('CHROME'))
    path = Path(sys.argv[1] if len(sys.argv)>1 else 'Cartigan-R8-Dual.html')
    for w,h in [(1366,768),(390,844),(864,1080),(320,568),(1280,720)]:
        page = browser.new_page(offline=True,viewport={'width':w,'height':h},reduced_motion='reduce')
        check(page,path,w)
        print(w,h,'geometry, controls, scenes, undo, docked selection, reload passed',flush=True)
        page.close()
    browser.close()
