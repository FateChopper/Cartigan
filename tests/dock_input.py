"""Offline controller navigation, with dock button DOM focus deliberately unavailable."""
import os
from pathlib import Path
import sys
from playwright.sync_api import expect, sync_playwright

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(viewport={'width':920,'height':1080}, offline=True, has_touch=True)
    page.set_default_timeout(4500)
    errors=[]
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
      boot:'Off',motion:false,music:false,tourDone:true,pins:['demo1','demo2','demo3'],
      layout:{handFoldersCols:3,handFoldersRows:2,tvFoldersCols:3,tvFoldersRows:2}
    }));""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid=page.frame(name='cartigan-preview')
    folder=grid.locator('.ld-folder.chosen')
    chosen=grid.locator('[data-dock-key]')
    folder.first.wait_for()
    grid.evaluate("""()=>{
      const normal=HTMLButtonElement.prototype.focus;
      HTMLButtonElement.prototype.focus=function(...args){
        if(!this.matches('.home-ribbon button,.ld-pins button'))normal.apply(this,args);
      };
      const pad={mapping:'standard',buttons:Array.from({length:16},()=>({pressed:false})),axes:[0,0,0,0]};
      navigator.getGamepads=()=>[pad];
      window.tilt=async axis=>{
        pad.axes=axis;
        const tick=()=>new Promise(requestAnimationFrame);
        await tick();await tick();pad.axes=[0,0,0,0];await tick();
      };
      window.dispatchEvent(new Event('gamepadconnected'));
    }""")
    def key(*ks):
        grid.evaluate('ks=>ks.forEach(key=>receive("input",key))',ks)
    def slot(i,kind='ribbon'):
        expect(chosen).to_have_attribute('data-act',kind)
        expect(chosen).to_have_attribute('data-index',str(i))
        expect(chosen).to_be_visible()
        assert not chosen.evaluate('el=>el===document.activeElement')
    def capture(label):
        if len(sys.argv)>2: page.locator('#grid').screenshot(path=Path(sys.argv[2])/(label+'.png'))

    key('right','up','up')
    slot(2)
    expect(chosen).to_have_attribute('data-label','Browser')
    key('a')
    expect(grid.locator('#toast')).to_have_text('Browser opens on your Thor in the Android app.')
    expect(grid.locator('#sheet')).to_be_hidden()
    expect(chosen).to_have_count(0)
    key('up')
    slot(2)
    key('right')
    slot(3)
    assert 'Change theme' in chosen.evaluate("e=>getComputedStyle(e,'::after').content")
    capture('dock')
    key('right','left','left','left','a')
    expect(grid.locator('#sheet h2').first).to_have_text('Music room')
    expect(chosen).to_have_count(0)
    key('b')
    expect(folder).to_have_attribute('data-index','1')
    grid.evaluate('tilt([0,-1,0,0])')
    slot(2)
    grid.evaluate('tilt([0,0,-1,0])')
    slot(1)
    grid.evaluate('tilt([0,0,0,1])')
    expect(chosen).to_have_count(0)
    expect(folder).to_have_attribute('data-index','1')
    key('up','b','down','down','down')
    slot(1,'pin')
    key('left','left')
    slot(2,'pin')
    key('up')
    expect(folder).to_have_attribute('data-index','4')
    key('up','up')
    slot(2)
    grid.evaluate("receive('pause','');receive('resume','')")
    expect(chosen).to_have_count(0)
    key('up')
    slot(2)
    page.locator('#sim-tv').click()
    expect(chosen).to_have_count(0)
    expect(grid.locator('.ld-tv')).to_be_visible()
    key('down','down','right')
    slot(2,'pin')
    capture('tv')
    key('b')
    expect(folder).to_have_attribute('data-index','4')
    page.locator('#sim-tv').click()
    key('up','up','quick')
    expect(chosen).to_have_count(0)
    expect(grid.locator('section.cq')).to_be_visible()
    key('b')
    key('up')
    slot(2)
    grid.locator('.ld-folder').first.tap()
    expect(chosen).to_have_count(0)
    expect(grid.locator('.ld-slot.chosen')).to_be_visible()
    assert not errors,errors
    print('PASS dock focus denied, stick axes 0–3, direction holds, activation, exit, pins, TV, pause, Quick and touch')
    browser.close()
