"""Check Console hub bank navigation, linked artwork and independent saved orders."""
import json
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright


TOOLS = {
    'picker': 'Play picker', 'later': 'Play later', 'check': 'Library check',
    'layouts': 'Layout slots', 'grid': 'Grid layout', 'scene': 'Scene studio',
    'widgets': 'Widgets', 'emulators': 'Default launchers', 'tuner': 'Audio tuner',
}


def check(browser, path, dual):
    viewport = dict(width=920, height=1100) if dual else dict(width=640, height=440)
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce', viewport=viewport)
    page.set_default_timeout(5000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    profile = dict(boot='Off', tourDone=True, music=False, motion=False,
                   recent=['demo1', 'demo2'], hubTiles=['shelf', 'find'],
                   hubExtras=['bad-id', 'picker', 'picker', '__proto__'])
    page.add_init_script("if(window===top && !localStorage.getItem('thorbit-r3')) "
                         "localStorage.setItem('thorbit-r3', JSON.stringify(" + json.dumps(profile) + "))")
    url = 'https://cartigan.test/' + path.name
    page.route(url, lambda route: route.fulfill(body=path.read_bytes(), content_type='text/html'))
    page.goto(url)

    def grid():
        return page.frame(name='cartigan-preview') if dual else page.main_frame

    def key(*names):
        for name in names:
            grid().evaluate("key=>receive('input',key)", name)

    def saved():
        return grid().evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")

    def order():
        return grid().locator('[data-tool]').evaluate_all("els => els.map(b => b.dataset.tool)")

    def lead(title):
        expect(grid().locator('.deck-lead')).to_contain_text(title)
        if dual:
            expect(page.frame(name='cartigan-stage').locator('#name')).to_have_text(title)

    grid().locator('.ld-folder.chosen').first.wait_for()
    key('hub')
    primary = order()
    assert primary[:2] == ['shelf', 'find']
    lead('Ember Vale')
    key('r')
    lead('Orbital Drift')
    grid().evaluate("receive('stageTap', 'demo1')")
    lead('Orbital Drift')
    assert saved()['recent'] == profile['recent']
    key('l', 'y')
    lead('Ember Vale')
    assert order() == list(TOOLS)

    # Both touch and controller switches should leave the other bank unchanged.
    bank = grid().locator('.deck-bank')
    bank.press('Enter')
    assert order() == primary
    bank.tap()
    assert order() == list(TOOLS)
    for tool, title in TOOLS.items():
        grid().locator(f'[data-tool="{tool}"]').click()
        expect(grid().locator('#sheet h2').first).to_contain_text(title)
        key('b')
        expect(grid().locator('.deck20 .current')).to_have_attribute('data-tool', tool)
        lead('Ember Vale')

    # Start each arrangement on the first extra tile.
    key('b', 'hub', 'y', 'x', 'right', 'a')
    assert order()[:2] == ['later', 'picker']
    key('b')
    assert order() == list(TOOLS)
    key('x', 'right', 'a', 'start')
    expected = ['later', 'picker', *list(TOOLS)[2:]]
    assert saved()['hubExtras'] == expected
    assert saved()['hubTiles'] == profile['hubTiles']
    page.reload()
    grid().locator('.ld-folder.chosen').first.wait_for()
    key('hub')
    assert order() == primary
    key('y')
    assert order() == expected
    key('b')
    if dual:
        expect(page.frame(name='cartigan-stage').locator('#name')).to_have_text('Game Library')
    assert not errors, errors
    print('PASS', path.name, 'two banks, nine tool returns, stage, stale tap, cancel, save and reload')
    page.close()


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: hub_pages.py Preview.html Dual.html')
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for index, name in enumerate(sys.argv[1:]):
            check(chromium, Path(name), dual=bool(index))
        chromium.close()
