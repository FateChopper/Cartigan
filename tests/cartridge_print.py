"""Exercise system strips on the shipped cartridge with and without a cover."""
import os
from pathlib import Path
import re
import sys
from playwright.sync_api import sync_playwright

base = Path(__file__).resolve().parents[1]
table = base / 'app/src/main/java/dev/thor/home/Emulators.java'
systems = re.findall(r'^\s*add\("([^"]+)",', table.read_text(), re.M)
assert len(systems) >= 59
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce')
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({tourDone:true,boot:'Off',music:false,motion:false}))""")
    page.goto(Path(sys.argv[-1]).resolve().as_uri())
    stage = page.frame(name='cartigan-stage')
    stage.wait_for_selector('.folio')
    for w, h in [(320,180),(368,321),(620,540),(960,540),(1920,1080),(1240,1080)]:
        page.locator('#stage').evaluate("""(el,[w,h])=>{
            el.style.setProperty('width',w+'px','important');
            el.style.setProperty('height',h+'px','important');
        }""", [w,h])
        issues = stage.evaluate("""async systems=>{
            await document.fonts.ready;
            const issues=[];
            const show=system=>showHero({title:'Test game',system,folder:false,spin:false});
            const get=s=>document.querySelector('#object .ld-label '+s);
            for(const system of systems){
                show(system);
                const name=get('b span');
                if(!name || name.scrollWidth>name.clientWidth+1 ||
                    document.querySelector('#subtitle').textContent!==system){
                    issues.push(system);
                }
            }
            show('PlayStation Portable');
            if(get('b span').textContent!=='PSP' || !get('[data-pocket=psp]'))
                issues.push('Portable title');
            show('Nintendo 3DS');
            if(!get('[data-pocket=three]')||get('b span').textContent!=='3DS')
                issues.push('Handheld title');
            show('<input type=text>');
            if(get('input')||get('b span').textContent!=='<input type=text>')
                issues.push('Literal label');
            return issues;
        }""", systems)
        assert not issues, (w, h, issues)
    browser.close()
    print('PASS',len(systems),'platforms on six displays, aliases, original system subtitles and untrusted labels')
