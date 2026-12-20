"""Repeated Android HOME bridge events in Chromium. No Android role changes."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

INDEX = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(viewport={'width': 960, 'height': 540})
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""
      window.calls=[];
      window.Thor={send:(name,data)=>{calls.push(name); if(name==='quickSurface'&&JSON.parse(data).open)receive('quickReady',JSON.parse(data).ticket); if(name==='scene')window.slot=JSON.parse(data).insertion;},buzz(){}};
      window.key=k=>receive('input',k);
      window.press=()=>receive('homePressed','');
      window.chosen=()=>document.querySelector('#home [aria-pressed=true]')?.dataset.id;
    """)
    page.goto(INDEX)
    page.evaluate("""() => {
      press();
      receive('profile', JSON.stringify({boot:'Off',swapped:true,theme:'Sakura'}));
      receive('dual','true');
      receive('roms', JSON.stringify(['Alpha','Bravo','Charlie'].map(title=>({id:title,uri:title,title,system:'GBA'}))));
    }""")
    page.wait_for_selector('.tour')
    page.evaluate('press()')
    page.get_by_text('Skip setup',exact=True).click()
    page.evaluate("key('a'); key('right'); key('start'); calls.length=0; press(); press()")
    assert page.evaluate("sheet.hidden && document.querySelector('.ld-folders') && chosen()==='all'")
    page.evaluate("key('a'); receive('pause',''); press(); receive('resume','')")
    assert page.evaluate("chosen()==='Bravo' && document.documentElement.dataset.screen==='upper' && document.documentElement.dataset.theme==='Sakura'")
    page.evaluate("key('quick'); press(); key('a'); key('select'); press()")
    assert page.evaluate("sheet.hidden && document.querySelector('.ld-folders') && chosen()==='all'")
    page.evaluate("key('y'); Array.from(document.querySelectorAll('#sheet button')).find(b=>b.innerText.includes('Move on grid')).click(); key('right'); press()")
    assert page.evaluate("chosen()==='all'")
    page.evaluate("key('a'); key('a'); press()")
    assert page.evaluate("!!window.slot && chosen()==='Bravo'")
    page.evaluate("receive('stageSeated',window.slot)")
    page.wait_for_function("calls.includes('launch')")
    assert page.evaluate("!calls.some(x=>['save','home','homeSettings'].includes(x))")
    assert not errors, errors
    print('Home bridge passed: tour, Settings, Quick panel, search, move cancellation, selection, swap, pause/resume, launch and no role requests')
    browser.close()
