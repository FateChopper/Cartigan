"""Exercise the real UI and simulated Android display events in Chromium."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

INDEX = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(viewport={'width':960,'height':540})
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""
      window.calls=[];
      window.Thor={send:(name,data)=>{
        const args=JSON.parse(data);
        calls.push([name,args]);
        if(name==='scene'&&args.insertion)window.slot=args.insertion;
      },buzz(){}};
      window.key=k=>receive('input',k);
      window.dock=flag=>receive('dock',String(flag));
      window.dual=flag=>receive('dual',String(flag));
      window.row=name=>[...document.querySelectorAll('#sheet button')].find(b=>b.firstChild.textContent===name);
      window.selected=()=>document.querySelector('#home [aria-pressed=true]')?.dataset.id;
      window.tvMode=()=>!!document.querySelector('.ld-tv');
      window.launches=()=>calls.filter(([name])=>name==='launch');
    """)
    page.goto(INDEX)
    page.evaluate("""() => {
      receive('profile',JSON.stringify({boot:'Off',tourDone:true,swapped:true,layout:{handGamesCols:5,tvGamesCols:3}}));
      dual(true);
      receive('roms',JSON.stringify(['Alpha','Bravo'].map(title=>({id:title,uri:title,title,system:'GBA'}))));
      key('ribbon3');
    }""")
    assert page.evaluate("calls.filter(([name])=>name==='browser')") == [['browser', {}]]
    page.evaluate("""() => {
      key('a');key('right');key('start');calls.length=0;dock(true);key('swap');
    }""")
    assert page.evaluate("tvMode() && row('Grid layout').textContent.includes('TV') && !toast.hidden && !calls.some(([n])=>n==='save')")
    page.evaluate("row('Grid layout').click();dock(false)")
    assert page.evaluate("row('Editing').textContent.includes('Handheld')")
    page.evaluate("key('b');row('Displays & controls').click();dock(true)")
    assert page.evaluate("row('Swap screens').textContent.includes('Unavailable')")
    page.evaluate("row('Layout').click();row('tv').click();dock(false);key('swap')")
    assert page.evaluate("tvMode() && calls.filter(([n])=>n==='save').every(([,p])=>p.display==='tv'&&p.swapped)")
    page.evaluate("row('Layout').click();row('auto').click();key('b');key('b')")
    assert page.evaluate("!tvMode() && document.documentElement.dataset.screen==='upper' && selected()==='Bravo'")
    for event in ['dock(true)','dual(false)']:
        page.evaluate("key('a');"+event+";receive('stageSeated',window.slot)")
        page.wait_for_timeout(80)
        assert page.evaluate("!!slot && !launches().length && selected()==='Bravo'")
        page.evaluate("dock(false);dual(true);window.slot=''")
    page.evaluate("dock(true);key('a');dock(false)")
    page.wait_for_timeout(150)
    assert page.evaluate("!launches().length && selected()==='Bravo'")
    page.evaluate("key('a');dual(true);dock(false);receive('stageSeated',window.slot)")
    page.wait_for_function("launches().length===1",timeout=3000)
    assert page.evaluate("launches()[0][1].id==='Bravo'")
    assert not errors,errors
    print('Dock bridge passed: TV overrides, live settings, selection and swap retention, interrupted insertions, single launch after stable display')
    browser.close()
