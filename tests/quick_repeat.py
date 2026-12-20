"""Exercise the actual packaged WebView across the AYN hot path."""
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import sys
from zipfile import ZipFile

from playwright.sync_api import sync_playwright, expect


def run(page, entry):
    page.add_init_script("""window.sends=[];
        window.Thor={buzz(){},send(name,payload){
            sends.push(name);
            if(name==='quickSurface'&&JSON.parse(payload).open)
                receive('quickReady',JSON.parse(payload).ticket);
        }};
    """)
    page.goto(entry.as_uri())
    page.evaluate("""receive('profile',JSON.stringify({
        tourDone:true,boot:'Off',sfx:false,animated:true,motion:true,music:false
    }));receive('dual','true');receive('roms','[]')""")
    def keys(*events):
        page.evaluate("steps=>steps.forEach(k=>receive('input',k))",list(events))

    keys('quick','r')
    grid = page.locator('.cq-controls')
    expect(grid.locator('.current')).to_contain_text('Soundtrack')
    page.evaluate("""window.board=document.querySelector('.console-quick');
       window.heldButton=document.activeElement;
       window.scrolls=0;
       const reveal=Element.prototype.scrollIntoView;
       Element.prototype.scrollIntoView=function(...args){
         if(board.contains(this))scrolls++;
         return reveal.apply(this,args);
       };void 0;
    """)
    keys(*(['a','down','a','up']*6))
    assert page.evaluate("board.isConnected&&heldButton===document.activeElement")
    assert page.evaluate("sends.filter(x=>x==='tileStates').length") == 1
    assert page.evaluate('scrolls') == 0
    assert grid.locator('[aria-pressed=true]').count() == 0
    rail = page.locator('.cq-rail .current')
    # Each panel keeps its own focused control until Quick is dismissed.
    keys('down','down','left')
    expect(rail).to_contain_text('Console')
    keys('right')
    expect(grid.locator('.current')).to_contain_text('System controls')
    keys('left')
    keys('down','a')
    expect(grid.locator('.current')).to_contain_text('Media')
    keys('down','left','up','a')
    expect(grid.locator('.current')).to_contain_text('System controls')
    keys('left','down','start')
    expect(grid.locator('.current')).to_contain_text('Player lounge')
    keys('left','down')
    expect(rail).to_contain_text('Settings')
    keys('down')
    expect(rail).to_contain_text('Sleep')
    keys('down')
    expect(rail).to_contain_text('Home')
    keys('b')
    expect(page.locator('#sheet')).to_be_hidden()
    keys('select')
    board = page.locator('#sheet .tk-board')
    expect(board).to_be_visible()
    page.touchscreen.tap(1,1)
    keys('swap')
    board.locator('[data-key=g]').tap()
    page.evaluate("receive('apps','[]');receive('pause','');receive('resume','')")
    keys('swap')
    expect(board.locator('input')).to_have_value('g')
    keys('b')
    expect(board).to_have_count(0)


with TemporaryDirectory() as folder, sync_playwright() as pw:
    with ZipFile(sys.argv[1]) as apk:
        for item in apk.namelist():
            if item.startswith('assets/'):
                apk.extract(item,folder)
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, has_touch=True, is_mobile=True,
                            viewport={'width':960,'height':540})
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_default_timeout(3500)
    run(page,Path(folder)/'assets/index.html')
    assert not errors, errors
    browser.close()
print('PASS packaged keyboard, 12 in-place Quick toggles with a single tile query and no forced scrolling')
