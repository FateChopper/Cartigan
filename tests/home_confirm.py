"""Real pointer events in the production Home page with a recording Android bridge."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

INDEX=(Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri()

def check(browser, touch):
    page = browser.new_page(offline=True, viewport=dict(width=840,height=540),
                            reduced_motion='reduce', has_touch=touch)
    page.set_default_timeout(4000)
    errors=[]
    page.on('pageerror', lambda exc: errors.append(str(exc)))
    page.add_init_script("""
      window.launches=[];
      window.Thor={send(name,data){
        if(name==='launch')launches.push(JSON.parse(data));
      },buzz(){}};
      window.key=name=>receive('input',name);
    """)
    page.goto(INDEX)
    page.evaluate("""()=>{
      receive('profile',JSON.stringify({boot:'Off',tourDone:true,music:false,motion:false}));
      receive('dual','true');
      receive('roms',JSON.stringify(['Alpha','Bravo','Cedar'].map(id=>({
        id,title:id,uri:'sample/'+id,system:'GBA'
      }))));
    }""")
    expect(page.locator('.ld-folder.chosen')).to_be_visible()
    page.evaluate("key('a')")
    target=page.locator('.ld-slot[data-id=Bravo]')
    expect(target).to_have_attribute('data-act','select')
    bounds=target.bounding_box()
    point=dict(x=bounds['x']+bounds['width']/2, y=bounds['y']+bounds['height']/2)
    page.evaluate("window.original=document.querySelector('.ld-slot[data-id=Bravo]')")
    if touch:
        client=page.context.new_cdp_session(page)
        client.send('Input.dispatchTouchEvent',dict(type='touchStart',touchPoints=[point]))
    else:
        page.mouse.move(**point)
        page.mouse.down()
    page.evaluate("key('right')")
    expect(target).to_have_attribute('data-act','open')
    assert target.evaluate('b=>b===window.original'), 'test requires a retained button'
    if touch:
        client.send('Input.dispatchTouchEvent',dict(type='touchEnd',touchPoints=[]))
    else:
        page.mouse.up()
    page.wait_for_timeout(450)
    assert page.evaluate('launches.length===0'), 'selection gesture leaked into launch'
    # Back to a normal selection then a fresh activation on the same tile.
    page.evaluate("key('left')")
    expect(target).to_have_attribute('data-act','select')
    activate = target.tap if touch else target.click
    activate()
    expect(target).to_have_attribute('data-act','open')
    assert page.evaluate('launches.length===0')
    if touch:
        activate()
    else:
        target.evaluate('b=>b.click()')  # controller/accessibility click
    page.wait_for_function("launches.length>0")
    assert page.evaluate("launches.map(t=>t.uri)")==['sample/Bravo']
    assert not errors,errors
    page.close()

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for touch in (False, True):
        check(browser,touch)
    browser.close()
print('PASS held selection, controller navigation, fresh activation on mouse, touch and accessibility')
