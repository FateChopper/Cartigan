"""Exercise real launcher assets in an offline WebView stand-in, without user data."""
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright

root = Path(__file__).resolve().parents[1]


def exercise(page, entry):
    page.set_default_timeout(3200)
    page.add_init_script("""window.log = [];
        window.Thor={buzz(){},send(type,data){log.push([type,JSON.parse(data)])}}""")
    page.goto(entry.as_uri())
    page.evaluate("""()=>{
        receive('profile', JSON.stringify({boot:'Off',tourDone:true,music:true,
            track:'Bamboo Rain',sfx:false,theme:'Mint Waves'}));
        receive('roms','[]');
        act('settings');
    }""")
    sheet = page.locator('#sheet')
    current = sheet.locator('button.current > span').first

    def keys(*events):
        page.evaluate("events=>events.forEach(key=>receive('input',key))",events)

    def shot(name):
        if os.environ.get('TEST_SHOTS'):
            page.screenshot(path=str(root/'build'/f'{name}.png'))

    def visible_after_resize(title):
        expect(current).to_have_text(title)
        page.set_viewport_size({'width':440,'height':384})
        page.wait_for_function("""()=>{
          const row=document.querySelector('.preferences button.current').getBoundingClientRect();
          const header=document.querySelector('.settings-header').getBoundingClientRect();
          const panel=document.querySelector('.preferences').getBoundingClientRect();
          return row.y>=header.bottom && row.bottom<=panel.bottom;
        }""")
        expect(current).to_have_text(title)

    keys('r', *['down']*7)
    visible_after_resize('Library check')
    page.set_viewport_size({'width':960,'height':540})
    keys('r', *['down']*6)
    visible_after_resize('Sleep & standby')
    sheet.locator('[data-key="Y"]').focus()
    page.set_viewport_size({'width':320,'height':240})
    page.wait_for_timeout(100)
    expect(sheet.locator('[data-key="Y"]')).to_be_focused()
    keys('a')
    entry_box = sheet.locator('input')
    hint = sheet.locator('#tk-description')
    count = sheet.locator('output')
    for text, label in [('120 Hz','Displays & controls'), ('Steam Grid DB','Connected services'),
                        ('smart folders','Smart shelves'), ('device keyboard','Keyboard'),
                        ('3×4','Grid layout'), ('rocker','Sound & haptics')]:
        entry_box.fill(text)
        expect(hint).to_contain_text(label)
        expect(count).to_have_text('1 match')
    entry_box.fill('draft_unmatched_123')
    expect(count).to_have_text('0 matches')
    assert 'draft_unmatched_123' not in page.evaluate('JSON.stringify(log)')
    entry_box.fill('rocker')
    assert sheet.locator('.tk-hint').evaluate('el=>el.getBoundingClientRect().bottom<=innerHeight')
    shot('search320')
    keys('start','a')
    expect(current).to_have_text('Sound & haptics')
    keys('a','down','a')
    expect(sheet.locator('.fm-title')).to_have_text('Bamboo Rain')
    expect(sheet.locator('.fm-list button[aria-pressed=true]')).to_contain_text('Bamboo Rain')
    page.set_viewport_size({'width':480,'height':418})
    page.wait_for_timeout(270)
    shot('music480')
    track = sheet.locator('.fm-list button').filter(has_text='Harbor Lights')
    track.focus()
    page.wait_for_function("()=>Sound.nowPlaying()==='Harbor Lights'")
    expect(sheet.locator('.fm-title')).to_have_text('Harbor Lights')
    assert not page.evaluate("log.some(([k,v])=>k==='save' && v.track==='Harbor Lights')")
    keys('b')
    assert page.evaluate('Sound.nowPlaying()') == 'Bamboo Rain'
    expect(current).to_have_text('Soundtrack')
    keys('a')
    track.tap()
    assert page.evaluate('Sound.nowPlaying()') == 'Harbor Lights'
    expect(current).to_have_text('Soundtrack')
    keys('a','down','b')
    page.wait_for_timeout(210)
    assert page.evaluate('Sound.nowPlaying()') == 'Harbor Lights'
    keys('up','a','down','a')
    track.focus()
    expect(sheet.locator('.fm-state')).to_contain_text('Play and use')
    sheet.locator('.fm-list button').filter(has_text='Bamboo Rain').focus()
    page.wait_for_timeout(210)
    assert page.evaluate('Sound.nowPlaying()') == 'Harbor Lights'
    keys('b')


with TemporaryDirectory() as folder, sync_playwright() as pw:
    entry = root/'app/src/main/assets/index.html'
    if len(sys.argv) > 1:
        with ZipFile(sys.argv[1]) as apk:
            for item in apk.namelist():
                if item.startswith('assets/'):
                    apk.extract(item, folder)
        entry = Path(folder)/'assets/index.html'
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True,has_touch=True,viewport={'width':960,'height':540})
    errors = []
    page.on('pageerror',lambda err:errors.append(str(err)))
    exercise(page, entry)
    assert not errors,errors
    browser.close()
print('PASS Settings resize, focus, local Find, track audition, cancel, selection and mute')
