"""Boot draft preview never opens a file, launches a player or saves the draft."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os, sys

def exercise(browser, path, native):
    page=browser.new_page(offline=True,reduced_motion='reduce',
                          viewport=dict(width=424,height=360) if native else dict(width=920,height=1060))
    page.set_default_timeout(5000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    if native:
        page.clock.install()
        page.add_init_script("""window.calls=[];window.Thor={send(type,data){
          calls.push([type,JSON.parse(data)]);
        },buzz(){}}""")
    page.goto(Path(path).resolve().as_uri(),timeout=30000)
    grid=page.main_frame if native else page.frame(name='cartigan-preview')
    sheet=grid.locator('#sheet')
    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()
    def pad(*keys):
        grid.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)
    def send(key,value):
        grid.evaluate("([k,v])=>receive(k,JSON.stringify(v))",[key,value])
    def token():
        return grid.evaluate("calls.filter(([k])=>k==='launcherAudit').at(-1)[1].value")
    def reply(options,**automatic):
        send('launcherAudit',dict(token=token(),installed=options,automatic=automatic))
    def enter(name,system,installed):
        choose(name)
        if native:send('candidates',dict(system=system,packages=installed))
    eden='dev.eden.eden_emulator'
    retro='com.retroarch'
    send('profile',dict(boot='Off',music=False,tourDone=True,motion=False,
                         titlePlayers={'g1':dict(pkg='custom.player')}))
    send('roms',[])
    pad('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Boot emulator')
    enter('Switch','Switch',[eden])
    if native:grid.evaluate('calls.length=0')
    choose('Check choice')
    if native:
        old=token()
        pad('b')
        choose('Check choice')
        send('launcherAudit',dict(token=old,installed=[]))
        expect(sheet).to_contain_text('Checking')
        reply([eden],Switch=eden)
        expect(sheet).to_contain_text('Eden')
        expect(sheet).to_contain_text(eden)
        choose('Check again')
        reply([])
        expect(sheet).to_contain_text('No auto match')
    else:
        expect(sheet).to_contain_text('Preview only')
    pad('b')
    choose('Yuzu')
    choose('Check choice')
    if native:
        reply([eden],Switch=eden)
        expect(sheet).to_contain_text('App not detected')
    pad('b')
    expect(sheet.locator('button').filter(has_text='Apply')).to_contain_text('Yuzu')
    pad('b','b','b')
    games=[dict(id='g'+str(i),title='Game '+str(i),system='GB',uri='content://test/'+str(i)) for i in range(3)]
    send('roms',games)
    pad('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Boot emulator')
    enter('Game Boy · 3','GB',[retro])
    choose('RetroArch core')
    choose('sameboy')
    choose('Check choice')
    if native:reply([retro])
    expect(sheet).to_contain_text('sameboy')
    expect(sheet).to_contain_text('2 use this choice')
    expect(sheet).to_contain_text('1 override')
    if native:
        choose('Check again')
        missing=token()
        page.clock.fast_forward(5500)
        expect(sheet).to_contain_text('Detection unavailable')
        send('launcherAudit',dict(token=missing,installed=[retro]))
        expect(sheet).to_contain_text('Detection unavailable')
        assert not grid.evaluate("calls.some(([k])=>['save','launch','launchPeanut','roms','scan'].includes(k))")
    pad('b')
    expect(sheet.locator('button').filter(has_text='Apply')).to_contain_text('sameboy')
    if native:
        choose('Apply')
        saved=grid.evaluate("calls.filter(([k])=>k==='save').at(-1)[1]")
        assert saved['players']['GB']['core']=='sameboy'
        assert saved['titlePlayers']['g1']['pkg']=='custom.player'
    assert not errors, errors
    print('PASS boot draft check', 'Android bridge' if native else 'paired preview')
    page.close()

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    exercise(browser,sys.argv[1],True)
    exercise(browser,sys.argv[2],False)
    browser.close()
