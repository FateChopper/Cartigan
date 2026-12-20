"""Minimal Home settings, pairing and restore."""
import sys,os
from pathlib import Path
from playwright.sync_api import sync_playwright,expect
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ['CHROME'])
    for dual,path in enumerate(sys.argv[1:3]):
        page=browser.new_page(offline=True,viewport={'width':930,'height':1050} if dual else {'width':320,'height':240},reduced_motion='reduce')
        page.set_default_timeout(9000)
        errors=[]
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.add_init_script("if(top===window&&!localStorage.getItem('thorbit-r3'))localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off',sfx:false,music:false}))")
        url='https://cartigan.test/'+Path(path).name
        page.route(url,lambda route:route.fulfill(body=Path(path).read_bytes(),content_type='text/html'))
        page.goto(url)
        def grid():return page.frame(name='cartigan-preview') if dual else page.main_frame
        def key(k):grid().evaluate("k=>receive('input',k)",k)
        def pick(name):grid().locator('#sheet button').get_by_text(name,exact=True).first.click()
        def check(a,b):
            expect(grid().locator('html')).to_have_attribute('data-'+a,b)
            if dual and a in ('clean','shapes'):
                expect(page.frame(name='cartigan-stage').locator('html')).to_have_attribute('data-'+a,b)
        check('clean','yes')
        check('shapes','Soft')
        expect(grid().locator('button.ld-tool kbd').first).to_be_hidden()
        key('start')
        pick('Home style')
        pick('Classic')
        check('clean','no')
        check('shapes','Full')
        pick('Minimal')
        pick('Button hints')
        pick('Floating shapes')
        pick('Floating shapes')
        key('down');key('a')
        check('counts','no')
        check('shapes','Off')
        key('b')
        key('b')
        page.wait_for_timeout(350)
        page.reload()
        check('counts','no')
        check('shapes','Off')
        check('hints','yes')
        expect(grid().locator('button.ld-tool kbd').first).to_be_visible()
        expect(grid().locator('.ld-pocket b').first).to_be_hidden()
        key('a')
        expect(grid().locator('.ld-slot').first).to_be_visible()
        assert not errors,errors
        print('PASS','dual' if dual else 'single','Minimal, Classic, hints, counts, Mint Waves and reload')
        page.close()
    browser.close()
