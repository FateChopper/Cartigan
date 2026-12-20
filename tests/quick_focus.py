"""Quick uses one real focus for every controller action and releases without delay."""
from pathlib import Path
from playwright.sync_api import sync_playwright,expect
import os,sys

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for i,doc in enumerate(sys.argv[1:]):
        p=browser.new_page(offline=True,viewport={'width':970,'height':1100 if i else 540})
        errors=[]
        p.on('pageerror',lambda e:errors.append(str(e)))
        p.set_default_timeout(3200)
        p.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
            boot:'Off',tourDone:true,motion:true,animated:true,music:false,sfx:false,recent:['demo1']
        }))""")
        p.goto(Path(doc).resolve().as_uri())
        g=p.frame(name='cartigan-preview') if i else p.main_frame
        def press(*keys):
            g.evaluate('keys=>keys.forEach(key=>receive("input",key))',list(keys))

        def focus(selector):
            expect(g.locator('.console-quick .current')).to_have_count(1)
            assert g.evaluate('selector=>document.activeElement.matches(selector+".current")',selector),selector
        def marks():
            return g.evaluate("""()=>Array.from(document.querySelectorAll('.cq-controls button:not([hidden])'),
              e=>e===document.activeElement&&e.classList.contains('current'))""")
        press('quick')
        focus('.cq-controls button')
        assert marks()==[True,False,False,False]
        press('up')
        focus('.cq-bell')
        for target in ('.cq-search-key','.cq-recent-key','.cq-folder-key','.cq-bell'):
            press('right')
            focus(target)
        press('left','a')
        expect(g.locator('.cq-jump')).to_be_visible()
        press('b')
        focus('.cq-folder-key')
        press('left','start')
        expect(g.locator('.qp-art')).to_be_visible()
        press('b')
        focus('.cq-recent-key')
        press('left','a')
        expect(g.locator('#sheet input').first).to_be_visible()
        press('b')
        focus('.cq-search-key')
        bank=g.locator('.cq-banks button').nth(1)
        bank.focus()
        focus('.cq-banks button')
        press('start')
        expect(g.locator('.cq-controls .current')).to_contain_text('Soundtrack')
        press('down','down')
        assert marks()==[False,False,True,False]
        press('up','up','up','left','down')
        expect(g.locator('.cq-controls .current')).to_contain_text('Soundtrack')
        press('b')
        expect(g.locator('#sheet')).to_be_hidden()
        press('quick','quick','quick')
        focus('.cq-controls button')
        press('quick')
        p.emulate_media(reduced_motion='reduce')
        press('quick')
        expect(g.locator('.console-quick.cq-motion')).to_have_count(0)
        press('b')
        assert not errors,errors
        print('PASS Quick header, Start, banks, active row, rapid Back and reduced motion',Path(doc).name)
        p.close()
    browser.close()
