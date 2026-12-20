"""Observe failed *visible* local art without altering scraper or file ownership."""
from pathlib import Path
import mimetypes
import os

from playwright.sync_api import expect, sync_playwright

assets = Path(__file__).resolve().parents[1] / 'app/src/main/assets'
origin = 'https://appassets.androidplatform.net'
icon = '<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80"><circle cx="40" cy="40" r="35"/></svg>'

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(viewport=dict(width=480, height=418), reduced_motion='reduce', offline=True)
    page.set_default_timeout(3500)
    page.add_init_script("window.calls=[]; window.Thor={send(k,d){calls.push([k,JSON.parse(d)])},buzz(){}}")
    errors, requests = [], []
    page.on('pageerror', lambda err: errors.append(str(err)))
    restored = False

    def serve(route):
        url = route.request.url
        if url.startswith(origin + '/cover/'):
            requests.append(url)
            if 'rom-a?' in url and not restored:
                return route.abort()
            return route.fulfill(body=icon, content_type='image/svg+xml')
        if url.startswith(origin + '/'):
            file = assets / url[len(origin) + 1:]
            if file.is_file() and file.parent == assets:
                return route.fulfill(path=file, content_type=mimetypes.guess_type(file)[0])
        errors.append('Unexpected URL')
        route.abort()

    page.route('**/*', serve)
    page.goto(origin + '/index.html')
    sheet = page.locator('#sheet')

    def send(key, value):
        page.evaluate("([k,v])=>receive(k,typeof v==='string'?v:JSON.stringify(v),7)", [key, value])

    def row(name):
        return sheet.locator('button').filter(has=page.get_by_text(name, exact=True)).first

    def pick(name):
        row(name).click()

    games = [dict(id='rom-'+k, title='Title '+k, uri='content://private/'+k,
                  system='3DS', hasArt=k!='b') for k in 'abc']
    send('profile', dict(tourDone=True, boot='Off', motion=False, music=False))
    send('dual', True)
    send('roms', games)
    page.wait_for_function('calls.some(([k])=>k==="scene")')
    send('input', 'start')
    pick('Scrape')
    expect(sheet.locator('.scrape-meter')).to_have_text('2 / 3 indexed')
    expect(row('Library check').locator('small')).to_have_text('1 failed to load')
    expect(row('Missing covers').locator('small')).to_have_text('1 game')
    before = len(requests)
    pick('Missing covers')
    assert page.evaluate("calls.filter(([k])=>k==='fill').map(([,v])=>v.games.map(g=>g.id))")==[['rom-b']]
    pick('Library check')
    expect(row('Unreadable covers').locator('small')).to_have_text('1')
    expect(row('Missing artwork').locator('small')).to_have_text('1')
    pick('Unreadable covers')
    expect(row('Title a')).to_be_visible()
    assert len(requests)==before
    stale = next(url for url in requests if 'rom-a?' in url)
    restored = True
    pick('Title a')
    expect(page.locator('.ld-slot.chosen .ld-cover img')).to_be_visible()
    send('input','start')
    pick('Scrape')
    expect(row('Library check').locator('small')).to_have_text('Review')
    send('roms',games)
    page.evaluate('url=>coverResult(url,false)',stale)
    pick('Library check')
    expect(row('Unreadable covers').locator('small')).to_have_text('0')
    assert not errors, errors
    assert page.evaluate("calls.filter(([k])=>k==='fill').length")==1
    browser.close()
    print('PASS failed cover, protected scope, local review, reopen, recovery and stale scan')
