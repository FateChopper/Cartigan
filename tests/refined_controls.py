"""Check the paired launcher controls with one offline Dual HTML file."""
import os
import sys
from pathlib import Path

from playwright.sync_api import expect, sync_playwright


def check(browser, file):
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport={'width': 920, 'height': 1080})
    page.set_default_timeout(3500)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""if (window === top) localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off', tourDone:true, music:false, motion:false,
          layout:{handFoldersCols:3, handFoldersRows:2, handGamesCols:3, handGamesRows:2}}))""")
    url = 'https://cartigan.test/' + file.name
    page.route(url, lambda route: route.fulfill(body=file.read_bytes(), content_type='text/html'))
    page.goto(url)
    grid = page.frame(name='cartigan-preview')
    home = grid.locator('.ld-folder.chosen')
    game = grid.locator('.ld-slot.chosen')
    rail = grid.locator('.drawer-rail')
    shortcut = grid.locator('.home-ribbon button:focus')

    def pad(*keys):
        grid.evaluate("keys => keys.forEach(key => receive('input', key))", keys)

    def jump(kind, index, target):
        button = grid.locator(f'[data-act="{kind}Page"][data-index="{index}"]')
        button.tap()
        expect(button).to_have_attribute('aria-current', 'page')
        expect(home if kind == 'folder' else game).to_have_attribute('data-index', str(target))

    def corners():
        buttons = grid.locator('.ld-tool:is(.nw,.ne,.sw,.se)')
        expect(buttons).to_have_count(4)
        sizes = buttons.evaluate_all("""buttons => buttons.map(button => {
          const a = button.getBoundingClientRect(), b = button.querySelector('svg').getBoundingClientRect();
          return [a.width,a.height,b.width,b.height,
            button.contains(document.elementFromPoint(a.x+a.width/2, a.y+a.height/2))];
        })""")
        for width, height, x, y, reachable in sizes:
            assert min(width, height) >= 48 and 0 < min(x, y) <= max(x, y) <= 17 and reachable, sizes

    home.wait_for()
    corners()
    # Enter must activate the button reached by Tab, not the selected folder.
    for before, action, title in [('quick', 'search', 'Search titles and systems'),
                                  ('search', 'settings', 'Settings')]:
        grid.locator(f'.ld-tool[data-act="{before}"]').focus()
        page.keyboard.press('Tab')
        expect(grid.locator(f'.ld-tool[data-act="{action}"]')).to_be_focused()
        page.keyboard.press('Enter')
        expect(grid.locator('#sheet h2').first).to_contain_text(title)
        page.keyboard.press('Escape')
        expect(grid.locator('#sheet')).to_be_hidden()

    # Both pages enter the shortcut dock from their first row and return to the same cell.
    pad('right')
    for index in (0, 1):
        jump('folder', index, 6 * index + 1)
        pad('up', 'right')
        expect(shortcut).to_have_attribute('data-index', '3')
        pad('b' if index else 'down')
        expect(shortcut).to_have_count(0)
        expect(home).to_have_attribute('data-index', str(6 * index + 1))
    jump('folder', 0, 1)
    pad('left', 'a', 'right', 'right')
    corners()
    jump('game', 1, 8)
    jump('game', 0, 2)
    rail.tap()
    expect(home).to_have_attribute('data-index', '0')

    pad('a')
    expect(game).to_have_attribute('data-index', '2')
    box = rail.bounding_box()
    x, y = box['x'] + box['width']/2, box['y'] + box['height']/2
    for distance in (12, 95):
        page.mouse.move(x, y)
        page.mouse.down()
        page.mouse.move(x, y + distance, steps=6)
        page.mouse.up()
        if distance == 12:
            expect(rail).to_be_visible()
    expect(home).to_have_attribute('data-index', '0')

    # Exercise the same scan event as Android, without exposing any real files.
    games = [dict(id=str(i), title=f'Game {i:02}', system='GBA', uri=f'fixture/{i}')
             for i in range(40)]
    grid.evaluate("games => receive('roms', JSON.stringify(games))", games)
    pad('a')
    slider = grid.locator('.page-strip input')
    expect(slider).to_have_attribute('max', '7')
    offset = int(game.get_attribute('data-index'))
    slider.press('End')
    expect(slider).to_have_value('7')
    expect(game).to_have_attribute('data-index', str(min(36 + offset, 39)))
    slider.press('Home')
    expect(slider).to_have_value('1')
    expect(game).to_have_attribute('data-index', str(min(offset, 3)))
    assert not errors, errors
    page.close()
    print('PASS', file.name, 'corner controls, dock, page jumps, drawer and 40-title range')


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('Usage: refined_controls.py Dual.html')
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        check(chromium, Path(sys.argv[1]))
        chromium.close()
