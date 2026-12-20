"""Verify focused pin activation through the actual launcher JS with a simulated Android bridge."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

index = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()

def check(browser, tv, carousel, blocked, guide):
    size = dict(width=1280,height=720) if tv else dict(width=620,height=540)
    page = browser.new_page(offline=True, viewport=size, reduced_motion='reduce')
    page.set_default_timeout(3500)
    errors = []
    page.on('pageerror', lambda err: errors.append(str(err)))
    page.add_init_script("""window.launches=[];
        window.Thor={send(name,body){if(name==='launch')launches.push(JSON.parse(body));},buzz(){}};
        window.keys=(...actions)=>actions.forEach(action=>receive('input',action));""")
    page.goto(index)
    page.evaluate("""([tv,carousel,blocked,guide])=>{
        receive('profile',JSON.stringify({boot:'Off',motion:false,tourDone:true,music:false,
          tvGuide:guide,pins:['Gamma','Alpha','Bravo'],display:'auto',
          layout:{handFoldersCols:3,handFoldersRows:2,tvFoldersCols:3,tvFoldersRows:2,
                  handCarousel:carousel,tvCarousel:carousel}}));
        receive('dual',String(!tv));
        receive('dock',String(tv));
        receive('roms',JSON.stringify(['Alpha','Bravo','Gamma'].map(id=>({
          id,title:id,system:'GBA',uri:'sample/'+id
        }))));
        if(blocked){
          const focus=HTMLButtonElement.prototype.focus;
          HTMLButtonElement.prototype.focus=function(...args){
            if(!this.matches('.ld-pins button'))focus.apply(this,args);
          };
        }
    }""", [tv, carousel, blocked, guide])
    pins = page.locator('#home .ld-pins button')
    expect(pins).to_have_count(3)
    if blocked:
        page.evaluate("keys('down','down','down')")
        if carousel:
            page.evaluate("keys('left')")
    else:
        pins.first.focus()
    selected = page.locator('#home .ld-pins [data-dock-key]')
    expect(selected).to_have_attribute('aria-label','Launch Gamma')
    assert selected.evaluate('node=>node===document.activeElement') != blocked
    if blocked:
        page.evaluate("keys('left')")
        expect(selected).to_have_attribute('aria-label','Launch Bravo')
    page.evaluate("keys('a','a')")
    page.wait_for_function('launches.length > 0')
    actual = page.evaluate('launches.map(({id,uri,system})=>[id,uri,system])')
    expected = 'Bravo' if blocked else 'Gamma'
    assert actual == [[expected,'sample/'+expected,'GBA']], (tv,carousel,blocked,guide,actual)
    assert not errors, errors
    page.close()

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for tv in (False, True):
        for carousel in (False, True):
            check(browser, tv, carousel, True, True)
        check(browser, tv, False, False, False)
    browser.close()
print('PASS one correct pinned launch across handheld, TV, grid, carousel, native focus denial and DOM focus')
