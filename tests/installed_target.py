"""A launcher picked from the app list must still be installed at confirmation."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os
import sys


def app(pkg, title):
    return dict(id=pkg,uri=pkg,title=title,system='Android')


def check(browser, html):
    page=browser.new_page(offline=True,reduced_motion='no-preference',viewport=dict(width=480,height=340))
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

    def saved():
        return page.evaluate("calls.filter(([k])=>k==='save').at(-1)?.[1]")

    game=dict(id='switch1',uri='content://demo/1',title='Round trip',system='Switch')
    player=app('test.build1','Test player 1')
    retro=app('com.retroarch','Retro picker')
    def reset(motion=False):
        send('profile',dict(tourDone=True,boot='Off',music=False,motion=motion))
        send('roms',[game])
        send('apps',[player,retro])
        page.locator('.ld-folder[data-id="system:Switch"]').click()
        page.evaluate('calls.length=0')
        pad('y')

    def blocked():
        expect(page.locator('#toast')).to_contain_text('App list changed')
        assert not page.evaluate("calls.some(([k])=>k==='launch'||k==='save')")

    def set_core():
        choose('Other core')
        entry=sheet.locator('input')
        entry.fill('test_core')
        entry.press('Enter')

    reset()
    open_picker('Try another emulator')
    choose(player['title'])
    send('apps',[])
    choose('Launch once')
    blocked()
    # An intentional replacement remains usable.
    choose('Automatic selection')
    choose('Launch once')
    assert page.evaluate("calls.find(([k])=>k==='launch')[1].pkg")==''
    page.evaluate("receive('resume','')")

    reset()
    pad('b','start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Boot emulator')
    open_picker('Switch · 1')
    choose(player['title'])
    send('apps',[dict(player,title='Replaced')])
    choose('Apply')
    blocked()
    choose('Custom package or activity')
    entry=sheet.locator('input')
    entry.fill(player['id'])
    entry.press('Enter')
    choose('Apply')
    assert saved()['players']['Switch']['pkg']==player['id']
    assert 'pick' not in saved()['players']['Switch']

    reset()
    open_picker('Launch this game with')
    choose(retro['title'])
    send('apps',[])
    set_core()
    blocked()

    reset()
    open_picker('Try another emulator')
    choose(retro['title'])
    set_core()
    choose('RetroArch core')
    choose('Other core')
    pad('b')
    set_core()
    send('apps',[])
    choose('Launch once')
    blocked()

    # Capture a real Android-style chooser row. A delayed tap must do
    # nothing after leaving that editor, even within the same profile.
    def capture(label):
        sheet.locator('button').filter(has_text=label).first.evaluate('b=>{window.old=b}')
    def late_tap():
        page.evaluate('calls.length=0;old.click()')
        assert not page.evaluate("calls.some(([k])=>k==='save'||k==='launch')")

    reset()
    choose('Switch defaults')
    send('candidates',dict(system='Switch',packages=[player['id']]))
    capture(player['title'])
    pad('b')
    late_tap()
    expect(sheet.locator('h2')).to_have_text(game['title'])

    for boot in [False,True]:
        reset()
        if boot:
            pad('b','start')
            sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
            choose('Boot emulator')
            open_picker('Switch · 1')
            choose(player['title'])
            capture('Apply')
        else:
            choose('Switch defaults')
            send('candidates',dict(system='Switch',packages=[player['id']]))
            capture(player['title'])
        send('profile',dict(tourDone=True,boot='Off',music=False,motion=False,
                            players={'Switch':dict(pkg='different.profile',core='')}))
        send('roms',[game])
        late_tap()

    print('PASS detached app and Apply rows across Back and profile replacement')
    reset(True)
    send('dual',True)
    open_picker('Try another emulator')
    choose(player['title'])
    choose('Launch once')
    page.wait_for_function("calls.some(([k,v])=>k==='scene'&&v.insertion)")
    send('apps',[])
    page.evaluate("""const ticket=calls.find(([k,v])=>k==='scene'&&v.insertion)[1].insertion;
        receive('stageSeated',ticket);""")
    blocked()
    assert not errors,errors
    print('PASS app picker confirmation, renamed apps, custom package, core steps and insertion')
    page.close()


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    check(browser,sys.argv[1])
    browser.close()
