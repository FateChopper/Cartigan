"""Check synchronized lounge artwork in the actual dual HTML and privacy of its payloads."""
import hashlib, os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright,expect
path=Path(sys.argv[1]).resolve()
print('Inspecting',hashlib.sha256(path.read_bytes()).hexdigest(),flush=True)
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for swapped in (False,True):
        p=browser.new_page(offline=True,viewport=dict(width=980,height=1100))
        p.set_default_timeout(5000)
        errors=[]
        p.on('pageerror',lambda e:errors.append(str(e)))
        p.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
          boot:'Off',tourDone:true,music:false,sfx:false,avatar:{name:'PrivateName',style:[0,1,2,3,0,1]},
          friends:[{name:'PrivateFriend'}]}))""")
        p.goto(path.as_uri())
        g=p.frame(name='cartigan-preview')
        s=p.frame(name='cartigan-stage')
        g.locator('.ld-folder.chosen').wait_for()
        if swapped:p.locator('#swap').click()
        s.locator('#object .folio').wait_for()
        def key(k):
            g.evaluate("k=>receive('input',k)",k)
        def click(text):
            g.get_by_text(text,exact=True).first.click()
        title=s.locator('#name')
        s.evaluate("""window.libraryModel=document.querySelector('#object .folio')""")
        initial=title.text_content()
        p.evaluate("""() => {
          window.snapshots=[];
          const original=window.showPanel;
          window.showPanel=(data,...rest)=>{if(data.companion)snapshots.push(data.companion);original(data,...rest)};
        }""")
        key('start')
        click('Media lounge')
        sleeve=s.locator('.rec-frame')
        expect(sleeve).to_be_visible()
        expect(s.locator('#object')).to_be_hidden()
        expect(sleeve).to_have_attribute('data-playing','false')
        key('a')
        expect(sleeve).to_have_attribute('data-playing','true')
        s.evaluate("""window.disc=document.querySelector('.rec-disc')""")
        seen=set()
        for _ in range(18):
            key('r')
            expect(title).to_have_text(g.locator('.ml-title strong').text_content())
            ink=g.locator('.ml-album').get_attribute('data-ink')
            expect(sleeve).to_have_attribute('data-ink',ink)
            assert s.evaluate("disc===document.querySelector('.rec-disc')")
            seen.add(ink)
        assert len(seen)==18,seen
        key('a')
        expect(sleeve).to_have_attribute('data-playing','false')
        key('b')
        expect(title).to_have_text(initial)
        key('start')
        click('Player lounge')
        medal=s.locator('.pp-medal')
        expect(medal).to_be_visible()
        initialStyle=medal.get_attribute('data-passport')
        click('Edit avatar')
        expect(title).to_have_text('Avatar studio')
        key('down');key('right')
        expect(medal).not_to_have_attribute('data-passport',initialStyle)
        key('left')
        expect(medal).to_have_attribute('data-passport',initialStyle)
        p.locator('#sim-home').click()
        expect(title).to_have_text(initial)
        assert s.evaluate("libraryModel===document.querySelector('#object .folio')")
        assert p.evaluate("""()=>{
          const data=JSON.stringify(snapshots);
          const passports=snapshots.filter(x=>x.kind==='passport');
          return passports.length>=3 && !data.includes('Private') && passports.every(x=>
          x.style.length===6&&x.style.every(Number.isInteger)&&Object.keys(x).sort().join()==='editing,kind,style');
        }""")
        assert not errors,errors
        print('Swapped',swapped,'18 inks, matched titles, persistent disc, stop, avatar changes, restore and limited payload passed',flush=True)
        p.close()
    browser.close()
