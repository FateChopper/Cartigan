"""Check tactile audition and persistence through real menus and a simulated Android bridge."""
from pathlib import Path
import os
from playwright.sync_api import expect,sync_playwright

index=(Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri()
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,viewport=dict(width=424,height=369),has_touch=True,reduced_motion='reduce')
    page.set_default_timeout(4000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.pulses=[];
        window.saved={tourDone:true,boot:'Off',vibration:60,haptics:true,sfx:false,music:false,
          track:'Tidepool',cueStyles:{launch:'Silent'}};
        window.Thor={buzz:n=>pulses.push(n),send(method,json){if(method==='save')window.saved=JSON.parse(json);}};""")
    page.goto(index)
    page.evaluate("receive('profile',JSON.stringify(saved))")
    def choose(name):
        page.locator('#sheet button span').get_by_text(name,exact=True).first.tap()
    def key(action):
        page.evaluate("v=>receive('input',v)",action)
    def open_menu():
        page.evaluate("act('settings')")
        page.locator('.settings-header nav').get_by_text('Device', exact=True).tap()
        choose('Sound & haptics')
        choose('Vibration by action')
    def buzzes():
        return page.evaluate('pulses.splice(0)')
    open_menu()
    choose('Game launches')
    buzzes()
    choose('Short')
    assert buzzes()==[9]
    choose('Off')
    assert buzzes()==[]
    key('b')
    assert not page.evaluate('saved.pulseLevels')
    key('a')
    choose('Medium')
    choose('Apply vibration')
    assert page.evaluate('saved.pulseLevels')=={'launch':'Medium'}
    choose('Navigation')
    choose('Off')
    choose('Apply vibration')
    buzzes()
    key('down')
    assert buzzes()==[]
    state=page.evaluate('saved')
    assert state['pulseLevels']=={'navigation':'Off','launch':'Medium'}
    assert state['cueStyles']=={'launch':'Silent'} and state['vibration']==60 and state['track']=='Tidepool'
    page.reload()
    page.evaluate("p=>receive('profile',JSON.stringify(p))",state)
    open_menu()
    expect(page.locator('#sheet button.current')).to_contain_text('Off')
    choose('Game launches')
    expect(page.locator('#sheet button.current')).to_contain_text('Medium')
    key('b')
    choose('Restore pulse lengths')
    assert page.evaluate("saved.pulseLevels")=={}
    assert page.evaluate("saved.cueStyles")=={'launch':'Silent'}
    key('b')
    choose('Haptics')
    choose('Vibration by action')
    choose('Alerts and startup')
    buzzes()
    choose('Original')
    assert buzzes()==[]
    assert not errors,errors
    browser.close()
    print('PASS vibration audition, apply, cancel, muted navigation, reload, global mute and sound isolation')

