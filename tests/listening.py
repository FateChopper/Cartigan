"""Check independent action sounds and Music room sleep. Supply Preview and Dual HTML."""
import os
from pathlib import Path
import re
import sys

from playwright.sync_api import expect, sync_playwright


def check(browser, path, dual):
    page = browser.new_page(offline=True, viewport=dict(width=920, height=1080))
    page.set_default_timeout(3200)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""{
        const now = Date.now;
        window.elapsed = 0;
        Date.now = () => now() + window.elapsed;
        if (window === top && !localStorage.getItem('thorbit-r3')) localStorage.setItem('thorbit-r3', JSON.stringify({
            boot:'Off', tourDone:true, motion:false, music:false, track:'Last Train',
            musicVolume:45, musicQueue:['Tidepool']
        }));
    }""")
    url = 'https://cartigan.test/' + path.name
    page.route(url, lambda route: route.fulfill(body=path.read_bytes(), content_type='text/html'))
    page.goto(url)
    grid = page.frame(name='cartigan-preview') if dual else page.main_frame
    grid.locator('.ld-folder.chosen').first.wait_for()

    def choose(label):
        grid.locator('#sheet button').get_by_text(label, exact=True).first.click()

    def saved():
        return grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")

    grid.evaluate("act('settings')")
    grid.locator('.settings-header nav').get_by_text('Device', exact=True).click()
    choose('Sound & haptics')
    choose('Bamboo Rain')
    expect(grid.locator('#sheet button.current')).to_contain_text('Full score')
    grid.evaluate("receive('input','down');receive('input','b')")
    assert not saved().get('bambooPiano')
    choose('Bamboo Rain')
    grid.evaluate("receive('input','down');receive('input','a')")
    assert saved()['bambooPiano'] and saved()['track'] == 'Last Train' and not saved()['music']
    page.reload()
    grid = page.frame(name='cartigan-preview') if dual else page.main_frame
    grid.locator('.ld-folder.chosen').first.wait_for()
    grid.evaluate("act('settings')")
    grid.locator('.settings-header nav').get_by_text('Device', exact=True).click()
    choose('Sound & haptics')
    choose('Bamboo Rain')
    expect(grid.locator('#sheet button.current')).to_contain_text('Piano only')
    grid.evaluate("receive('input','b')")
    choose('Action sounds')
    choose('Launch game')
    choose('Porcelain')
    assert not saved().get('cueStyles')
    choose('Apply sound')
    choose('Selection')
    choose('Silent')
    page.keyboard.press('Escape')
    assert saved()['cueStyles'] == {'launch': 'Porcelain'}
    page.keyboard.press('Escape')
    choose('Music room')
    timer = grid.locator('[data-mr="sleep"]')
    timer.click()
    choose('5 minutes')
    expect(timer).to_have_attribute('aria-pressed', 'true')
    assert saved()['music']
    timer.click()
    choose('Cancel timer')
    assert saved()['music']
    timer.click()
    choose('15 minutes')
    grid.evaluate('elapsed += 890000')
    expect(timer).to_have_attribute('aria-label', re.compile('.*[0-9]+s left'))
    grid.evaluate("receive('pause','');elapsed += 15000;receive('resume','')")
    expect(timer).to_have_attribute('aria-pressed', 'false')
    state = saved()
    assert not state['music'] and state['track'] == 'Last Train' and state['musicVolume'] == 45
    assert state['musicQueue'] == ['Tidepool']
    grid.locator('[data-mr="trackBamboo Rain"]').click()
    expect(grid.locator('.mr-status')).to_contain_text('Piano only')
    grid.evaluate("receive('input','b')")
    # The Soundtrack row also displays this track name as a hint.
    grid.locator('#sheet button span').get_by_text('Bamboo Rain', exact=True).click()
    choose('Full score')
    assert not saved()['bambooPiano'] and saved()['musicVolume'] == 45
    assert saved()['track'] == 'Bamboo Rain' and saved()['musicQueue'] == ['Tidepool']
    print('PASS', path.name, 'piano arrangement, cancel, controller, reload, mute and Music room status')
    assert not errors, errors
    print('PASS', path.name, 'action previews, sleep cancellation and background expiry')
    page.close()


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: listening.py Preview.html Dual.html')
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for index, file in enumerate(sys.argv[1:3]):
            check(chromium, Path(file), bool(index))
        chromium.close()
