"""Reassign missing builds with and without exports. No live launches or storage."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

entry = Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
system = 'Peanuts Native'
old = 'dev.nxnative.android'
nightly = old+'.nightly'
stable = old+'.peanuts'
play = old+'.play'
ids = [f'040074A01BF12{i:03d}' for i in range(8)]
packages = [old,old,old,old,stable,'',nightly,nightly]
links = {key:dict(name=f'Saved {i}',pkg=packages[i]) for i,key in enumerate(ids)}
prefs = dict(tourDone=True, boot='Off', music=False, motion=False, peanutLinks=links,
             players={system:dict(pkg=play,dual=False)}, titlePlayers={'other':dict(pkg='custom.player')})

def build(pkg, supported=True):
    return dict(id=pkg, uri=pkg, title=system, system='Android', peanuts=supported, shortcutOnly=True)

with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=424,height=369))
    page.set_default_timeout(3200)
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.log=[];window.Thor={buzz(){},send(k,d){
      if(['save','launch','launchPeanut','peanutFolder','scan'].includes(k))log.push([k,JSON.parse(d)]);
    }};window.saves=()=>log.filter(([k])=>k==='save').map(([,p])=>p)""")
    page.goto(entry.as_uri())
    sheet = page.locator('#sheet')

    def event(kind,data):
        page.evaluate('([k,d])=>receive(k,JSON.stringify(d))',[kind,data])

    def choose(text):
        sheet.locator('button span').get_by_text(text,exact=True).first.click()

    def pad(*keys):
        page.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def open_setup():
        pad('start')
        sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
        choose(system)
        choose('Check setup')

    def capture():
        page.evaluate("""window.oldConfirm=[...document.querySelectorAll('#sheet button')].find(
            b=>b.querySelector('span').textContent==='Change build')""")

    event('profile',prefs)
    event('apps',[build(old,False),build('other.peanuts')])
    open_setup()
    expect(sheet).not_to_contain_text('Repair missing links')
    available = [build(stable),build(play),build(old,False),build('other.peanuts')]
    event('apps',available)
    expect(sheet).to_contain_text('6 links')
    pad('b')
    choose('Import Frontend folder')
    token = page.evaluate("log.at(-1)[1].value")
    exports = [dict(id=ids[i],name='Export name',pkg=pkg) for i,pkg in [
        (0,stable),(1,stable),(2,play),(4,play),(5,stable),(6,old),(7,stable),(7,play)]]
    exports.append(dict(id=ids[3],name='Collision',pkg=play,buildConflict=True))
    # A native cutoff or a conflict beyond the bridge cap must never
    # recommend changing an existing link, even after app discovery refresh.
    for batch in [dict(entries=exports[:2],limited=True),
                  dict(entries=[exports[0]]*512+[dict(exports[0],pkg=play)])]:
        event('peanutFolder',dict(token=token,status='ok',**batch))
        expect(sheet).to_contain_text('Import limit reached')
        expect(sheet).not_to_contain_text('Repair imported links')
        event('apps',available)
        expect(sheet).not_to_contain_text('Repair imported links')
        choose('Check setup')
        expect(sheet).to_contain_text('Repair missing links')
        assert page.evaluate('saves().length') == 0
        pad('b')
        choose('Import Frontend folder')
        token = page.evaluate("log.at(-1)[1].value")
    event('peanutFolder',dict(token=token,status='ok',entries=exports))
    expect(sheet).to_contain_text('Conflicting build exports skipped')
    expect(sheet).to_contain_text('3 links')
    choose('Repair imported links')
    choose('test build → Peanuts Native')
    expect(sheet).to_contain_text('Saved 0 · Saved 1')
    expect(sheet).not_to_contain_text('Saved 2')
    expect(sheet.locator('button.current')).to_contain_text('Keep current links')
    pad('a','a')
    capture()
    event('apps',[build(play),build(old)])
    page.evaluate('oldConfirm.click()')
    assert page.evaluate('saves().length') == 0
    event('apps',available)
    choose('Repair imported links')
    choose('test build → Peanuts Native')
    capture()
    pad('down','a')
    page.evaluate('oldConfirm.click()')
    first, = page.evaluate('saves()')
    expected = {**links,**{i:dict(links[i],pkg=stable) for i in ids[:2]}}
    assert first['peanutLinks'] == expected
    expect(sheet).to_contain_text('1 link')
    choose('Check setup')
    choose('Repair missing links')
    choose('test build')
    expect(sheet).not_to_contain_text('other.peanuts')
    choose('Play build')
    expect(sheet).to_contain_text('Saved 2 · Saved 3')
    choose('Change build')
    _, second = page.evaluate('saves()')
    expected.update({i:dict(links[i],pkg=play) for i in ids[2:4]})
    assert second['peanutLinks'] == expected
    assert second['players'] == prefs['players'] and second['titlePlayers'] == prefs['titlePlayers']
    choose('Repair missing links')
    choose('nightly')
    choose('Peanuts Native')
    capture()
    event('profile',dict(prefs,peanutLinks={}))
    page.evaluate('oldConfirm.click()')
    assert page.evaluate('saves().length') == 2
    assert not page.evaluate("log.some(([k])=>['launch','launchPeanut','scan'].includes(k))")
    assert not errors, errors
    browser.close()
print('PASS Peanuts partial export guard, scoped import, explicit repair, stale confirms, profile isolation and no auto-launch')
