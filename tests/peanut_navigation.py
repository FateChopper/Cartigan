"""Controller focus during library refresh and folder traversal past shortcuts."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

entry = Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
pkg = 'dev.nxnative.android.peanuts'
build = dict(id=pkg, uri=pkg, system='Android', title='Peanuts Native', peanuts=True, shortcutOnly=True)
links = {f'040074A01BF12{i:03d}': dict(name=f'Title {i:02d}', pkg=pkg) for i in range(30)}
roms = [
    dict(title='A PS2', system='PS2', id='doc2', uri='content://games/document2'),
    dict(title='SD Cart', system='GBA', id='doc', uri='content://games/document'),
]

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, viewport=dict(width=720, height=540))
    page.set_default_timeout(4000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""window.launches=[];
      window.Thor={send(cmd,body){if(cmd==='launchPeanut') launches.push(JSON.parse(body).titleId)},buzz(){}};""")
    page.goto(entry.as_uri())

    def event(kind, data):
        page.evaluate('([k,d])=>receive(k,JSON.stringify(d),1)', [kind,data])

    def pad(*keys):
        page.evaluate("keys=>keys.forEach(k=>receive('input',k))", keys)

    event('profile', dict(boot='Off', tourDone=True, music=False, motion=False,
                           front=['all','peanut-links','media','system:GBA'], peanutLinks=links))
    event('dual', True)
    event('roms', roms)
    event('apps', [build])

    slot = page.locator('.ld-slot.chosen')
    pad('a')
    expect(slot).to_have_attribute('data-id', 'doc2')
    pad('r2')
    expect(slot).to_have_attribute('data-id', 'doc')
    pad('l2')
    expect(slot).to_have_attribute('data-id', 'doc2')
    pad('b')
    page.locator('.ld-folder[data-id="peanut-links"]').click()
    selected = page.locator('#sheet button.current span')
    pad('down','down')
    expect(selected).to_have_text('Title 02')
    event('apps', [build])
    expect(selected).to_have_text('Title 02')
    pad('r','down','down')
    expect(selected).to_have_text('Title 14')
    event('roms', roms)
    expect(selected).to_have_text('Title 14')
    pad('a','b')
    expect(selected).to_have_text('Title 14')

    # A refresh while the user is on Back must not redirect an A press to a game.
    pad('l','up','up','up','up','up')
    expect(selected).to_have_text('Back')
    event('apps', [build])
    expect(selected).to_have_text('Back')
    pad('a')
    expect(page.locator('#sheet')).to_be_hidden()

    pad('a','down','down')
    event('apps', [build])
    pad('a','a')
    assert page.evaluate('launches') == ['040074A01BF12002']
    assert not errors, errors
    browser.close()
print('PASS Peanuts controller focus through scans, launch identity, trigger traversal in both directions')
