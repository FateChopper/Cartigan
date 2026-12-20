"""A player lookup belongs to exactly one live emulator editor."""
from pathlib import Path
import os
import sys

from playwright.sync_api import expect, sync_playwright


def check(browser):
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport={'width':480,'height':350})
    page.set_default_timeout(5000)
    page.clock.install()
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.calls=[];window.Thor={buzz(){},send(k,s){
        calls.push([k,JSON.parse(s)]);
        if(window.broken&&k==='candidates')throw Error('bridge unavailable');
    }}""")
    page.goto(Path(sys.argv[1]).resolve().as_uri(), timeout=30000)
    sheet = page.locator('#sheet')
    def send(k,v):
        page.evaluate("([k,v])=>receive(k,JSON.stringify(v))",[k,v])
    def press(k):
        page.evaluate("k=>receive('input',k)",k)
    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()
    def token():
        return page.evaluate("calls.filter(([k])=>k==='candidates').at(-1)[1].value")
    def reply(ticket,system='Switch',**data):
        send('candidates',dict(token=ticket,system=system,**data))

    send('profile',dict(tourDone=True,boot='Off',music=False,motion=False))
    send('roms',[])
    press('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Boot emulator')
    choose('Switch')
    first = token()
    press('b')
    choose('Switch')
    second = token()
    assert first and second and first!=second
    reply(first,packages=['old.player'])
    reply(second,'PS3',packages=['wrong.player'])
    expect(sheet).to_contain_text('Looking for installed emulators')
    reply(second,packages=['new.player'])
    expect(sheet).to_contain_text('new.player')
    expect(sheet).not_to_contain_text('old.player')
    press('b')
    choose('Switch')
    timed_out = token()
    page.clock.fast_forward(5200)
    expect(sheet).to_contain_text('Choose manually')
    choose('Check again')
    reply(timed_out,packages=['old.player'])
    expect(sheet).to_contain_text('Looking for installed emulators')
    reply(token())
    choose('Choose manually')
    expect(sheet).to_contain_text('Custom package or activity')
    press('b')
    page.evaluate('window.broken=true')
    choose('Switch')
    expect(sheet).to_contain_text('Check again')
    page.evaluate('window.broken=false')
    choose('Check again')
    send('candidates',['legacy.player'])
    expect(sheet).to_contain_text('legacy.player')
    page.clock.fast_forward(5100)
    expect(sheet).to_contain_text('legacy.player')
    assert not page.evaluate("calls.some(([k])=>['save','launch','launchPeanut'].includes(k))")
    assert not errors,errors
    print('PASS player lookup, same-system back/reopen, wrong system, timeout, retry and manual fallback')


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    check(browser)
    browser.close()
