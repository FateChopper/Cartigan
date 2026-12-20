"""Check coverage by system with touch, D-pad, late saves and a library replacement."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright
doc=Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ.get("CHROME"))
    for w,h in [(320,279),(480,418),(960,540)]:
        p=b.new_page(viewport=dict(width=w,height=h),offline=True,reduced_motion='reduce')
        p.set_default_timeout(4000)
        errors=[]
        p.on("pageerror",lambda error:errors.append(str(error)))
        p.add_init_script("window.jobs=[];window.Thor={buzz(){},send(c,d){if(c==='fill')jobs.push(JSON.parse(d))}}")
        p.goto(doc.as_uri())
        def send(event,data):
            p.evaluate('([k,v])=>receive(k,typeof v==="string"?v:JSON.stringify(v),7)',[event,data])
        def pad(key):
            send("input",key)
        def choose(label):
            p.locator('#sheet button').get_by_text(label,exact=True).first.click()
        send("profile",dict(boot="Off",tourDone=True,music=False))
        games=[dict(id='rom-'+str(i),title='Vale '+str(i),uri='content://private/'+str(i),
                    path='private/file'+str(i),system='GBA' if i<2 else 'NDS',hasArt=i==0)
               for i in range(4)]
        send("roms",games)
        pad("start")
        choose("Scrape")
        choose("By system")
        pad("x")
        current=p.locator("#sheet button.current")
        expect(current.locator('small')).to_have_text("1 game")
        pad("a")
        first=p.evaluate("jobs[0]")
        assert first['coversOnly'] and [t['id'] for t in first['games']]==['rom-1']
        assert 'private' not in str(first)
        p.evaluate("receive('artSaved','rom-1',7)")
        pad("a")
        assert p.evaluate('jobs.length')==1
        expect(current.locator('small')).to_have_text("Complete")
        pad("down")
        pad("a")
        assert p.evaluate("jobs[1].games.map(g=>g.id)")==['rom-2','rom-3']
        choose("Missing covers only")
        choose("GBA")
        assert p.evaluate("!jobs[2].coversOnly && jobs[2].games.length===2")
        pad("b")
        expect(current.locator('span')).to_have_text("By system")
        pad("a")
        send("roms",games[:1])
        expect(p.locator('#sheet h2')).to_have_text("Scrape")
        assert not errors,errors
        p.close()
    b.close()
print("PASS by-system cover scope, controller and touch, late save, rescan, focus and private data")
