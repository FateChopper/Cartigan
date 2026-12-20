"""The Frontend folder picker must target only the current, attached profile."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

index = Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
stable = 'dev.nxnative.android.peanuts'
first, second = '040074A01BF12000', '050074A01BF12001'
existing = dict(name='Hand edited',pkg='dev.nxnative.android')
profile = dict(tourDone=True,boot='Off',music=False,motion=False,peanutLinks={first:existing})

with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=440,height=340))
    page.set_default_timeout(4000)
    errors = []
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script("""window.log=[];window.Thor={buzz(){},send(type,json){
      window.log.push([type,JSON.parse(json)]);
    }}""")
    page.goto(index.as_uri(),timeout=30000)
    sheet = page.locator('#sheet')

    def receive(event,data):
        page.evaluate("([k,d])=>receive(k,JSON.stringify(d))",[event,data])

    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()

    def start():
        choose('Import Frontend folder')
        return page.evaluate("log.filter(x=>x[0]==='peanutFolder').pop()[1].value")

    def result(token, entries, status='ok'):
        receive('peanutFolder',dict(token=token,status=status,entries=entries))

    receive('profile',profile)
    page.evaluate("receive('input','start')")
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Peanuts Native')
    token = start()
    receive('apps',[])
    new = dict(name='Winter Sun',pkg=stable)
    batch = [dict(id=first,**new),dict(id=second.lower(),**new),dict(id=second,name='Duplicate',pkg=stable),
             dict(id='bad',**new),dict(id='060074A01BF12000',name='Other',pkg='foreign.app')]
    result('wrong',batch)
    expect(sheet).to_contain_text('Reading Peanuts')
    result(token,batch)
    expect(sheet).to_contain_text('1 added · 2 already linked · 2 skipped')
    saved = page.evaluate("log.filter(x=>x[0]==='save').pop()[1]")
    assert saved['peanutLinks']=={first:existing,second:new}
    choose('View linked games')
    expect(sheet).to_contain_text('Hand edited')
    expect(sheet).to_contain_text('Winter Sun')
    page.evaluate("log.length=0")
    result(start(),batch)
    expect(sheet).to_contain_text('0 added')
    choose('Back')
    result(start(),[])
    expect(sheet).to_contain_text('Settings → Library → Add folder → Frontend')
    choose('Back')
    result(start(),[],'error')
    expect(sheet).to_contain_text('Could not read the folder')
    choose('Back')
    result(start(),[],'cancel')
    receive('peanutFolder',dict(token=start(),status='ok',entries=[],prepared=1,switchFiles=2))
    expect(sheet).to_contain_text('Scan 1 .nup file in Game library')
    expect(sheet).to_contain_text('Switch files found (2)')
    choose('Back')
    receive('peanutFolder',dict(token=start(),status='ok',entries=[batch[1]],nested=True,
        skipped=3,invalid=1,duplicates=1,unreadable=1))
    for text in ['Found a Frontend subfolder','Invalid shortcuts','Unreadable','Duplicate IDs']:
        expect(sheet).to_contain_text(text)
    choose('Back')
    choose('Check setup')
    expect(sheet).to_contain_text('0 compatible')
    choose('Refresh apps')
    assert page.evaluate("log.some(x=>x[0]==='apps')")
    def build(package):
        return dict(id=package,title='Peanuts',uri=package,system='Android',peanuts=True)
    receive('apps',[build(stable)])
    expect(sheet).to_contain_text('1 compatible')
    choose('Review missing builds')
    expect(sheet).to_contain_text('Hand edited')
    expect(sheet).not_to_contain_text('Winter Sun')
    receive('apps',[build(stable),build(existing['pkg'])])
    expect(sheet).to_contain_text('All links have a compatible build')
    choose('Back')
    expect(sheet).not_to_contain_text('Review missing builds')
    choose('Back')
    assert not page.evaluate("log.some(x=>['launchPeanut','launch','scan','roms','save'].includes(x[0]))")
    token=start()
    assert not page.evaluate("log.filter(x=>x[0]==='peanutFolder').pop()[1].includeFrontend")
    receive('peanutFolder',dict(token=token,status='ok',entries=[batch[1]],moreFrontend=True))
    page.evaluate("window.oldMore=[...document.querySelectorAll('#sheet button')].find(b=>b.textContent.includes('Include Frontend subfolder'))")
    choose('Include Frontend subfolder')
    attempts=page.evaluate("log.filter(x=>x[0]==='peanutFolder').length")
    page.evaluate("oldMore.click()")
    assert page.evaluate("log.filter(x=>x[0]==='peanutFolder').length")==attempts
    combined=page.evaluate("log.filter(x=>x[0]==='peanutFolder').pop()[1]")
    assert combined['includeFrontend'] is True and combined['value']!=token
    receive('peanutFolder',dict(token=token,status='ok',entries=[batch[1]],moreFrontend=True))
    expect(sheet).to_contain_text('Reading Peanuts')
    result(combined['value'],[],'cancel')
    prepared=dict(id='only',title='Quiet Trail',system='Peanuts Native',path='Prepared/Quiet.nup',uri='content://fixture/only')
    other=dict(id='other',title='Other',system='GBA',path='Other/Game.gba',uri='content://fixture/other')
    receive('roms',[prepared,other])
    choose('Check setup')
    choose('Prepared folders')
    expect(sheet.locator('output')).to_have_text('1')
    expect(sheet).not_to_contain_text('Other')
    choose('Prepared')
    expect(sheet).to_contain_text('Quiet Trail')
    page.evaluate("window.stalePeanut = [...document.querySelectorAll('#sheet button')].find(b=>b.textContent.includes('Quiet Trail'))")
    receive('roms',[other])
    expect(sheet).to_contain_text('No scanned games')
    page.evaluate('stalePeanut.click()')
    expect(sheet).to_be_visible()
    page.evaluate("receive('input','b')")
    expect(sheet).to_contain_text('Peanuts setup')
    expect(sheet).not_to_contain_text('Prepared folders')
    receive('roms',[prepared,other])
    choose('Prepared folders')
    page.evaluate("receive('input','x')")
    sheet.locator('input').fill('quiet')
    page.evaluate("receive('input','start')")
    choose('Quiet Trail')
    expect(sheet).to_be_hidden()
    expect(page.locator('.ld-slot.chosen').first).to_contain_text('Quiet Trail')
    assert not page.evaluate("log.some(x=>['launchPeanut','launch','scan','roms'].includes(x[0]))")
    page.evaluate("receive('input','start')")
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Peanuts Native')
    page.evaluate('log.length=0')
    stale = start()
    choose('Back')
    assert page.evaluate("log.some(x=>x[0]==='cancelPeanutFolder'&&x[1].value==="+repr(stale)+")")
    current = start()
    late = [dict(id='0F0074A01BF12000',**new)]
    result(stale,late)
    expect(sheet).to_contain_text('Reading Peanuts')
    assert not page.evaluate("log.some(x=>['roms','scan','save'].includes(x[0]))")
    receive('profile',{**profile,'peanutLinks':{}})
    page.evaluate('log.length=0')
    result(current,late)
    assert not page.evaluate("log.some(x=>x[0]==='save')")
    assert not errors, errors
    browser.close()
print('Frontend import passes · merge, mixed folders, setup, missing builds, repeat, empty, read error, cancel, detached and profile switch')
