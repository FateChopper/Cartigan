"""A delayed native scrape result cannot leave Library check reporting an old count."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os

doc = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
games = [dict(id='rom-'+str(i), title='Fjord '+str(i), uri='content://private/'+str(i), system='GBA')
         for i in range(3)]

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    p = browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=480,height=418))
    p.set_default_timeout(3000)
    errors = []
    p.on('pageerror', lambda e: errors.append(str(e)))
    p.add_init_script("window.Thor={send(){},buzz(){}}")
    p.goto(doc.as_uri())

    def send(type, value):
        p.evaluate("([k,v])=>receive(k,typeof v==='string'?v:JSON.stringify(v),3)", [type,value])

    def pick(name):
        sheet.locator('button').get_by_text(name,exact=True).click()

    sheet = p.locator('#sheet')
    send('profile',dict(tourDone=True, music=False, boot='Off'))
    send('roms',games)
    send('input','start')
    pick('Scrape')
    pick('Library check')
    send('input','down')
    p.evaluate('window.focused=document.activeElement')
    send('artSaved','rom-0')
    send('metadata',dict(id='rom-2',title='Fjord 1',source='Steam'))
    expect(sheet.locator('p')).to_contain_text('1 of 3 games have artwork')
    assert p.evaluate('document.activeElement===window.focused')
    expect(sheet.locator('button.current small')).to_have_text('2')
    send('input','a')
    expect(sheet.locator('button')).to_have_count(3)
    send('input','b')
    pick('Missing artwork')
    expect(sheet).not_to_contain_text('Fjord 0')
    expect(sheet.locator('button')).to_have_count(3)
    send('artSaved','rom-1')
    send('artSaved','rom-2')
    expect(sheet.locator('h2')).to_have_text('Library check')
    expect(sheet.locator('p')).to_contain_text('3 of 3 games have artwork')
    expect(sheet.locator('button.current span')).to_have_text('Missing artwork')
    expect(sheet.locator('button.current small')).to_have_text('0')
    pick('Missing artwork')
    expect(sheet).to_contain_text('No matches')
    send('input','b')
    send('input','b')
    expect(sheet.locator('.scrape-meter')).to_have_text('3 / 3 covers')
    assert not errors, errors
    browser.close()
print('PASS delayed artwork and metadata, Library check focus, counts, duplicate and missing lists')
