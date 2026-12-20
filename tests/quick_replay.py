"""Check the Quick recent-game shelf with keyboard and touch."""
from pathlib import Path
import os, sys
from playwright.sync_api import expect, sync_playwright

def check(browser, path, dual):
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=970,height=1100 if dual else 550))
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_default_timeout(3000)
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
      JSON.stringify({boot:'Off',motion:false,tourDone:true,music:false,recent:['demo1','missing','demo2'],
                      favorites:['demo0','demo1'],later:['demo8','demo9'],pins:['demo4']}))""")
    page.goto(path.resolve().as_uri())
    grid = page.frame(name='cartigan-preview') if dual else page.main_frame

    def press(*keys):
        grid.evaluate("keys=>keys.forEach(k=>receive('input',k))",list(keys))

    press('quick','r')
    grid.locator('.cq-recent-key').click()
    expect(grid.locator('.qp-art img')).to_be_visible()
    expect(grid.locator('.qp-art + strong')).to_have_text('Ember Vale')
    press('right')
    expect(grid.locator('.qp-art + strong')).to_have_text('Orbital Drift')
    press('b')
    expect(grid.locator('.cq-recent-key.current')).to_be_focused()
    press('down')
    expect(grid.locator('.cq-controls .current')).to_contain_text('Soundtrack')
    press('r3','x')
    expect(grid.locator('.cq-inbox')).to_be_visible()
    press('b','r3')
    grid.locator('[aria-label="Next game"]').click()
    press('a')
    expect(grid.locator('#sheet')).to_be_hidden()
    expect(grid.locator('.ld-slot.chosen')).to_have_attribute('data-id','demo2')
    assert not errors, errors
    page.close()
    print('Quick recent games passed',path.name)

with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for i, filename in enumerate(sys.argv[1:]):
        check(b,Path(filename),bool(i))
    b.close()
