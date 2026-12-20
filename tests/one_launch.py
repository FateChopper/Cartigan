"""Run a title with a temporary choice and ensure the next launch uses the saved player."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os
import sys


def check(browser, html, native):
    page=browser.new_page(offline=True,reduced_motion='reduce',
        viewport=dict(width=480,height=340) if native else dict(width=920,height=1100))
    page.set_default_timeout(4800)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    if native:
        page.add_init_script("""window.calls=[];window.Thor={buzz(){},send(k,v){calls.push([k,JSON.parse(v)]);}}""")
    page.goto(Path(html).resolve().as_uri())
    grid=page.main_frame if native else page.frame(name='cartigan-preview')
    sheet=grid.locator('#sheet')

    def send(k,v):
        grid.evaluate("([k,v])=>receive(k,JSON.stringify(v))",[k,v])

    def pad(*keys):
        grid.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()

    def launches():
        return grid.evaluate("calls.filter(([k])=>k==='launch').map(([,v])=>v)")

    def trial(system='Switch'):
        pad('y')
        choose('Try another emulator')
        if native:
            send('candidates',dict(system=system,packages=[eden] if system=='Switch' else ['com.retroarch']))
        expect(sheet.locator('h2')).to_have_text('Try another emulator')

    def finish():
        grid.evaluate("""()=>{
          const token=calls.filter(([k])=>k==='launch').at(-1)[1].token;
          receive('departed',token);receive('resume','');
        }""")

    eden='dev.eden.eden_emulator'
    yuzu='org.yuzu.yuzu_emu'
    game=dict(title='First',id='g1',system='Switch',uri='content://game/1')
    profile=dict(tourDone=True,boot='Off',motion=False,music=False,dual={'g1':True},
                 players={'Switch':dict(pkg=eden,dual=False)},titlePlayers={'g1':dict(pkg=yuzu)})
    send('profile',profile)
    send('roms',[game])
    grid.locator('.ld-folder[data-id="system:Switch"]').click()
    trial()
    choose('Eden')
    expect(sheet.locator('button.current')).to_contain_text('Launch once')
    pad('b')
    expect(sheet.locator('button').filter(has_text='Launch this game with')).to_contain_text('Yuzu')
    pad('b')
    trial()
    choose('Use system default')
    expect(sheet.locator('button.current')).to_contain_text('Eden')
    if native:
        grid.evaluate('calls.length=0')
        pad('a')
        assert len(launches())==1
        payload=launches()[0]
        assert payload['pkg']==eden and payload['dual'] is True and payload['uri']==game['uri']
        assert not grid.evaluate("calls.some(([k])=>k==='save')")
        finish()
        pad('a')
        assert launches()[1]['pkg']==yuzu
        finish()
        trial()
        choose('Automatic selection')
        send('roms',[dict(game,uri='content://other/1')])
        pad('a')
        assert len(launches())==2
        expect(sheet).to_contain_text('Library changed')
        pad('b')
        send('profile',dict(tourDone=True,boot='Off',motion=False,music=False))
        send('roms',[dict(game,system='GB')])
        grid.locator('.ld-folder[data-id="system:GB"]').click()
        trial('GB')
        choose('RetroArch core')
        choose('sameboy')
        pad('a')
        assert launches()[-1]['core']=='sameboy' and launches()[-1]['pkg']=='com.retroarch'
    else:
        expect(sheet).to_contain_text('Preview only')
        choose('Launch once')
        expect(sheet).to_be_hidden()
        expect(grid.locator('#toast')).to_contain_text('Preview only')
    assert not errors, errors
    print('PASS trial player', 'mock Android' if native else 'paired preview')
    page.close()


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    check(browser,sys.argv[1],True)
    check(browser,sys.argv[2],False)
    browser.close()

