"""Exercise opt-in idle clock, safe wake and lifecycle in both HTML exports."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect


def run(browser, path, paired):
    page = browser.new_page(offline=True, has_touch=True,
        viewport=dict(width=920, height=1080) if paired else dict(width=480, height=418))
    errors = []
    page.on('pageerror', lambda err: errors.append(str(err)))
    page.set_default_timeout(5000)
    page.clock.install()
    page.add_init_script("""if(window===top&&!localStorage.getItem('thorbit-r3'))
      localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',tourDone:true,music:false}))""")
    url = 'https://cartigan.test/' + path.name
    page.route(url, lambda route: route.fulfill(body=path.read_bytes(), content_type='text/html'))
    page.goto(url)

    def grid():
        return page.frame(name='cartigan-preview') if paired else page.main_frame

    def check(active):
        for frame in ([grid(), page.frame(name='cartigan-stage')] if paired else [grid()]):
            expect(frame.locator('.idle-clock time')).to_have_count(int(active))
            if active:
                expect(frame.locator('.idle-clock time')).not_to_be_empty()
                expect(frame.locator('.idle-clock img')).to_be_visible()

    def key(name):
        grid().evaluate("name=>receive('input',name)",name)

    def choose(*names):
        for name in names:
            grid().locator('#sheet button').get_by_text(name, exact=True).first.click()

    def settings():
        key('start')
        choose('Appearance','Screen saver')

    def delay():
        page.clock.fast_forward(61000)

    def saved():
        return grid().evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).saverMinutes")

    grid().locator('.ld-folder.chosen').first.wait_for()
    delay()
    check(False)
    settings()
    expect(grid().locator('#sheet button.current')).to_contain_text('Off')
    choose('Preview')
    check(True)
    key('a')
    check(False)
    expect(grid().locator('#sheet h2')).to_contain_text('Screen saver')
    choose('Start after','1 min')
    assert saved()==1
    delay()
    check(False)
    page.reload()
    grid().locator('.ld-folder.chosen').first.wait_for()
    delay()
    check(True)
    key('a')
    check(False)
    expect(grid().locator('.ld-folder.chosen')).to_have_count(1)
    delay()
    check(True)
    grid().locator('.idle-clock').tap()
    check(False)
    expect(grid().locator('.ld-folder.chosen')).to_have_count(1)
    delay()
    check(True)
    if paired:
        page.frame(name='cartigan-stage').locator('.idle-clock').tap()
    else:
        page.keyboard.press('Enter')
    check(False)
    expect(grid().locator('#sheet')).to_be_hidden()
    expect(grid().locator('.ld-folder.chosen')).to_have_count(1)
    grid().evaluate("receive('pause','')")
    delay()
    check(False)
    grid().evaluate("receive('resume','')")
    settings()
    choose('Start after','Off')
    assert saved()==0
    page.reload()
    grid().locator('.ld-folder.chosen').first.wait_for()
    delay()
    check(False)
    assert not errors, errors
    page.close()
    print('PASS',path.name,'screen saver settings, timer, dual wake, pause and persistence')


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ['CHROME'])
    for index, file in enumerate(sys.argv[1:3]):
        run(browser,Path(file),bool(index))
    browser.close()
