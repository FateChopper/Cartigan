"""AYN key test UI, using a mock Android bridge and browser-only preview."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

INDEX = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for native in (True, False):
        page = browser.new_page(viewport={'width': 640, 'height': 360})
        page.set_default_timeout(3200)
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.add_init_script("""
          window.calls=[];
          window.key=k=>receive('input',k);
          window.row=name=>[...document.querySelectorAll('#sheet button')].find(b=>b.firstChild.textContent===name).click();
          window.startTest=()=>row('Test AYN button');
          window.focused=()=>document.querySelector('#sheet .current').textContent;
        """)
        if native:
            page.add_init_script("window.Thor={send:name=>calls.push(name),buzz(){}}")
        else:
            page.add_init_script("localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',tourDone:true}))")
        page.goto(INDEX)
        if native:
            page.evaluate("receive('profile',JSON.stringify({boot:'Off',tourDone:true}))")
        page.evaluate("key('start');row('Displays & controls');calls.length=0")
        assert page.evaluate("!calls.includes('testKey')")
        if native:
            expected=0
            for status, hint in [('detected','Button detected'),('mapped','Already mapped'),
                                 ('timeout','No button detected'),('cancelled','Test cancelled')]:
                page.evaluate('startTest()')
                expected+=1
                assert page.evaluate("calls.filter(c=>c==='testKey').length")==expected
                assert page.evaluate("calls.filter(x=>['testKey','cancelTestKey'].includes(x)).at(-1)==='testKey'")
                page.evaluate("status=>receive('keyTest',status)",status)
                assert page.evaluate('focused()').startswith('Test AYN button'+hint)
            page.evaluate("startTest();row('Cancel test');receive('keyTest','detected')")
            assert page.evaluate("calls.filter(x=>['testKey','cancelTestKey'].includes(x)).at(-1)==='cancelTestKey' && focused().includes('Test cancelled')")
            page.evaluate("startTest();receive('pause','');receive('resume','')")
            assert page.evaluate("focused().includes('Test cancelled')")
            page.evaluate("startTest();receive('homePressed','');receive('keyTest','timeout')")
            assert page.evaluate("sheet.hidden && calls.filter(x=>x==='cancelTestKey').length===3")
            page.evaluate("key('start');row('Displays & controls')")
        else:
            page.evaluate('startTest()')
            assert 'Simulation only' in page.locator('#sheet p').inner_text()
            page.evaluate("key('quick')")
            assert page.evaluate("focused().includes('Simulated input only')")
            page.evaluate("startTest();key('b')")
            assert page.evaluate("focused().includes('Test cancelled')")
        assert page.evaluate("!calls.some(name=>['learn','save','home','homeSettings'].includes(name))")
        for label in ['Restore lower display','Joystick lighting','During a game']:
            page.evaluate('row',label)
            if label!='Restore lower display':
                page.evaluate("key('b')")
            assert page.evaluate('focused()').startswith(label)
        assert not errors,errors
        print('Mock Android' if native else 'Browser simulation','AYN test and submenu return focus passed')
        page.close()
    browser.close()
