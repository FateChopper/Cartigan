"""Quick folder browsing on both offline previews."""
from pathlib import Path
import os
import sys
from playwright.sync_api import expect, sync_playwright


def exercise(browser, path, dual):
    page=browser.new_page(offline=True, reduced_motion='reduce', viewport={'width':920,'height':1100 if dual else 520})
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({tourDone:true,boot:'Off',favorites:['demo1'],music:false}))""")
    page.goto(path.resolve().as_uri())
    grid=page.frame(name='cartigan-preview') if dual else page.main_frame
    page.set_default_timeout(3000)

    def keys(*names):
        grid.evaluate("names=>names.forEach(k=>receive('input',k))",list(names))

    jump=grid.locator('.cq-jump')
    keys('quick','r')
    grid.locator('.cq-folder-key').click()
    expect(jump.locator('.current')).to_have_attribute('aria-label','Open All games')
    keys('r2')
    expect(jump.locator('.current')).to_have_attribute('aria-label','Open Favorites')
    keys('b')
    expect(grid.locator('.cq-folder-key.current')).to_be_focused()
    keys('down')
    expect(grid.locator('.cq-controls .current')).to_contain_text('Soundtrack')
    keys('b')
    expect(grid.locator('.ld-folder.chosen')).to_have_attribute('data-id','all')

    keys('quick','r2','select')
    expect(grid.locator('#sheet')).to_be_hidden()
    expect(grid.locator('.ld-slot.chosen')).to_have_attribute('data-id','demo1')
    keys('quick','select','left','a')
    expect(grid.locator('#sheet')).to_be_hidden()
    expect(grid.locator('.ld-slot.chosen')).to_have_attribute('data-id','demo0')
    keys('b','quick','select')
    for width,height in [(320,180),(390,660),(1280,720)] if not dual else [(920,1100),(390,844)]:
        page.set_viewport_size(dict(width=width,height=height))
        page.wait_for_timeout(90)
        assert jump.evaluate("""panel=>[...panel.querySelectorAll('button')].every(key=>{
            const r=key.getBoundingClientRect();
            return key.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))&&
               r.left>=-1&&r.right<=innerWidth+1&&r.top>=-1&&r.bottom<=innerHeight+1
        })"""),(width,height)
    keys('x')
    expect(grid.locator('.cq-inbox')).to_be_visible()
    keys('b','select','b','b')
    expect(grid.locator('#sheet')).to_be_hidden()
    assert not errors, errors
    print('PASS',path.name,'Quick folder touch, trigger browsing, confirm, cancel, return and focus')
    page.close()


if __name__=='__main__':
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
        for i, path in enumerate(sys.argv[1:]):
            exercise(browser,Path(path),bool(i))
        browser.close()

