"""Offline regression checks for Play picker, library, layouts, folder music and queue."""
import json
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright


def check(browser, document, dual):
    size = (920, 1100) if dual else (640, 440)
    page = browser.new_page(viewport=dict(zip(('width', 'height'), size)),
                            offline=True, has_touch=True, reduced_motion='reduce')
    page.set_default_timeout(5000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    profile = dict(boot='Off', tourDone=True, motion=False, music=False, track='Bamboo Rain',
                   favorites=['demo2', 'missing/private'], recent=['demo1'],
                   layout={'handFoldersCols': 3}, later=['demo0', 'offline', 'demo1'])
    page.add_init_script("if(window===top) localStorage.setItem('thorbit-r3', JSON.stringify("
                         + json.dumps(profile) + "))")
    url = 'https://cartigan.test/' + document.name
    page.route(url, lambda route: route.fulfill(body=document.read_bytes(), content_type='text/html'))
    page.goto(url)
    grid = page.frame(name='cartigan-preview') if dual else page.main_frame
    sheet = grid.locator('#sheet')
    grid.locator('.ld-folder.chosen').first.wait_for()

    def saved():
        return grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")

    def press(*keys):
        for key in keys:
            grid.evaluate("key => receive('input', key)", key)

    def choose(label):
        sheet.locator('button').get_by_text(label, exact=True).first.click()

    def open_tool(label):
        press('start')
        choose(label)
        expect(sheet.locator('h2').first).to_have_text(label)

    def check_stage(title):
        if dual:
            expect(page.frame(name='cartigan-stage').locator('#name')).to_have_text(title)

    # No repeats within a pass. A single favorite must never trigger a launch by itself.
    open_tool('Play picker')
    seen = set()
    for i in range(12):
        if i:
            press('x')
        seen.add(sheet.locator('.picker-info strong').inner_text())
    assert len(seen) == 12
    press('l')
    expect(sheet).to_contain_text('Orbital Drift')
    check_stage('Orbital Drift')
    press('b', 'b')
    check_stage('Game Library')
    assert saved()['recent'] == ['demo1']

    # Store a layout, change its dimensions and undo a restore without touching favorites.
    open_tool('Layout slots')
    choose('Save current layout')
    field = sheet.locator('input')
    field.fill('Pocket')
    field.press('Enter')
    expect(sheet).to_contain_text('Pocket')
    press('b')
    choose('Grid layout')
    choose('Large folders')
    assert saved()['layout']['handFoldersCols'] == 2
    open_tool('Layout slots')
    choose('Pocket')
    choose('Restore layout')
    assert saved()['layout']['handFoldersCols'] == 3
    choose('Undo restore')
    assert saved()['layout']['handFoldersCols'] == 2
    assert saved()['favorites'] == profile['favorites']
    press('b', 'b')

    # A folder can keep an override even while the global music switch is off.
    press('y')
    choose('Folder music')
    choose('Tidepool')
    assert saved()['folders']['all']['track'] == 'Tidepool'
    assert saved()['music'] is False
    press('b', 'a')
    assert grid.evaluate('Sound.nowPlaying()') == 'Tidepool'
    press('b')
    assert grid.evaluate('Sound.nowPlaying()') == 'Bamboo Rain'

    open_tool('Play later')
    press('r')
    expect(sheet).to_contain_text('Reconnect your library')
    press('r')
    check_stage('Ember Vale')
    choose('Make first')
    assert saved()['later'] == ['demo1', 'demo0', 'offline']
    choose('Remove')
    press('b')
    assert saved()['later'][0] == 'demo1'
    choose('Remove')
    choose('Remove')
    assert saved()['later'] == ['demo0', 'offline']
    press('b', 'b')

    # Use a synthetic scan to exercise paging, duplicate detection and private identifiers.
    games = [dict(id=str(i), uri='local/'+str(i), system='GBA', title='Sample '+str(i))
             for i in range(7)]
    games[-1]['title'] = ' SAMPLE   0 '
    grid.evaluate("games => receive('roms', JSON.stringify(games))", games)
    before = saved()
    open_tool('Library check')
    choose('Unavailable favorites')
    expect(sheet).not_to_contain_text('missing/private')
    press('b')
    choose('Possible duplicates')
    expect(sheet.locator('button')).to_have_count(3)  # Two matches and Back.
    press('b')
    choose('Missing artwork')
    press('r', 'a')
    expect(sheet).to_be_hidden()
    expect(grid.locator('.ld-slot.chosen').first).to_have_attribute('data-id', '5')
    assert saved() == before
    assert not errors, errors
    print('PASS', document.name, 'picker, layout undo, music, queue, library review', flush=True)
    page.close()


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: recent_tools.py Preview.html Dual.html')
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for i, path in enumerate(sys.argv[1:]):
            check(chromium, Path(path), dual=bool(i))
        chromium.close()
