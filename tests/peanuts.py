"""Exercise installed-app discovery, stale selections and shortcut handoff using a fake bridge."""
import os
from pathlib import Path
import sys
from playwright.sync_api import expect, sync_playwright


def check(browser, html, native):
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport={'width':480 if native else 920,'height':340 if native else 1100})
    page.set_default_timeout(3500)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',tourDone:true,music:false}))""")
    if native:
        page.add_init_script("""window.log=[];window.Thor={buzz(){},send(cmd,data){
            if(cmd==='launch') log.push(JSON.parse(data));
        }}""")
    page.goto(Path(html).resolve().as_uri())
    grid = page.main_frame if native else page.frame(name='cartigan-preview')
    sheet = grid.locator('#sheet')

    def send(name, value):
        grid.evaluate("([name,v])=>receive(name,JSON.stringify(v))",[name,value])

    def keys(*values):
        grid.evaluate("values=>values.forEach(k=>receive('input',k))",values)

    def choose(name):
        sheet.locator('button span').get_by_text(name, exact=True).first.click()

    system='Peanuts Native'
    package='dev.nxnative.android.peanuts'
    shortcut=dict(title='Demo',id='demo',system=system,uri='content://fixture/demo.nup')

    def app(pkg):
        return dict(title=system,id=pkg,uri=pkg,system='Android')

    send('profile',dict(tourDone=True,boot='Off',music=False,motion=False))
    send('roms',[shortcut])
    send('apps',[app('other.peanuts')])
    keys('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose(system)
    expect(sheet).to_contain_text('No supported app' if native else 'Preview only')
    expect(sheet).to_contain_text('.nutshell')
    expect(sheet).not_to_contain_text('Open Peanuts Native')
    if native:
        send('apps',[app(package),app('dev.nxnative.android')])
        expect(sheet).to_contain_text('Open test build')
        grid.evaluate("window.oldAction=document.querySelector('#sheet button')")
        send('apps',[])
        grid.evaluate('oldAction.click()')
        assert not grid.evaluate('log')
        send('apps',[app(package)])
        choose('Open Peanuts Native')
        grid.wait_for_function('log.length===1')
        launch=grid.evaluate('log[0]')
        assert launch['uri']==package and launch['system']=='Android' and launch['dual']
        grid.evaluate("receive('departed',log[0].token);receive('resume','')")
        keys('start')
        sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
        choose(system)
    choose('Boot emulator')
    if native:
        send('candidates',dict(system=system,packages=[package]))
    expect(sheet.locator('h2')).to_contain_text('Boot emulator · Peanuts Native')
    choose(system)
    choose('Apply')
    choose('Browse prepared games')
    keys('a')
    if native:
        grid.wait_for_function('log.length===2')
        launch=grid.evaluate('log[1]')
        assert launch['uri']==shortcut['uri'] and launch['pkg']==package
        assert launch['system']==system and launch['dual']
    assert not errors,errors
    print('PASS Peanuts Native', 'mock Android handoff' if native else 'paired preview')
    page.close()


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    check(browser,sys.argv[1],True)
    check(browser,sys.argv[2],False)
    browser.close()
