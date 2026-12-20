"""Offline launcher/Android preference parity. No IME is enabled or selected."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

base = Path(__file__).resolve().parents[1]/'app/src/main'
index = base/'assets/index.html'
java = base/'java/dev/thor/home'
assert 'prefs.getInt("keycaps", 0)' in (java/'CartiganIme.java').read_text()
assert '.putInt("keycaps", theme)' in (java/'KeyboardSetup.java').read_text()
assert 'case "keyboardStyle":' in (java/'MainActivity.java').read_text()

palettes = {'Auto':None,'Pearl':'rgb(228, 245, 244)','Graphite':'rgb(17, 36, 53)',
            'High contrast':'rgb(0, 0, 0)'}
with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'))
    for native in [True,False]:
        page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=424,height=369))
        page.set_default_timeout(4000)
        errors=[]
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.add_init_script("""window.calls=[];window.options={
          boot:'Off',music:false,tourDone:true,motion:false,theme:'Night Glass',keycapTheme:'invalid'
        };""" + ("""window.Thor={buzz(){},send(type,value){
          calls.push([type,JSON.parse(value)]);
          if(type==='save')window.saved=JSON.parse(value);
          if(type==='keyboardStyle')window.styleChoice=JSON.parse(value);
        }};""" if native else """localStorage.setItem('thorbit-r3',JSON.stringify(options));"""))
        page.goto(index.as_uri())
        if native:page.evaluate("receive('profile',JSON.stringify(options))")
        page.wait_for_function("document.documentElement.dataset.keycaps==='Auto'")
        page.evaluate("receive('input','start')")
        def click(label):
            page.locator('#sheet button').get_by_text(label,exact=True).first.click()
        page.locator('.settings-header nav').get_by_text('Device', exact=True).click()
        click('Keyboard')
        if not native:expect(page.get_by_text('Choose keyboard',exact=True)).to_have_count(0)
        click('Keycap theme')
        for mode in ['Pearl','Graphite','High contrast','Auto','Pearl']:
            click(mode)
            board=page.locator('#sheet .tk-board')
            expect(board).to_be_visible()
            if palettes[mode]:
                expect(board).to_have_css('background-color',palettes[mode])
            for w,h in [(320,240),(424,369)]:
                page.set_viewport_size(dict(width=w,height=h))
                assert board.evaluate("el=>el.scrollHeight<=el.clientHeight+1 && el.scrollWidth<=el.clientWidth+1"),(mode,w,h)
            board.locator('input').fill('sample-no-export')
            if native:page.evaluate("receive('keyboardState','selected:1')")
            expect(board.locator('input')).to_have_value('sample-no-export')
            page.evaluate("receive('input','b')")
            expect(page.locator('#sheet button.current span')).to_have_text(mode)
            assert page.evaluate("document.documentElement.dataset.keycaps") == mode
            saved=page.evaluate("saved" if native else "JSON.parse(localStorage.getItem('thorbit-r3'))")
            assert saved['keycapTheme']==mode and saved['theme']=='Night Glass'
            assert 'sample-no-export' not in str(saved) + str(page.evaluate('calls'))
            if native:
                assert page.evaluate('styleChoice.theme')==list(palettes).index(mode)
                assert page.evaluate("calls.every(([type,p])=>type!=='keyboard'||p.value==='status')")
        page.evaluate("receive('input','b')")
        expect(page.locator('#sheet button.current span')).to_have_text('Keycap theme')
        click('Try launcher keys')
        expect(page.locator('#sheet input')).to_have_value('')
        page.evaluate("receive('input','start')")
        expect(page.locator('#sheet button.current span')).to_have_text('Try launcher keys')
        if native:
            page.evaluate("receive('profile', JSON.stringify(saved))")
            assert page.evaluate('styleChoice.theme===1')
        assert not errors,errors
        page.close()
    browser.close()
print("PASS four palettes, preview and Android bridge, sample privacy, selection and profile restore")
