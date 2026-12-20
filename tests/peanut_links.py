"""Exercise profile-local Home links and the file-free handoff with an Android double."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

index = Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
system = 'Peanuts Native'
title = '040074A01BF12000'
stable = 'dev.nxnative.android.peanuts'
other = 'dev.nxnative.android.nightly'
profile = dict(tourDone=True, boot='Off', music=False, motion=False,
               players={system:dict(pkg=stable, dual=False)})


def app(pkg, valid=True):
    return dict(title=system, id=pkg, uri=pkg, system='Android', peanuts=valid, shortcutOnly=True)


with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=440,height=340))
    page.set_default_timeout(4000)
    errors = []
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script("""window.log=[];window.Thor={buzz(){},send(type,json){
      if(type==='save')window.saved=JSON.parse(json);
      if(type.startsWith('launch'))log.push([type,JSON.parse(json)]);
    }}""")
    page.goto(index.as_uri(),timeout=30000)
    sheet = page.locator('#sheet')
    toast = page.locator('#toast')

    def receive(event,data):
        page.evaluate("([k,d])=>receive(k,JSON.stringify(d))",[event,data])

    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()

    def settings():
        page.evaluate("receive('input','start')")
        choose(system)

    def submit(text):
        sheet.locator('input').fill(text)
        page.evaluate("receive('input','start')")

    receive('profile',{**profile,'peanutLinks':{'bad':{'name':'Injected'},title:None}})
    settings()
    expect(sheet).not_to_contain_text('Injected')
    choose('Link by title ID')
    for invalid in (title+'A',title[:-1],title[1:]+'G',''):
        submit(invalid)
        expect(toast).to_contain_text('16 characters')
    submit(title.lower())
    submit('  ')
    expect(toast).to_contain_text('game name')
    submit('Winter Sun')
    saved = page.evaluate('saved')
    assert saved['peanutLinks']=={title:dict(name='Winter Sun',pkg='')}
    choose('Link by title ID')
    submit(title)
    expect(toast).to_contain_text('Already linked')
    choose('Winter Sun')
    expect(sheet).to_contain_text('No compatible build')
    builds = [app(other), app(stable), app('dev.nxnative.android',False), app('other.peanuts')]
    receive('apps',builds)
    choose('Winter Sun')
    expect(sheet).not_to_contain_text('test build')
    expect(sheet).not_to_contain_text('other.peanuts')
    expect(sheet.locator('button.current')).to_contain_text('Play with Peanuts Native')
    page.evaluate("window.stale=document.querySelector('#sheet button.current')")
    receive('apps',[])
    page.evaluate("stale.click()")
    assert not page.evaluate("log")
    receive('apps',builds)
    choose('Winter Sun')
    choose('Play with nightly')
    command,data = page.evaluate('log[0]')
    assert command=='launchPeanut'
    assert data==dict(titleId=title,pkg=other,dual=False,token=data['token'])
    receive('launchFailed',[data['token'],'Build unavailable'])
    expect(toast).to_contain_text('Build unavailable')
    updated = page.evaluate('saved')
    assert updated['peanutLinks'][title]['pkg']==other
    assert updated['players']==saved['players'] and not updated['recent']
    receive('profile',profile)
    settings()
    expect(sheet).not_to_contain_text('Winter Sun')
    receive('profile',updated)
    settings()
    choose('Winter Sun')
    expect(sheet.locator('button.current')).to_contain_text('Play with nightly')
    choose('Play with nightly')
    page.evaluate("receive('departed',log[1][1].token);receive('resume','')")
    settings()
    choose('Winter Sun')
    choose('Remove link')
    choose('Keep link')
    choose('Winter Sun')
    choose('Remove link')
    choose('Remove from profile')
    expect(sheet).not_to_contain_text('Winter Sun')
    assert not page.evaluate('Object.keys(saved.peanutLinks).length||saved.recent.length')
    assert not errors,errors
    browser.close()
print('PASS Peanuts Home link validation, profile isolation, preferred build, removal and explicit handoff')
