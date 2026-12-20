"""Exercise interrupted scrape selection, controller focus, privacy and a real rescan."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os

document = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
games = [dict(id=f'rom-b7827720-a1d8-4ddd-ab34-9653a7f9cf{i:02}', title=f'Fjord {i}',
              system='GBA', uri=f'content://private/{i}', path=f'secret/Fjord {i}.gba')
         for i in range(22)]
games.append(dict(id='rom-81c19924-7304-419f-909d-ca95348c08c3', title='Coast',
                  system='NDS', uri='content://private/nds', path='secret/Coast.nds'))
apps = [dict(id='org.example.demo', system='Android', title='Demo',uri='org.example.demo')]
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for width, height in [(368,321), (480,418), (960,540)]:
        p = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=width,height=height))
        p.set_default_timeout(3500)
        errors = []
        p.on('pageerror', lambda e: errors.append(str(e)))
        p.add_init_script("""window.sent=[]; window.Thor={buzz(){},send(type,data,session){
            if(type==='fill')sent.push({session,data:JSON.parse(data)})
        }}""")
        p.goto(document.as_uri())
        sheet = p.locator('#sheet')

        def send(event, value):
            p.evaluate("""([type,v])=>receive(type,typeof v==='string'?v:JSON.stringify(v),9)""", [event,value])

        def pad(*keys):
            for key in keys:
                send('input', key)

        def pick(name):
            sheet.locator('button').get_by_text(name, exact=True).first.click()

        send('profile',dict(tourDone=True,boot='Off',music=False))
        send('roms',games)
        pad('start')
        pick('Scrape')
        pick('One game')
        pad('x')
        sheet.locator('input').fill('secret gba')
        pad('start','r','down','down','down')
        current = sheet.locator('button.current span')
        expect(current).to_have_text('Fjord 11')
        send('pause','')
        send('resume','')
        send('apps',apps)
        expect(current).to_have_text('Fjord 11')
        expect(sheet).to_contain_text('11–20 of 22')
        pad('a')
        batch = p.evaluate('sent')
        row = batch[0]['data']['games']
        assert len(batch)==1 and batch[0]['session']==9 and len(row)==1
        assert row[0]['id']==games[11]['id'] and row[0]['title']=='Fjord 11'
        assert 'secret' not in str(batch) and 'content://' not in str(batch)
        pad('b')
        expect(current).to_have_text('One game')
        pick('By system')
        pad('down')
        send('apps',[])
        expect(current).to_have_text('NDS')
        pad('a')
        assert [row['id'] for row in p.evaluate('sent[1].data.games')]==[games[-1]['id']]
        # A replaced ROM list must still invalidate all old actions.
        current.evaluate('el=>window.old=el.closest("button")')
        send('roms',games[:2])
        expect(sheet.locator('h2')).to_have_text('Scrape')
        expect(sheet.locator('.scrape-meter')).to_have_text('0 / 2 covers')
        p.evaluate('old.click()')
        assert p.evaluate('sent.length')==2
        pad('b')
        expect(current).to_have_text('Scrape')
        assert not errors, errors
        p.close()
    browser.close()
print('PASS resume, search, paging, controller focus, scoped payload and rescan in three viewports')
