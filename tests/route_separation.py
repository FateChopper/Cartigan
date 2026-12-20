"""Reject stale Peanuts routes on ordinary Switch titles while retaining valid overrides."""
from pathlib import Path
import os
import sys

from playwright.sync_api import expect, sync_playwright


def check(browser, html):
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport={'width':480,'height':340})
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""window.launches=[];window.Thor={buzz(){},send(k,s){
        const data=JSON.parse(s);
        if(k==='save')window.saved=data;
        if(k==='launcherAudit')window.token=data.value;
        if(k==='launch')launches.push(data);
    }}""")
    page.goto(Path(html).resolve().as_uri(), timeout=30000)
    sheet = page.locator('#sheet')
    toast = page.locator('#toast')

    def send(k,v):
        page.evaluate("([k,v])=>receive(k,JSON.stringify(v))",[k,v])

    def pad(*keys):
        page.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()

    official = 'dev.nxnative.android.peanuts'
    test = 'dev.nxnative.android'
    eden = 'dev.eden.eden_emulator'
    send('profile',dict(tourDone=True,boot='Off',music=False,motion=False,
                        players={'Switch':{'pkg':official,'dual':True}},
                        titlePlayers={'g1':{'pkg':test+'/.Launch'},'g2':{'pkg':eden}}))
    send('roms',[dict(title='Game '+str(i),id='g'+str(i),system='Switch',
                      uri='content://demo/'+str(i)+'.xci') for i in range(3)])
    send('apps',[dict(title=pkg,id=pkg,uri=pkg,system='Android') for pkg in [official,test,'custom.player']])
    pad('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Emulator defaults')
    choose('Launcher check')
    send('launcherAudit',dict(token=page.evaluate('token'),installed=[official,test,eden],automatic={}))
    print(sheet.locator('p').inner_text(),flush=True)
    expect(sheet).to_contain_text('3 games · 2 to fix')
    choose('Switch · 3')
    send('launcherAudit',dict(token=page.evaluate('token'),installed=[official,test,eden],automatic={}))
    expect(sheet.locator('button').filter(has_text='Game 1')).to_contain_text('Incompatible launcher')
    pad('b')
    send('launcherAudit',dict(token=page.evaluate('token'),installed=[official,test,eden],automatic={}))
    pad('b','b')
    choose('Boot emulator')
    choose('Switch · 3')
    send('candidates',dict(system='Switch',packages=[eden]))
    choose('Apply')
    expect(toast).to_contain_text('.nutshell')
    choose('Other installed app')
    expect(sheet).not_to_contain_text(test)
    expect(sheet).to_contain_text('custom.player')
    pad('b')
    choose('Custom package or activity')
    entry = sheet.locator('input')
    entry.fill(test+'/.Launch')
    entry.press('Enter')
    expect(toast).to_contain_text('.nutshell')
    expect(entry).to_be_visible()
    entry.press('Escape')
    choose('Eden')
    choose('Apply')
    assert page.evaluate('saved.players.Switch.pkg') == eden
    assert page.evaluate('saved.players.Switch.dual')
    assert page.evaluate('saved.titlePlayers.g1.pkg') == test+'/.Launch'
    pad('b','b')
    page.locator('.ld-folder[data-id="system:Switch"]').click()
    pad('right','a')
    expect(toast).to_contain_text('.nutshell')
    assert not page.evaluate('launches')
    pad('right','a')
    page.wait_for_function('launches.length===1')
    assert page.evaluate('launches[0].pkg') == eden
    assert not errors,errors
    print('PASS incompatible launchers, imported defaults, explicit activities and retained overrides')


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    check(browser,sys.argv[1])
    browser.close()
