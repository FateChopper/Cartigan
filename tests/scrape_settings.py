"""Exercise controller and touch scraping choices with a recording-only bridge."""
from pathlib import Path
from playwright.sync_api import sync_playwright,expect
import os,sys

with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for dual in (False,True):
        p=b.new_page(viewport=dict(width=720,height=810) if dual else dict(width=320,height=240),offline=True,reduced_motion='reduce')
        p.set_default_timeout(4300)
        errors=[]
        p.on('pageerror',lambda e:errors.append(str(e)))
        if not dual:
            p.add_init_script("""window.calls=[]; window.Thor={buzz(){},send(key,data){calls.push([key,JSON.parse(data)])}}""")
        p.goto(Path(sys.argv[2 if dual else 1]).resolve().as_uri())
        f=p.frame(name='cartigan-preview') if dual else p.main_frame
        def send(key,value):
            f.evaluate("([key,value])=>receive(key,JSON.stringify(value))",[key,value])
        def pad(*keys):
            f.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)
        def pick(name):
            sheet.locator('button').get_by_text(name,exact=True).first.click()
        def batches():
            return f.evaluate("calls.filter(([key])=>key==='fill').map(([,value])=>value.games)")
        sheet=f.locator('#sheet')
        if dual:
            f.locator('.ld-folder').first.wait_for()
            pad('start')
            pick('Scrape')
            pick('Entire library')
            expect(f.locator('#toast')).to_contain_text('Android')
            pad('b')
            expect(sheet.locator('button.current > span')).to_have_text('Scrape')
            assert not errors, errors
            p.close()
            continue
        games=[dict(id='rom-'+str(n),title='Dawn '+str(n),system='NDS' if n%2 else 'GBA',
                    uri='content://private/'+str(n),path='secret/'+str(n),hasArt=n<8) for n in range(23)]
        games[16]['title']='Méteor 2'
        send('profile',dict(boot='Off',tourDone=True,motion=False,music=False,
                            metadata={'rom-16':dict(title='Manual edit',manual=True)}))
        send('roms',[])
        pad('start')
        pick('Scrape')
        pick('Choose ROM folder')
        assert f.evaluate('calls.at(-1)[0]')=='roms' and not batches()
        send('roms',games)
        expect(sheet.locator('.scrape-meter')).to_have_text('8 / 23 covers')
        pick('Entire library')
        batch=batches()[0]
        assert len(batch)==23 and all(set(g)=={'id','system','title','hasMetadata','locked'} for g in batch)
        assert batch[16]==dict(id='rom-16',system='GBA',title='Méteor 2',hasMetadata=True,locked=True)
        pick('By system')
        pick('NDS')
        assert len(batches())==2 and len(batches()[1])==11 and all(g['system']=='NDS' for g in batches()[1])
        pad('b')
        pick('One game')
        pad('r')
        expect(sheet).to_contain_text('11–20 of 23')
        pad('x')
        sheet.locator('input').fill('gba meteor')
        pad('start')
        pick('Manual edit')
        assert batches()[-1]==[batch[16]]
        # A stale row must never send its original target after a rescan.
        sheet.locator('button').filter(has_text='Manual edit').evaluate('el=>window.old=el')
        send('roms',games[:1])
        f.evaluate('old.click()')
        assert len(batches())==3
        expect(sheet.locator('.scrape-meter')).to_have_text('1 / 1 cover')
        before_local=f.evaluate("calls.filter(([event])=>event==='fillLocal').length")
        pick('Import local covers')
        assert f.evaluate("calls.filter(([event])=>event==='fillLocal').length")==before_local+1
        pad('b','b','a','y')
        pick('Scrape this game')
        assert batches()[-1]==[batch[0]] and len(batches())==4
        pad('b','start')
        pick('Scrape')
        twins=[dict(games[0],id='a',path='games/Dawn (EU).gba'),
               dict(games[0],id='b',path='games/Dawn (US).gba')]
        send('roms',twins)
        pick('One game')
        sheet.locator('button').get_by_text('Dawn 0',exact=True).last.click()
        expect(sheet).to_contain_text('games/Dawn (US).gba')
        pad('b')
        assert len(batches())==4
        pad('a')
        pick('Use this copy')
        assert batches()[-1][0]['id']=='b'
        assert 'games/' not in str(batches())
        send('roms',games)
        pick('One game')
        pad('x')
        sheet.locator('input').fill('dawn')
        pad('start')
        # Repeated page changes must never re-normalize all matching names.
        f.evaluate("""()=>{
          const old=String.prototype.normalize;
          window.folds=0;
          String.prototype.normalize=function(...args){folds++;return old.apply(this,args)};
        }""")
        pad('r','l','r')
        expect(sheet).to_contain_text('11–20 of 22')
        assert f.evaluate('folds')==0
        send('roms',[dict(games[0],title='Long title ' * 15)])
        pick('One game')
        badge=sheet.locator('small').get_by_text('GBA',exact=True)
        assert badge.evaluate('e=>e.getBoundingClientRect().height<parseFloat(getComputedStyle(e).lineHeight)*1.5')
        # A controller selection with a cropped suffix stops before the native
        # batch confirmation. Back preserves both the page and row.
        copies=[dict(games[0],id='version'+str(i),title=('Same prefix ' * 10)+str(i),path='games/version'+str(i)+'.gba') for i in range(12)]
        send('roms',copies)
        pick('One game')
        before=len(batches())
        pad('r','down','down','a')
        expect(sheet.locator('h2')).to_have_text('Check game file')
        expect(sheet.locator('p')).to_contain_text(copies[-1]['title'])
        expect(sheet.locator('p')).to_contain_text('games/version11.gba')
        assert len(batches())==before
        pad('b')
        expect(sheet.locator('button.current span')).to_have_text(copies[-1]['title'])
        pad('a')
        for _ in range(10):
            if len(batches())>before:break
            pad('a')
        assert len(batches())==before+1 and batches()[-1][0]['id']=='version11'
        # An ordinary title remains a single action.
        send('roms',games[:1])
        pick('One game')
        pad('down','a')
        assert len(batches())==before+2 and batches()[-1][0]['id']=='rom-0'
        send('roms',games)
        pick('Missing covers')
        last=f.evaluate("calls.filter(([k])=>k==='fill').at(-1)[1]")
        assert last==dict(games=batch[8:],coversOnly=True),last
        f.evaluate("receive('artSaved','rom-8')")
        pick('Missing covers')
        assert batches()[-1]==batch[9:]
        before=len(batches())
        send('roms',games[:8])
        pick('Missing covers')
        assert len(batches())==before
        expect(f.locator('#toast')).to_contain_text('No missing covers in this selection')
        assert not errors, errors
        p.close()
    b.close()
    print('PASS Settings scraper, scopes, progress, game details, rescan guard, private payload and preview')

