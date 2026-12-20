"""Offline console entry and compact layout checks for Preview and Dual."""
from pathlib import Path
import os
import sys

from playwright.sync_api import expect, sync_playwright


def check(browser, file, dual):
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport=dict(width=920, height=1080))
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.set_default_timeout(3500)
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
      boot:'Off',tourDone:true,music:false,motion:false,theme:'THEME'}))"""
                         .replace('THEME', 'Midnight' if dual else 'Mint Waves'))
    url = 'https://cartigan.test/' + file.name
    page.route(url, lambda route: route.fulfill(body=file.read_bytes(), content_type='text/html'))
    page.goto(url)
    grid = page.frame(name='cartigan-preview') if dual else page.main_frame
    grid.locator('.ld-folder.chosen').first.wait_for()
    board = grid.locator('.tk-board')
    field = board.locator('input')

    def pad(*keys):
        grid.evaluate("keys=>keys.forEach(key=>receive('input',key))", keys)

    def tap(key):
        board.locator(f'[data-key="{key}"]').tap()

    pad('select')
    expect(field).to_be_focused()
    for width, height in ([(920, 1080)] if dual else [(320, 240), (424, 274), (390, 844), (640, 480)]):
        page.set_viewport_size(dict(width=width, height=height))
        assert board.evaluate("""s => {
          const inside = e => {
            const r = e.getBoundingClientRect();
            const target = document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);
            return r.width>=21 && r.height>=24 && e.contains(target);
          };
          return s.scrollWidth<=s.clientWidth+1 && s.scrollHeight<=s.clientHeight+1 &&
            [...s.querySelectorAll('input,button')].every(inside);
        }"""), (width, height)
    pad('a', 'right', 'l2', 'a', 'y')
    expect(field).to_have_value('qW ')
    pad('l', 'x')
    expect(field).to_have_value('q ')
    tap('clear')
    tap('language')
    tap('α')
    tap('symbols')
    tap('@')
    expect(field).to_have_value('α@')
    field.fill('x' * 240)
    tap('1')
    expect(board.locator('output')).to_have_text('240 / 240')
    pad('b')
    expect(board).to_have_count(0)
    pad('select')
    expect(field).to_have_value('')
    field.fill('Alpine')
    field.press('Enter')
    expect(grid.locator('.ld-slot.chosen')).to_have_count(1)
    assert not errors, errors
    print('PASS', file.name, 'editor keys, compact sizing, cancel and Enter')
    page.close()


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: editor.py Preview.html Dual.html')
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for i, path in enumerate(sys.argv[1:]):
            check(chromium, Path(path), bool(i))
        chromium.close()
