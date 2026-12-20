"""Exercise shortcut-only and visible package choices on the Android bridge double."""
from pathlib import Path
from playwright.sync_api import expect, sync_playwright
import os

index=Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
with sync_playwright() as api:
    browser=api.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=440,height=340))
    page.set_default_timeout(6000)
    page.add_init_script("""window.launches=[];window.Thor={buzz(){},send(type,json){
      if(type==='save')window.saved=JSON.parse(json);
      if(type==='launch')launches.push(JSON.parse(json));
    }}""")
    page.goto(index.as_uri(),timeout=30000)

    def send(key,data):
        page.evaluate("([k,d])=>receive(k,JSON.stringify(d))",[key,data])

    def item(package,**options):
        return dict(title='Peanuts Native',id=package,uri=package,system='Android',**options)

    def choose(label):
        page.locator('#sheet button span').get_by_text(label,exact=True).first.click()

    sheet=page.locator('#sheet')
    system='Peanuts Native'
    play='dev.nxnative.android.play'
    release='dev.nxnative.android.peanuts'
    send('profile',dict(tourDone=True,boot='Off',music=False,motion=False,
         players={system:dict(dual=False)},titlePlayers={'id':dict(pkg='custom.player')}))
    fake=[item('unrelated.peanuts',peanuts=True),item('dev.nxnative.android.fork',peanuts=False)]
    send('apps',fake)
    page.evaluate("receive('input','start')")
    choose(system)
    expect(sheet).to_contain_text('No supported app')
    send('apps',[item(play,peanuts=True,shortcutOnly=True),*fake])
    expect(sheet).not_to_contain_text('Open Play build')
    choose('Choose installed build')
    expect(sheet).not_to_contain_text('unrelated')
    expect(sheet).not_to_contain_text('fork')
    page.evaluate("window.old=document.querySelector('#sheet button')")
    send('apps',[])
    page.evaluate('old.click()')
    assert not page.evaluate('window.saved')
    send('apps',[item(play,peanuts=True,shortcutOnly=True),item(release,peanuts=True)])
    choose('Choose installed build')
    choose('Play build')
    result=page.evaluate('saved')
    assert result['players'][system]['pkg']==play and result['players'][system]['dual'] is False
    assert result['titlePlayers']['id']['pkg']=='custom.player'
    assert not page.evaluate('launches')
    expect(sheet).to_contain_text('Open Peanuts Native')
    send('apps',[item(release,peanuts=False)])
    expect(sheet).not_to_contain_text('Choose installed build')
    expect(sheet).to_contain_text('Update Peanuts Native')
    browser.close()
print('PASS Verified installed choices, shortcut-only, stale removal and preserving game and screen overrides')
