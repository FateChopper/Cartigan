"""Exercise the standalone Dual HTML in-game companion in an offline browser."""
from pathlib import Path
import os
import sys

from playwright.sync_api import expect, sync_playwright


def check(browser, file, width, height):
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport=dict(width=width,height=height))
    page.set_default_timeout(10000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.on('request', lambda r: errors.append('network') if r.url.startswith(('http:', 'https:')) else None)
    page.goto(file.resolve().as_uri())
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    folder = grid.locator('.ld-folder.chosen')
    selected = grid.locator('.ld-slot.chosen')
    button = page.locator('#sim-game')
    panel = page.locator('#playmat')
    swap = page.locator('#swap')
    dock = page.locator('#sim-tv')
    folder.first.wait_for()

    def pad(*keys):
        grid.evaluate("keys=>keys.forEach(k=>receive('input',k))", keys)

    def profile():
        return grid.evaluate("localStorage.getItem('thorbit-r3')")

    def enter(title, system):
        button.click()
        expect(button).to_have_attribute('aria-pressed','true')
        expect(panel).to_be_visible()
        expect(swap).to_be_hidden()
        expect(dock).to_be_hidden()
        expect(page.locator('#grid')).to_be_hidden()
        expect(stage.locator('#name')).to_have_text(title)
        mat = page.frame(name='cartigan-playmat')
        expect(mat.locator('body')).to_contain_text(title)
        expect(mat.locator('body')).to_contain_text(system)
        expect(mat.locator('#live')).to_be_visible()
        expect(mat.locator('#live h1')).to_have_text(title)
        expect(mat.locator('#poster')).to_be_visible()
        mat.wait_for_function("document.querySelector('#poster').naturalWidth>0")
        assert page.evaluate("""()=>{
          const r=el=>document.querySelector(el).getBoundingClientRect();
          const a=r('#stage'), b=r('#playmat'), c=r('#frame');
          return (a.bottom<=b.top||a.right<=b.left) && b.left>=c.left &&
            b.right<=c.right+1 && b.bottom<=c.bottom+1 &&
            document.documentElement.scrollWidth<=innerWidth+1;
        }""")
        for key in ('s','m','w','ArrowRight','?'):
            page.keyboard.press(key)
        expect(grid.locator('#sheet')).to_be_hidden()
        expect(page.locator('#keymap')).to_be_hidden()
        expect(stage.locator('#name')).to_have_text(title)

    initial = profile()
    enter('Alpine Rush','3DS')
    mat = page.frame(name='cartigan-playmat')
    expect(mat.locator('#cart')).to_be_visible()
    expect(mat.locator('#elapsed-live')).to_have_text('0:00')
    panel.focus()
    page.keyboard.press('Escape')
    expect(panel).to_have_count(0)
    expect(folder).to_have_attribute('data-id','all')
    assert profile()==initial
    pad('a','right')
    expect(selected).to_have_attribute('aria-label','Ember Vale')
    swap.click()
    saved = profile()
    enter('Ember Vale','Switch')
    button.click()
    expect(panel).to_have_count(0)
    expect(swap).to_have_attribute('aria-pressed','true')
    expect(selected).to_have_attribute('aria-label','Ember Vale')
    assert profile()==saved
    pad('start')
    expect(button).to_be_disabled()
    pad('b')
    expect(button).to_be_enabled()
    dock.click()
    expect(button).to_be_disabled()
    dock.click()
    expect(button).to_be_enabled()
    expect(selected).to_have_attribute('aria-label','Ember Vale')
    assert not errors, errors
    print('PASS',width,height,'companion, focus, privacy, menu/dock guards and swap restore',flush=True)
    page.close()


def controls(browser, file, shots=None):
    page = browser.new_page(offline=True, reduced_motion='reduce',has_touch=True,
                            viewport=dict(width=920,height=1080))
    page.clock.install()
    page.set_default_timeout(10000)
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
      companionGallery:true,music:false,idleDelay:5,theme:'Night Glass',tourDone:true,boot:'Off'
    }));""")
    page.goto(file.resolve().as_uri())
    page.locator('#sim-game').click()
    mat = page.frame(name='cartigan-playmat')
    panel = page.locator('#playmat')

    def tap(name):
        mat.get_by_role('button',name=name,exact=True).tap()

    def capture(name):
        if shots:
            panel.screenshot(path=shots / (name+'.png'))

    expect(mat.locator('#cart')).to_be_hidden()
    expect(mat.locator('#cover')).to_have_attribute('width','366')
    expect(mat.locator('body')).to_have_class('dark')
    expect(mat.locator('#elapsed')).to_have_text('0:00')
    capture('gallery')
    tap('Controls')
    tap('Stay bright')
    capture('controls')
    page.clock.fast_forward(60050)
    expect(mat.locator('#elapsed')).to_have_text('0:01')
    expect(mat.locator('#veil')).not_to_have_class('dimmed')
    tap('Auto dim')
    tap('Artwork')
    expect(mat.locator('#full')).to_be_visible()
    assert mat.locator('#full').evaluate("img=>img.naturalWidth>0")
    capture('artwork')
    tap('Controls')
    tap('Details')
    page.clock.fast_forward(5100)
    expect(mat.locator('#veil')).to_have_class('dimmed')
    mat.locator('#veil').tap()
    expect(mat.locator('#veil')).not_to_have_class('dimmed')
    expect(mat.locator('#tools')).to_be_hidden()
    tap('Controls')
    tap('Back')
    tap('Controls')
    tap('Hide panel')
    expect(panel).to_have_count(0)
    expect(page.locator('#grid')).to_be_visible()
    print('PASS Gallery, artwork, elapsed clock, idle dim, wake, Back and Hide panel')
    page.close()


if __name__ == '__main__':
    with sync_playwright() as api:
        chromium = api.chromium.launch(executable_path=os.environ.get('CHROME'))
        for size in [(1366,768),(320,568),(568,320),(920,1080)]:
            check(chromium, Path(sys.argv[1]), *size)
        controls(chromium,Path(sys.argv[1]),Path(sys.argv[2]) if len(sys.argv)>2 else None)
        page=chromium.new_page(offline=True,viewport={'width':920,'height':1080})
        page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
          companionFace:'Cartridge',tourDone:true,boot:'Off'
        }))""")
        page.goto(Path(sys.argv[1]).resolve().as_uri())
        page.locator('#sim-game').click()
        mat=page.frame(name='cartigan-playmat')
        expect(mat.locator('#cover')).to_have_attribute('width','122')
        expect(mat.locator('#cart')).to_be_visible()
        expect(mat.locator('#live')).to_be_hidden()
        print('PASS explicit Cartridge style, Spotlight hidden')
        chromium.close()
