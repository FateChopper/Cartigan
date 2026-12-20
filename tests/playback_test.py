"""Check scenery on two panels under normal, frozen, and explicitly paused conditions."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True,viewport={'width':920,'height':1080})
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    home=page.frame(name='cartigan-preview')
    stage=page.frame(name='cartigan-stage')
    home.locator('.ld-folder.chosen').first.wait_for()
    def change(**options):
        home.evaluate("p=>receive('profile',JSON.stringify(p))",dict(boot='Off',tourDone=True,music=False,**options))
    def status(name):
        for f in (home,stage): f.wait_for_function('name=>Themes.playback()===name',arg=name,timeout=8000)
    change(motion=False)
    status('Live')
    assert stage.locator('.showcase').get_attribute('data-spin')=='false'
    change(wallCompat=True)
    status('Compatibility')
    for f in (home,stage):
        shape=f.locator('#tb-sky .live-icon').first
        before=shape.evaluate('el=>el.style.transform')
        assert before
        f.wait_for_function("before=>document.querySelector('.live-icon').style.transform!==before",arg=before)
    change(eco=True,wallCompat=True)
    status('Paused')
    for f in (home,stage):
        f.evaluate("document.getElementById('tb-sky').getAnimations=()=>[]")
    change()
    status('Compatibility')
    home.evaluate("receive('input','start')")
    home.get_by_text('Appearance',exact=True).first.click()
    home.get_by_text('Wallpaper playback',exact=True).first.click()
    expect(home.locator('#sheet p').first).to_contain_text('Compatibility')
    home.get_by_text('Still',exact=True).first.click()
    status('Paused')
    assert not errors,errors
    print('PASS wallpaper control, independent cartridge switch, both renderers, simulated stalled tracks, Eco and Still')
    browser.close()
