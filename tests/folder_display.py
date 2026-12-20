"""Folder visibility, artwork and navigation. Pass Preview.html and Dual.html."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect


def check(browser, file, dual):
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport={'width':320, 'height':568 if dual else 240})
    page.set_default_timeout(5000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""if(window===top&&!localStorage.getItem('thorbit-r3')&&!sessionStorage.getItem('cartigan-reload:'+document.baseURI))
        localStorage.setItem('thorbit-r3', JSON.stringify({tourDone:true,boot:'Off',
            folderArt:'invalid',folderNames:'invalid',labels:false,homeCounts:false}))""")
    page.goto(Path(file).resolve().as_uri())

    def grid():
        return page.frame(name='cartigan-preview') if dual else page.main_frame

    def key(name):
        grid().evaluate("value=>receive('input',value)",name)

    def tap(label):
        grid().locator('#sheet button').get_by_text(label,exact=True).first.tap()

    def edit():
        key('start')
        tap('Appearance')
        tap('Folder display')
        assert grid().locator('.folder-display').evaluate(
            'el=>el.scrollWidth<=el.clientWidth+1 && el.scrollHeight<=el.clientHeight+1')

    def exit_panel():
        for _ in range(3):
            key('b')
        expect(grid().locator('#sheet')).to_be_hidden()

    grid().locator('.ld-folder.chosen').first.wait_for()
    edit()
    sample = grid().locator('.folder-display .fs-paper')
    expect(sample.locator('.ld-pocket b')).to_be_hidden()
    expect(sample.locator('.ld-samples i')).to_have_count(3)
    key('right')
    key('down')
    key('right')
    expect(sample.locator('.ld-samples i')).to_have_count(1)
    tap('Names')
    exit_panel()
    expect(grid().locator('.ld-folder.chosen .ld-caption')).to_be_visible()
    expect(grid().locator('.ld-folder:not(.chosen) .ld-caption').first).to_be_hidden()
    expect(grid().locator('.ld-folder.chosen .ld-samples i')).to_have_count(1)
    edit()
    tap('Artwork')
    tap('Counts')
    expect(sample.locator('.ld-pocket b')).to_be_visible()
    grid().wait_for_function("JSON.parse(localStorage.getItem('thorbit-r3')).homeCounts===true", timeout=2500)
    tap('Names')
    exit_panel()
    page.reload()
    first = grid().locator('.ld-folder.chosen')
    expect(first.locator('.ld-pocket b')).to_be_visible()
    expect(first.locator('.ld-caption')).to_be_hidden()
    expect(first).to_have_attribute('aria-label','All games, 12 titles')
    expect(grid().locator('.ld-folder .ld-samples i')).to_have_count(0)
    assert not grid().evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).labels")
    key('a')
    expect(grid().locator('.ld-slot.chosen .ld-caption')).to_be_visible()
    assert not errors, errors
    page.close()
    print('PASS folder preview, art and visibility, touch and D-pad', 'paired' if dual else 'single')


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    check(browser, sys.argv[1], False)
    check(browser, sys.argv[2], True)
    browser.close()
