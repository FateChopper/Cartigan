"""Offline controller, touch, display and persistence tests for Game desk."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    errors = []
    for i, arg in enumerate(sys.argv[1:3]):
        page = browser.new_page(viewport=dict(width=864, height=1080 if i else 486), offline=True, reduced_motion='reduce')
        page.set_default_timeout(4500)
        page.on('pageerror', lambda err: errors.append(str(err)))
        page.add_init_script("""localStorage.setItem('thorbit-r3',JSON.stringify({
          boot:'Off',tourDone:true,eco:true,theme:'Cosmos',plays:{demo1:4},playtime:{demo1:121},
          titlePlayers:{demo1:{pkg:'org.example.player'}}
        }))""")
        page.goto(Path(arg).resolve().as_uri())
        g = page.frame(name='cartigan-preview') if i else page
        key = lambda k: g.evaluate("k=>receive('input',k)",k)
        title = lambda: g.locator('.gd14-title').inner_text()
        key('start')
        g.locator('#sheet button').filter(has_text='Game desk').first.click()
        assert title()=='Alpine Rush'
        if not i:
            for w,h in [(320,240),(390,800),(460,400),(1280,720),(864,486)]:
                page.set_viewport_size(dict(width=w,height=h))
                assert g.evaluate("""() => [...document.querySelectorAll('.gd14 button')].every(b=>{
                  const r=b.getBoundingClientRect();
                  return r.x>=0 && r.y>=0 && r.right<=innerWidth+1 && r.bottom<=innerHeight+1 &&
                    b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))
                })"""), (w,h)
        key('l')
        assert title()=='Desert Echo'
        key('r')
        deck=g.locator('.gd14-covers').bounding_box()
        x,y = deck['x']+deck['width']*.63, deck['y']+deck['height']*.5
        page.mouse.move(x,y)
        page.mouse.down()
        page.mouse.move(x-55,y)
        page.mouse.up()
        assert title()=='Ember Vale'
        assert 'org.example.player' in g.locator('.gd14-route').inner_text()
        assert '2m 1s' in g.locator('.gd14-stats').inner_text()
        key('x')
        g.locator('.gd14-tools button').nth(1).click()
        assert g.evaluate("""()=>{const p=JSON.parse(localStorage.getItem('thorbit-r3'));return p.favorites.includes('demo1') && p.pins.includes('demo1')}""")
        key('y')
        assert g.locator('#sheet h2').inner_text()=='Ember Vale'
        g.locator('#sheet button').filter(has_text='Game desk').first.click()
        assert title()=='Ember Vale'
        key('right')
        assert title()=='Orbital Drift'
        key('a')
        g.wait_for_function("()=>JSON.parse(localStorage.getItem('thorbit-r3')).recent?.[0]==='demo2'")
        assert g.locator('#sheet').is_hidden()
        key('y')
        g.locator('#sheet button').filter(has_text='Game desk').first.click()
        key('b')
        assert g.locator('#sheet h2').inner_text()=='Orbital Drift'
        page.close()
        print(('Paired' if i else 'Single'), 'Game desk swipe, pad, route, stats, favorites, pins, details, preview launch and return passed')
    browser.close()
    assert not errors, errors
