"""Run against a single-screen bundle. No native services or real profiles needed."""
import os, sys, json
from pathlib import Path
from playwright.sync_api import sync_playwright
doc = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
profile=dict(tourDone=True,boot='Off',music=False,sfx=False,avatar=dict(name='Mika',style=[1,2,3,4,2,2]),
             favorites=['demo2','demo4'],friends=['TB1-000000-Kai'],plays={'demo2':7,'gone':1},
             playtime={'demo2':3661,'gone':2},recent=['demo2'],players={'GBA':{'pkg':'test.player'}})
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on('request',lambda req:errors.append(req.url) if req.url.startswith(('http:','https:')) else None)
    page.add_init_script("localStorage.setItem('thorbit-r3',JSON.stringify("+json.dumps(profile)+"))")
    page.goto(doc.as_uri())
    page.wait_for_function("typeof window.act==='function'")
    page.wait_for_timeout(450)
    key=lambda k:page.evaluate("k=>receive('input',k)",k)
    pick=lambda label:page.locator('#sheet button').filter(has=page.get_by_text(label,exact=True)).first.click(timeout=5000)
    current=lambda:page.locator('#sheet .current span').inner_text(timeout=3000)
    saved=lambda:page.evaluate('JSON.parse(localStorage.getItem("thorbit-r3"))')
    page.evaluate("act('settings')")
    pick('Player lounge')
    page.wait_for_timeout(280)
    for w,h in [(960,540),(670,500),(540,320),(320,240),(390,690)]:
        page.set_viewport_size(dict(width=w,height=h))
        page.wait_for_timeout(75)
        dims=page.locator('.player-sheet').evaluate("""s=>[s.scrollWidth-s.clientWidth,s.scrollHeight-s.clientHeight,
            ...Array.from(s.querySelectorAll('button'),b=>b.scrollWidth-b.clientWidth)]""")
        print(w,h,dims,flush=True)
        assert max(dims)<=2
        if os.getenv('PLAYER_SHOTS'):
            page.screenshot(path=os.path.join(os.environ['PLAYER_SHOTS'],f'player-{w}.png'))
    page.set_viewport_size(dict(width=670,height=500))
    assert current()=='Favorites'
    key('right');assert current()=='Play history'
    key('a');assert current()=='Orbital Drift'
    key('a');assert '7 launches' in page.locator('#sheet p').inner_text()
    assert current()=='Play'
    key('b');key('b');key('left');key('a')
    assert current()=='Orbital Drift'
    key('b');key('down');key('a')
    assert current()=='Nickname'
    key('down');key('left');assert saved()['avatar']['style'][0]==0
    key('right');assert saved()['avatar']==profile['avatar']
    pick('Surprise me');pick('Restore original');assert saved()['avatar']==profile['avatar']
    key('b');pick('Friends');pick('Kai');pick('Remove card');assert current()=='Back'
    key('b');key('b');key('b');pick('Share my card')
    assert page.locator('#sheet code').text_content()=='TB1-123422-Mika'
    assert all(saved()[k]==v for k,v in profile.items())
    assert not errors,errors
    print('Player passport layout, directional focus, local history, avatar restore, friend removal cancellation and card privacy passed')
    browser.close()
