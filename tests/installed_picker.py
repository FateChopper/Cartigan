"""Exercise fork discovery on the Android bridge, including a stale app and a moved game."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os
import sys


def app(pkg, title):
    return dict(id=pkg,uri=pkg,title=title,system='Android')


def check(browser, html):
    page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=480,height=340))
    page.set_default_timeout(5000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.calls=[];window.Thor={buzz(){},send(k,v){calls.push([k,JSON.parse(v)]);}}""")
    page.goto(Path(html).resolve().as_uri())
    sheet=page.locator('#sheet')

    def send(k,v):
        page.evaluate("([k,v])=>receive(k,JSON.stringify(v))",[k,v])

    def pad(*keys):
        page.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()

    def open_picker(editor):
        choose(editor)
        send('candidates',dict(system='Switch',packages=[]))
        choose('Other installed app')

    def search(text):
        choose('Search installed apps')
        entry=sheet.locator('input')
        entry.fill(text)
        entry.press('Enter')

    def saved():
        return page.evaluate("calls.filter(([k])=>k==='save').at(-1)?.[1]")

    extra=[app('test.build'+str(i),'Test player '+str(i)) for i in range(18)]
    alt=app('local.build.nightly','Éden fork')
    blocked=[app('dev.nxnative.android','Wrong file type'),app('dev.thor.cartigantest','Cartigan')]
    send('profile',dict(tourDone=True,boot='Off',music=False,motion=False))
    send('roms',[dict(id='switch1',uri='content://demo/1',title='Round trip',system='Switch')])
    send('apps',blocked+extra+[alt])
    page.locator('.ld-folder[data-id="system:Switch"]').click()
    page.evaluate('calls.length=0')
    pad('y')
    open_picker('Launch this game with')
    expect(sheet).to_contain_text('1–12 of 19')
    expect(sheet).not_to_contain_text('Wrong file type')
    choose('More apps')
    expect(sheet).to_contain_text('13–19 of 19')
    search('unavailable')
    expect(sheet).to_contain_text('No matches')
    choose('Clear search')
    search('nightly eden')
    expect(sheet).to_contain_text('1–1 of 1')
    expect(sheet).to_contain_text(alt['id'])
    send('apps',extra)
    choose(alt['title'])
    expect(sheet).to_contain_text('App list changed')
    assert saved() is None
    send('apps',extra+[alt])
    choose('Refresh apps')
    choose(alt['title'])
    assert saved()['titlePlayers']['switch1']['pkg']==alt['id']
    assert not saved()['players'].get('Switch')
    pad('b')
    open_picker('Switch defaults')
    search('build12')
    choose('Test player 12')
    assert saved()['players']['Switch']['pkg']=='test.build12'
    assert saved()['titlePlayers']['switch1']['pkg']==alt['id']
    pad('b')
    open_picker('Launch this game with')
    send('roms',[dict(id='switch1',uri='content://replacement',title='Other file',system='Switch')])
    choose('Test player 1')
    expect(page.locator('#toast')).to_contain_text('Library changed')
    assert saved()['titlePlayers']['switch1']['pkg']==alt['id']
    assert not page.evaluate("calls.some(([k])=>k==='launch')")
    assert not errors,errors
    print('PASS installed app picker, mixed terms, paging, app removal, title and console scopes')
    page.close()


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    check(browser,sys.argv[1])
    browser.close()

