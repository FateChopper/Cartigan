"""Exercise Settings on the actual staged WebView from an APK, offline."""
import os
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright


def exercise(page, entry):
    page.add_init_script("""window.calls=[];
      window.Thor={buzz(){},send(cmd,value){calls.push(cmd)}};
    """)
    page.goto(entry.as_uri())
    page.evaluate("""receive('profile',JSON.stringify({
      tourDone:true,theme:'Mint Waves',boot:'Off',sfx:false,animated:true,motion:true,music:false
    }));receive('roms','[]')""")

    def keys(*sequence):
        page.evaluate("s=>s.forEach(key=>receive('input',key))", sequence)

    def wallpaper(playing):
        page.wait_for_function("""playing=>{
          const a=document.querySelector('#tb-sky').getAnimations({subtree:true});
          return a.length && (playing ? a.some(x=>x.playState==='running')
                                      : a.every(x=>x.playState==='paused'));
        }""",arg=playing,timeout=3500)

    sheet = page.locator('#sheet')
    tabs = sheet.locator('nav')
    current = sheet.locator('button.current > span').first
    wallpaper(True)
    keys('start')
    wallpaper(False)
    assert tabs.locator('button').all_text_contents() == ['Home','Games','Device','Apps','System']
    for name, count in [('Home',8),('Games',12),('Device',7),('Apps',6),('System',7)]:
        tabs.get_by_text(name,exact=True).tap()
        expect(tabs.locator('[aria-current=location]')).to_have_text(name)
        expect(sheet.locator('.preferences > button:visible')).to_have_count(count)
        expect(sheet.locator('.preferences > button.current')).to_be_focused()
    expect(current).to_have_text('Software updates')
    keys('a')
    page.evaluate("receive('updates',JSON.stringify({review:true,version:'test',revision:353,message:'Review only'}))")
    expect(sheet.locator('button')).to_have_count(1)
    expect(current).to_have_text('Back')
    page.evaluate("receive('updates',JSON.stringify({review:true,supported:true,version:'test',revision:354,auto:true,message:'Testing'}))")
    expect(current).to_have_text('Check now')
    expect(sheet.locator('p')).to_contain_text('Review builds')
    page.evaluate("receive('updates',JSON.stringify({review:false,version:'alpha',auto:true,message:'Ready'}))")
    expect(current).to_have_text('Check now')
    # Exercise actual bundled CSS at handheld and docked sizes with the bridge offline.
    state = dict(review=False, supported=True, version='0.0.4-alpha', revision=355,
                 latest='v0.0.5', latestRevision=356, checked=1800000000000, auto=True,
                 phase='available', available='v0.0.5', message='Download the update to verify it.')
    def update(**changes):
        page.evaluate("s=>receive('updates',JSON.stringify(s))",dict(state,**changes))
    update()
    expect(sheet.locator('dd').nth(0)).to_have_text('0.0.4-alpha · R355')
    expect(sheet.locator('dd').nth(1)).to_have_text('v0.0.5 · R356')
    expect(sheet.locator('dd').nth(2)).not_to_have_text('Never')
    keys('down', 'down')
    expect(current).to_have_text('Automatic downloads')
    update(phase='ready',ready='v0.0.5',available='',message='Verified. Android will ask before installing.')
    expect(current).to_have_text('Automatic downloads')
    for expected in ['Back','Install update','Remove download','Automatic downloads']:
        keys('down')
        expect(current).to_have_text(expected)
        assert sheet.locator('section.updates').evaluate("""s=>{
            const b=s.querySelector('button.current'), r=b.getBoundingClientRect();
            return s.scrollWidth<=s.clientWidth+1 && r.height>=40 &&
                b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
        }"""), (page.viewport_size,expected)
    keys('b')
    expect(current).to_have_text('Software updates')
    for term, label, group in [('volume','Sound & haptics','Device'),
                               ('ROM folder','Game library','Games'),
                               ('wallpaper','Appearance','Home'),
                               ('api keys','Connected services','Apps'),
                               ('updater','Software updates','System')]:
        keys('y')
        sheet.locator('input').fill(term)
        keys('start')
        expect(current).to_have_text(label)
        keys('a')
        expect(current).to_have_text(label)
        expect(tabs.locator('[aria-current=location]')).to_have_text(group)
    page.locator('.settings-header [data-key=Y]').tap()
    sheet.locator('input').fill('nowhere678')
    keys('start')
    expect(current).to_have_text('Edit search')
    keys('y')
    expect(sheet.locator('input')).to_have_value('nowhere678')
    keys('b')
    expect(current).to_have_text('Software updates')
    keys('right')
    expect(current).to_have_text('Appearance')
    keys('a')
    wallpaper(True)
    keys('b')
    wallpaper(False)
    page.evaluate("receive('pause','');receive('resume','')")
    wallpaper(False)
    page.locator('.settings-header [data-key=B]').tap()
    expect(sheet).to_be_hidden()
    wallpaper(True)
    assert not page.evaluate("calls.some(k=>['settings','roms','service','systemTile'].includes(k))")


with TemporaryDirectory() as folder, sync_playwright() as pw:
    with ZipFile(sys.argv[1]) as apk:
        for item in apk.namelist():
            if item.startswith('assets/'):
                apk.extract(item,folder)
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for width,height in [(320,240),(440,384),(960,540)]:
        errors=[]
        page=browser.new_page(offline=True,has_touch=True,viewport={'width':width,'height':height})
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.set_default_timeout(3200)
        exercise(page,Path(folder)/'assets/index.html')
        assert not errors,errors
        page.close()
    browser.close()
print('PASS Settings pages, touch, Find, shortcuts, row memory, background pause and resume')
