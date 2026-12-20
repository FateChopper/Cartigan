"""Offline Game finder controls and library selection. Supply single and optionally dual HTML."""
import json, os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright

profile = dict(boot='Off',tourDone=True,music=False,sfx=False,theme='Mint Waves',
               favorites=['demo2','demo7'],plays={'demo2':3},recent=['demo2'],playtime={'demo2':655})
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ['CHROME'])
    for n,document in enumerate(sys.argv[1:3]):
        page=browser.new_page(viewport={'width':864,'height':1080} if n else {'width':960,'height':540},
                              offline=True,reduced_motion='reduce')
        errors=[]
        page.on('pageerror',lambda error:errors.append(str(error)))
        page.on('request',lambda request:errors.append(request.url) if request.url.startswith(('http:','https:')) else None)
        page.set_default_timeout(12000)
        page.add_init_script("localStorage.setItem('thorbit-r3', JSON.stringify("+json.dumps(profile)+"))")
        page.goto(Path(document).resolve().as_uri())
        grid=page.frame(name='cartigan-preview') if n else page
        grid.locator('#home button').first.wait_for()
        def press(key):grid.evaluate("key=>receive('input',key)",key)
        def pick(label):grid.locator('#sheet button').filter(has=grid.get_by_text(label,exact=True)).first.click()
        def find():
            grid.evaluate("act('settings')")
            pick('Game finder')
        def names():return grid.locator('.gf-game span').all_text_contents()
        def select():return grid.locator('#home [aria-pressed=true]').first.get_attribute('data-id')
        find()
        assert names()[0]=='Alpine Rush' and len(names())==6
        assert grid.locator('.gf-image').count()==6
        for width,height in ([] if n else [(320,240),(480,360),(390,740),(690,350),(1920,1080),(960,540)]):
            page.set_viewport_size({'width':width,'height':height})
            page.wait_for_timeout(60)
            assert grid.locator('.gf-sheet').evaluate("""s=>s.scrollWidth<=s.clientWidth+1&&
                s.scrollHeight<=s.clientHeight+1&&[...s.querySelectorAll('button')].every(b=>{
                 const r=b.getBoundingClientRect();return b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
                })"""),(width,height)
        press('right');assert grid.locator('.gf-game.current').count()==1
        press('r');assert names()[0]=='Desert Echo'
        press('l');assert names()[0]=='Alpine Rush'
        press('y');assert names()[0]=='Tropic Rally'
        pick('Reset')
        pick('Favorites');assert names()==['Cloudbound','Orbital Drift']
        pick('Play state');assert names()==['Orbital Drift']
        pick('System');pick('Dreamcast');assert names()==['Orbital Drift']
        pick('Artwork');assert names()==['Orbital Drift']
        pick('Artwork');assert not names() and grid.locator('.gf-empty').is_visible()
        pick('Reset')
        press('x')
        grid.locator('#sheet input').fill('Dríft')
        press('start');assert names()==['Orbital Drift']
        grid.locator('.gf-game').first.click();press('b')
        assert grid.locator('.gf-game.current span').inner_text()=='Orbital Drift'
        press('a');pick('Jump to game')
        assert select()=='demo2'
        press('select')
        assert grid.locator('#sheet input').get_attribute('aria-label')=='Search titles and systems'
        press('b')
        assert select()=='demo2'
        if not n:
            find();pick('Favorites');pick('Cloudbound');pick('Play now')
            for _ in range(40):
                if grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).recent[0]==='demo7'"):break
                page.wait_for_timeout(50)
            else:raise AssertionError("Play now did not record Cloudbound")
            assert select()=='demo7'
            grid.evaluate("""()=>receive('roms',JSON.stringify(Array.from({length:12007},(_,i)=>({
              title:'Game '+i,system:'GBA',id:'rom-'+i,uri:'content://sample/'+i}))))""")
            find()
            assert grid.locator('.gf-count').text_content()=='12007 matches'
            assert names()==['Game '+str(i) for i in range(6)]
            grid.locator('.gf-foot button').nth(1).click()
            grid.locator('#sheet input').fill('2002');press('start')
            assert names()==['Game 12006']
            press('a');press('a');assert select()=='rom-12006'
            find();grid.locator('.gf-game').first.click()
            grid.evaluate("""()=>receive('roms',JSON.stringify([{title:'<unsafe & new>',id:'changed',
                uri:'content://sample/changed',system:'GB',art:'data:text/plain,blocked'}]))""")
            pick('Play now')
            assert names()==['<unsafe & new>'] and not grid.locator('.gf-game img').count()
            press('b')
        assert not errors,errors
        print('Game finder passed', 'dual navigation and jump' if n else 'six sizes, filters, play, 12,007 entries, stale results and Select search')
        page.close()
    browser.close()
