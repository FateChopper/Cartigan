"""Two profiles sharing ROM IDs must keep their scrape results separate."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os

document = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
games = [dict(id=f'rom-70227bb4-f4c5-40ef-a459-6b32de32eb{i:02}', title=f'Fjord {i}',
              system='GBA', uri=f'content://private/{i}', path=f'private/Fjord {i}.gba')
         for i in range(3)]
first, second, third = (game['id'] for game in games)
manual = dict(title='Custom', manual=True, source='Manual')
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=480, height=418))
    page.set_default_timeout(3000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""window.sent=[];window.Thor={buzz(){},send(type,data,session){
        sent.push({type,data:JSON.parse(data),session})
    }}""")
    page.goto(document.as_uri())

    def send(event, value, session):
        page.evaluate("""([event,value,session])=>receive(event,
            typeof value==='string'?value:JSON.stringify(value),session)""", [event,value,session])

    def select_profile(session):
        send('profile', dict(boot='Off', music=False, tourDone=True, metadata={first:manual}), session)
        send('roms', games, session)
        send('input', 'start', session)
        page.locator('.settings-header nav').get_by_text('Games',exact=True).click()
        page.locator('#sheet button').get_by_text('Scrape', exact=True).click()

    def result(rom, name, session):
        send('metadata', dict(id=rom,title=name,source='Steam'), session)
        send('artSaved', rom, session)

    select_profile(14)
    # A pending batch must not flush into the next session.
    result(third, 'Queued under previous profile', 14)
    select_profile(15)
    page.evaluate('sent.length=0')
    result(third, 'Late previous profile', 14)
    send('artSaved', 'wallpaper', 14)
    send('wallpaper', '1234', 14)
    expect(page.locator('#sheet h2')).to_have_text('Scrape')
    # One current burst includes a manual title, a new title and repeat art.
    result(first, 'Do not replace manual', 15)
    result(second, 'Fresh title', 15)
    send('artSaved', second, 15)
    expect(page.locator('.scrape-meter')).to_have_text('2 / 3 covers')
    saved = page.evaluate("sent.filter(call=>call.type==='save')")
    assert len(saved)==1 and saved[0]['session']==15, saved
    state = saved[0]['data']
    assert state['metadata'] == {first:manual, second:dict(id=second,title='Fresh title',source='Steam')}
    assert set(state['covers']) == {first,second}
    assert state['wallpaper'] != 'Custom'
    # Legitimate wallpaper selection still opens Appearance in this profile.
    send('artSaved', 'wallpaper', 15)
    expect(page.locator('#sheet h2')).to_have_text('Appearance')
    assert page.evaluate("sent.filter(call=>call.type==='save').at(-1).data.wallpaper")=='Custom'
    assert not errors, errors
    browser.close()
print('PASS scrape sessions, batch persistence, manual title, valid and stale wallpapers')
