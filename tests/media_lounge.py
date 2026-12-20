"""Exercise the local Media lounge using Chromium and a session-only photo."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright

root=Path(__file__).resolve().parents[1]
target=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else root/'app/src/main/assets/index.html'
with sync_playwright() as api:
    browser=api.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True,reduced_motion='reduce')
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.goto(target.as_uri())
    page.evaluate("""localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',music:false,theme:'Sakura Local',tourDone:true}))""")
    page.reload()
    page.set_default_timeout(8000)
    grid=page.frame(name='cartigan-preview') or page
    def pad(k): grid.evaluate("k=>receive('input',k)",k)
    grid.locator('#home button').first.wait_for()
    grid.evaluate("act('media')")
    deck=grid.locator('.ml-deck')
    deck.wait_for()
    viewports=[(960,540),(640,480),(374,236),(384,778)] if grid is page else [(864,1080)]
    for w,h in viewports:
        page.set_viewport_size({'width':w,'height':h})
        if os.getenv('CAPTURE'):page.screenshot(path=str(Path(os.environ['CAPTURE'])/f'lounge-{w}.png'))
        assert grid.evaluate("""() => [...document.querySelectorAll('.ml button')].every(b=>{
          const r=b.getBoundingClientRect();
          return r.left>=0&&r.right<=innerWidth+1&&r.top>=0&&r.bottom<=innerHeight+1&&
          b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
        })"""),(w,h)
    page.set_viewport_size({'width':960,'height':540})
    pad('a')
    assert grid.locator('.ml-playing').count()
    previous=deck.locator('strong').text_content()
    pad('r');assert deck.locator('strong').text_content()!=previous
    pad('l');assert deck.locator('strong').text_content()==previous
    pad('a');assert grid.locator('.ml-playing').count()==0
    pad('down')
    assert grid.locator('.ml-shelf .current').count()==1
    for name in ('Gallery','Photos','Music','Videos'):
        grid.get_by_text(name,exact=True).click()
        duo=grid.locator('dialog.duo')
        duo.wait_for()
        if name=='Photos':
            duo.locator('input[type=file]').set_input_files(str(root/'app/src/main/assets/brand.webp'))
            assert duo.locator('h2').text_content()=='brand.webp'
            assert duo.locator('img').get_attribute('src').startswith('blob:')
        if name=='Music':
            duo.get_by_text('Play',exact=True).click()
            duo.get_by_text('Pause',exact=True).wait_for()
        duo.get_by_text('Close',exact=True).click()
        deck.wait_for()
        assert grid.locator('.ml-shelf .current span').text_content()==name
    pad('b')
    assert grid.locator('#sheet').is_hidden() and not errors,errors
    print('Media lounge passed local playback, photo import, navigation, track changes and focus restoration.')
    browser.close()
