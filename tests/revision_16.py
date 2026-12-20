"""Music room offline playback, collection editing and paired-display checks."""
import os
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright

def run(browser, file, dual):
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport=dict(width=900,height=1060 if dual else 520))
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror',lambda e: errors.append(str(e)))
    page.goto(Path(file).resolve().as_uri())
    page.evaluate("""localStorage.setItem('thorbit-r3',JSON.stringify({
      boot:'Off',tourDone:true,musicVolume:45,music:false,track:'Auto',
      theme:'Sakura Local',musicShelf:'__proto__',musicQueue:['<img onerror=x>',null,0],
      musicStars:[{},'Petal Post','Petal Post','Auto','unknown']
    }))""")
    def enter():
        page.reload()
        room=page.frame(name='cartigan-preview') if dual else page
        room.locator('#home button').first.wait_for()
        room.evaluate("act('settings')")
        room.locator('#sheet').get_by_text('Music room',exact=True).click()
        room.locator('.mr-room').wait_for()
        return room
    g=enter()
    def click(action):
        g.locator('[data-mr="'+action+'"]').click()
    def pad(key):
        g.evaluate("key=>receive('input',key)",key)
    def saved():
        return g.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")
    def track():
        return g.locator('.mr-track').inner_text()
    assert track()=='Spring Ticket'
    names=g.evaluate("Sound.tracks.slice(1)")
    assert len(names)==len(set(names))==21 and names[-3:]==['Seafoam Steps','Firefly Hill','Windbell Bay']
    assert g.locator('.mr-line').count()==len(names)
    rows=g.locator('.mr-line [data-mr^="track"]').evaluate_all("items=>items.map(b=>b.dataset.mr.slice(5))")
    assert sorted(rows)==sorted(names),rows
    click('playlist')
    assert g.locator('.mr-empty').is_visible()
    click('browse')
    assert saved()['musicStars']==['Petal Post'] and saved()['musicQueue']==[]
    click('trackWindbell Bay')
    assert track()=='Windbell Bay' and saved()['music']
    if dual:
        stage=page.frame(name='cartigan-stage')
        stage.locator('#record-stage [data-ink="20"]').wait_for()
        assert stage.locator('#name').inner_text()=='Windbell Bay'
    click('trackLast Train')
    assert track()=='Last Train' and saved()['music'] and saved()['musicVolume']==45
    if dual:
        stage=page.frame(name='cartigan-stage')
        stage.locator('#record-stage .rec-frame').wait_for()
        assert stage.locator('#name').inner_text()=='Last Train'
        pad('b')
        stage.locator('#record-stage').wait_for(state='hidden')
        assert not errors,errors
        print('Music room companion matched track and returned to library.')
        page.close()
        return
    click('starLast Train')
    click('favorites')
    assert g.locator('.mr-line').count()==2
    click('addPetal Post')
    click('addLast Train')
    click('all')
    click('addTidepool')
    click('playlist')
    click('upTidepool')
    click('downPetal Post')
    assert saved()['musicQueue']==['Tidepool','Petal Post','Last Train']
    pad('r')
    assert track()=='Tidepool'
    pad('l')
    assert track()=='Last Train'
    click('shuffle')
    assert track() in ['Tidepool','Petal Post']
    click('addLast Train')
    click('power')
    assert not saved()['music']
    g=enter()
    assert g.locator('[data-mr=playlist]').get_attribute('aria-pressed')=='true'
    assert saved()['musicQueue']==['Tidepool','Petal Post']
    click('theme')
    assert track()=='Spring Ticket' and saved()['track']=='Auto'
    click('volume')
    g.locator('#sheet').get_by_text('55%',exact=True).click()
    assert saved()['musicVolume']==55
    for w,h in [(320,240),(424,274),(640,480),(390,844),(1920,1080)]:
        page.set_viewport_size(dict(width=w,height=h))
        assert g.evaluate("""() => [...document.querySelectorAll(
          '.mr-head button,.mr-player button,.mr-tabs button,.mr-line:first-child button'
        )].every(b=>{
          const r=b.getBoundingClientRect();
          return r.width>16 && r.height>16 && r.top>=0 && r.bottom<=innerHeight+1 &&
            r.left>=0 && r.right<=innerWidth+1 && b.contains(document.elementFromPoint(
              r.left+r.width/2,r.top+r.height/2));
        })"""),(w,h)
    pad('b')
    assert g.locator('#sheet h2').inner_text()=='Settings'
    g.locator('#sheet').get_by_text('Sound & haptics',exact=True).click()
    g.locator('#sheet').get_by_text('Music room',exact=True).click()
    page.keyboard.press('ArrowDown')
    assert g.locator('.mr-tabs .current').count()==1
    page.keyboard.press('Escape')
    assert g.locator('#sheet h2').inner_text()=='Sound & haptics'
    assert not errors,errors
    print('Music room passed theme, volume, favorites, reorder, removal, shuffle, navigation, reload, unsafe imports and five layouts.')
    page.close()

with sync_playwright() as api:
    browser=api.chromium.launch(executable_path=os.environ['CHROME'])
    for index,file in enumerate(sys.argv[1:3]):
        run(browser,file,bool(index))
    browser.close()
