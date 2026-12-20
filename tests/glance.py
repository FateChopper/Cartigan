"""Use one Dual HTML export to check status placement, sync and privacy."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright, expect

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv("CHROME"))
    page = browser.new_page(offline=True, viewport={"width": 920, "height": 1080})
    errors = []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name="cartigan-preview")
    art = page.frame(name="cartigan-stage")
    badge = art.locator("#glance")

    def setup(**prefs):
        grid.evaluate("p=>receive('profile', JSON.stringify(p))", dict(
            tourDone=True, boot='Off', motion=False, music=False,
            signature='Hidden nickname', **prefs))

    def pad(key):
        grid.evaluate("k=>receive('input',k)", key)

    def check_row():
        assert art.evaluate("""()=>{
          const row=document.querySelector('.sys');
          const cells=[...row.children].filter(c=>!c.hidden).map(c=>c.getBoundingClientRect());
          return cells.every((box,i)=>box.width>0 && box.right<=innerWidth &&
            (!i || cells[i-1].right<=box.left+.1));
        }""")

    setup(glance='Position')
    expect(badge).to_contain_text('Folder 1 /')
    check_row()
    pad('a')
    pad('right')
    expect(badge).to_have_text('Game 2 / 12')
    pad('swap')
    expect(art.locator('html')).to_have_attribute('data-screen','lower')
    check_row()
    setup(glance='Library', widgets=[])
    expect(badge).to_have_text('12 games')
    expect(badge).to_be_visible()
    for private in (False, True):
        setup(glance='Play time', journalPrivate=private, playtime={'demo0':3910})
        pad('a')
        if private:
            expect(badge).to_be_hidden()
            expect(badge).to_have_text('')
        else:
            expect(badge).to_have_text('≈ 1h 5m played')
    setup(glance='Progress',plays={'demo0':1,'demo1':4},playtime={'demo2':100},recent=['demo1'],
          journalEntries={'demo0':{'state':'On hold','note':'never transmit'},'demo1':{'state':'never transmit'}},
          later=['demo2'])
    expect(badge).to_have_text('3 / 12 played')
    pad('a')
    expect(badge).to_have_text('On hold')
    pad('right')
    expect(badge).to_have_text('Played')
    pad('right')
    expect(badge).to_have_text('Play later')
    pad('swap')
    expect(badge).to_have_text('Play later')
    setup(glance='Launch count',plays={'demo0':1,'demo1':3,'demo2':-100})
    expect(badge).to_be_hidden()
    pad('a')
    expect(badge).to_have_text('1 launch')
    pad('right')
    expect(badge).to_have_text('3 launches')
    pad('right')
    expect(badge).to_have_text('0 launches')
    for mode in ('Progress','Launch count'):
        setup(glance=mode,gameGlance=mode,journalPrivate=True,plays={'demo0':7})
        expect(badge).to_have_text('')
        pad('a')
        expect(badge).to_be_hidden()
        expect(badge).to_have_text('')
    assert grid.evaluate('''Widgets.values({widgets:['Last played'],journalPrivate:true},
      {groups:[{key:'recent',titles:[{title:'secret'}]}]})['Last played']''')=='Private'
    setup(glance='<img src=x>')
    expect(badge).to_be_hidden()
    setup(glance='Library',gameGlance='Position')
    expect(badge).to_have_text('12 games')
    pad('a')
    expect(badge).to_have_text('Game 1 / 12')
    pad('start')
    def choose(label):
        grid.locator('#sheet button').get_by_text(label,exact=True).first.click()
    for item in ['Shortcuts & widgets','Edit widgets','Artwork screen']:
        choose(item)
    pad('down')
    pad('right')
    expect(badge).to_have_text('12 games')
    choose('Clear both')
    expect(badge).to_be_hidden()
    choose('Undo changes')
    expect(badge).to_have_text('Game 1 / 12')
    assert not errors, errors
    browser.close()
    print('PASS artwork widget selection, arrangement, swap, privacy and invalid profiles')
