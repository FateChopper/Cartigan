"""Boot emulator defaults, cancellation and actual handoff payloads on a stub bridge."""
import os
from pathlib import Path
import sys
from playwright.sync_api import expect, sync_playwright


def check(browser, html, native):
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport={'width': 480 if native else 920,'height': 340 if native else 1100})
    page.set_default_timeout(4000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',tourDone:true,music:false}))""")
    if native:
        page.add_init_script("""window.log=[];window.Thor={buzz(){},send(cmd,data){
            if (cmd==='save') window.saved=JSON.parse(data);
            if (cmd==='launch') log.push(JSON.parse(data));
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

    def installed():
        if native:
            send('candidates',dict(system='Switch',packages=['dev.eden.eden_emulator']))

    def saved():
        return grid.evaluate('window.saved' if native else "JSON.parse(localStorage.getItem('thorbit-r3'))")

    send('profile',dict(tourDone=True,boot='Off',music=False,motion=False,
                        players={'Switch':{'pkg':'org.yuzu.yuzu_emu','dual':True}},
                        titlePlayers={'g1':{'pkg':'test.other'}}))
    send('roms',[])
    keys('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Boot emulator')
    choose('Switch')
    installed()
    expect(sheet.locator('h2')).to_contain_text('Boot emulator · Switch')
    expect(sheet.locator('button').filter(has_text='Eden')).to_contain_text('Installed' if native else 'Preset')
    choose('Eden')
    keys('b')
    expect(sheet.locator('button.current')).to_contain_text('Yuzu')
    choose('Switch')
    installed()
    choose('Eden')
    keys('a')
    state=saved()
    assert state['players']['Switch']['pkg']=='dev.eden.eden_emulator'
    assert state['players']['Switch']['dual'] is True
    assert state['titlePlayers']['g1']['pkg']=='test.other'
    keys('b','b')
    games=[dict(title='Game '+str(i),id='g'+str(i),system='Switch',uri='content://demo/'+str(i)) for i in range(2)]
    send('roms',games)
    tile=grid.locator('.ld-folder[data-id="system:Switch"]')
    tile.wait_for()
    tile.click(button='right')
    choose('Boot emulator')
    installed()
    expect(sheet.locator('button.current')).to_contain_text('Eden')
    choose('Automatic selection')
    keys('a')
    assert saved()['players']['Switch']['pkg']==''
    expect(sheet.locator('button.current')).to_contain_text('Boot emulator')
    keys('a')
    installed()
    choose('Eden')
    choose('Apply')
    keys('b')
    if native:
        keys('a','a')
        grid.wait_for_function('log.length===1')
        assert grid.evaluate('log[0].pkg')=='dev.eden.eden_emulator'
        grid.evaluate("receive('departed',log[0].token);receive('resume','')")
        keys('right','a')
        grid.wait_for_function('log.length===2')
        assert grid.evaluate('log[1].pkg')=='test.other'
    assert not errors,errors
    print('PASS boot emulator', 'mock Android handoff' if native else 'paired preview')
    page.close()


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    check(browser,sys.argv[1],True)
    check(browser,sys.argv[2],False)
    browser.close()
