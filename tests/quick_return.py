"""Quick restores the invoking key and each tab's row across display transfers."""
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright

entry = Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=960,height=540))
    page.set_default_timeout(3000)
    errors = []
    page.on('pageerror',lambda e: errors.append(str(e)))
    page.add_init_script("""window.calls=[];
        window.Thor={buzz(){},send(name,json){
            const args=JSON.parse(json);
            calls.push([name,args]);
            if(name==='quickSurface'&&args.open)setTimeout(()=>receive('quickReady',args.ticket),0);
        }};""")
    page.goto(entry.resolve().as_uri())
    page.evaluate("""receive('profile',JSON.stringify({tourDone:true,boot:'Off',music:false,sfx:false}));
        receive('dual','true');receive('roms','[]')""")
    sheet = page.locator('#sheet')
    quick = sheet.locator('.console-quick')
    hint = quick.locator('.cq-position span')

    def press(*keys):
        page.evaluate('keys=>keys.forEach(k=>receive("input",k))',list(keys))

    def focused(area, text):
        current = quick.locator('.cq-'+area+' .current')
        expect(current).to_be_visible()
        expect(current).to_be_focused()
        expect(current).to_contain_text(text)
        expect(quick.locator('.current')).to_have_count(1)

    def visit(key, title, area, text):
        press(key)
        expect(sheet).to_have_attribute('aria-label',title)
        press('b')
        focused(area,text)

    press('quick')
    focused('controls','Wi-Fi')
    press('down','down')
    for width,height in [(440,384),(559,315),(560,309),(560,467)]:
        press('left','up')
        focused('rail','Home')
        page.set_viewport_size(dict(width=width,height=height))
        focused('banks','Connections')
        press('a' if width==440 else 'start')
        focused('controls','Do Not Disturb')
        page.set_viewport_size(dict(width=960,height=540))
    # No action should fall through to a stale Android shortcut after focus loss.
    page.evaluate('document.activeElement.blur()')
    press('a')
    focused('controls','Do Not Disturb')
    assert not page.evaluate("calls.some(([name])=>name==='systemTile')")

    press('left','down','a')
    focused('controls','Soundtrack')
    expect(hint).to_have_text('Turn on')
    press('a')
    expect(hint).to_have_text('Turn off')
    press('a','down','down')
    visit('a','Console controls','controls','System controls')
    press('down')
    visit('a','Settings','controls','Settings')
    press('left','down','down')
    visit('start','Settings','rail','Settings')
    press('down')
    visit('a','Sleep & standby','rail','Sleep')
    press('up','up','a')
    visit('a','Media lounge','controls','Media lounge')
    press('a','x')
    expect(sheet).to_have_attribute('aria-label','Music room')
    press('b','b')
    focused('controls','Media lounge')
    press('down')
    visit('a','Player lounge','controls','Player lounge')
    press('down','down')
    visit('a','Game library','controls','Game library')
    for child in ('Smart folders','Profile storage'):
        press('a')
        sheet.locator('button span').get_by_text(child,exact=True).first.click()
        expect(sheet).to_have_attribute('aria-label',child)
        press('b','b')
        focused('controls','Game library')
    for key,title in [('r3','Recent games'),('l3','Search titles and systems'),('select','Jump to folder')]:
        visit(key,title,'controls','Game library')
    press('left','up','a')
    focused('controls','Settings')
    press('left','up','a')
    focused('controls','Do Not Disturb')

    # Returning to a newly compact display must also select a visible tab.
    press('left','up','up','a')
    expect(sheet).to_have_attribute('aria-label','Sleep & standby')
    page.set_viewport_size(dict(width=440,height=384))
    press('b')
    focused('banks','Connections')
    press('a')
    focused('controls','Do Not Disturb')
    press('b')
    expect(sheet).to_be_hidden()
    page.set_viewport_size(dict(width=960,height=540))

    def settings_quick():
        page.locator('.preferences nav').get_by_text('Device',exact=True).click()
        page.locator('.preferences').get_by_text('Quick panel',exact=True).click()

    press('start')
    settings_quick()
    focused('controls','Wi-Fi')
    press('r','down','down','down','a')
    expect(page.locator('.preferences .current')).to_contain_text('Quick panel')
    press('b')
    expect(sheet).to_be_hidden()
    press('quick')
    focused('controls','Wi-Fi')
    press('r','down','down','down','a')
    settings_quick()
    focused('controls','Settings')
    press('b')
    expect(sheet).to_be_hidden()
    assert not errors,errors
    browser.close()
print('PASS Quick focus after resize, A hints, row history, delayed display returns and Settings round trips')
