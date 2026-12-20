"""Check the opt-in finish, including persistence and hidden counts. Pass Dual.html."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport={'width': 1366, 'height': 900})
    page.set_default_timeout(5000)
    page.add_init_script("""if(window===top&&!localStorage.getItem('thorbit-r3')&&!sessionStorage.getItem('cartigan-reload:'+document.baseURI))
        localStorage.setItem('thorbit-r3', JSON.stringify({tourDone:true,
            boot:'Off',homeCounts:false,folderFinish:'invalid'}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())

    def grid():
        return page.frame(name='cartigan-preview')

    def choose(label):
        grid().locator('#sheet button').get_by_text(label, exact=True).first.click()

    tile = grid().locator('.ld-folder.chosen').first
    tile.wait_for()
    box = tile.bounding_box()
    expect(grid().locator('html')).to_have_attribute('data-folder-finish','Classic')
    page.keyboard.press('s')
    choose('Appearance')
    choose('Folder display')
    choose('Finish')
    expect(grid().locator('html')).to_have_attribute('data-folder-finish','Frost')
    page.locator('#sim-home').click()
    assert tile.bounding_box() == box
    page.reload()
    expect(grid().locator('html')).to_have_attribute('data-folder-finish','Frost')
    front = grid().locator('.ld-folder.chosen .ld-pocket')
    expect(front.locator('svg')).not_to_have_css('color','rgb(255, 255, 255)')
    expect(front.locator('b')).to_be_hidden()
    page.locator('#sim-tv').click()
    expect(grid().locator('.ld-tv .ld-pocket b').first).to_be_hidden()
    browser.close()
    print('PASS Frost finish, layout, persistence and hidden counts')
