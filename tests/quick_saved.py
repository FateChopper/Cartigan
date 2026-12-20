"""Direct access to saved lists, search and cancellation through Quick."""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for dual, doc in enumerate(sys.argv[1:]):
        page = browser.new_page(offline=True, reduced_motion='reduce',viewport=dict(width=920,height=1100 if dual else 520))
        page.set_default_timeout(3500)
        page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
            boot:'Off',tourDone:true,music:false,recent:[],favorites:['demo0','demo1'],pins:['demo2'],later:['demo6','demo11']
        }))""")
        page.goto(Path(doc).resolve().as_uri())
        grid=page.frame(name='cartigan-preview') if dual else page.main_frame
        def keys(*values):
            grid.evaluate('keys=>keys.forEach(k=>receive("input",k))',list(values))
        title=grid.locator('.qp-art + strong')
        keys('quick','r3','r')
        expect(title).to_have_text('Alpine Rush')
        keys('select')
        expect(grid.locator('.cq-keys')).to_be_visible()
        if dual:
            assert page.locator('#grid').bounding_box()['y'] < page.locator('#stage').bounding_box()['y']
        field=grid.locator('.cq-keys input')
        field.fill('SWITCH ember')
        field.press('Enter')
        expect(title).to_have_text('Ember Vale')
        keys('r')
        expect(title).to_have_text('No matches')
        grid.locator('.qp-find').click()
        expect(title).to_have_text('Orbital Drift')
        grid.locator('.qp-tabs button').get_by_text('Play later',exact=True).click()
        keys('right')
        expect(title).to_have_text('Desert Echo')
        keys('b','b')
        expect(grid.locator('.ld-folder.chosen')).to_have_attribute('data-id','all')
        print('Quick saved game filters passed',Path(doc).name)
        page.close()
    browser.close()
