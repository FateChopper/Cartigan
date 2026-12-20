"""Live search in the portable paired preview. Only aggregate counts reach the stage."""
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport={'width':980,'height':1040}, reduced_motion='reduce')
    page.set_default_timeout(4500)
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',JSON.stringify({
      boot:'Off',tourDone:true,music:false,sfx:false,glance:'Library'}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    grid.locator('.ld-folder.chosen').first.wait_for()
    page.evaluate("""()=>{
      const send=window.showPanel;
      window.reports=[];
      window.showPanel=(data,...args)=>{reports.push(data);send(data,...args);};
    }""")
    sheet = grid.locator('#sheet')
    meter = sheet.locator('output')
    field = sheet.locator('input')
    glance = stage.locator('#glance')

    def keys(*names):
        grid.evaluate("keys=>keys.forEach(k=>receive('input',k))",names)

    def choose(name):
        sheet.locator('button span').get_by_text(name,exact=True).first.click()

    def search(term,count):
        field.fill(term)
        expect(meter).to_have_text(count)

    def receive(event,value):
        grid.evaluate("([event,value])=>receive(event,JSON.stringify(value))",[event,value])

    expect(glance).to_have_text('12 games')
    keys('quick','r')
    grid.locator('.cq-search-key').click()
    expect(meter).to_have_text('12 titles')
    expect(page.locator('#frame')).not_to_have_class('swap')
    search('never-forward-391','No matches')
    expect(glance).to_have_text('No matches')
    assert 'never-forward-391' not in page.evaluate("JSON.stringify(reports)")
    search('SWITCH','2 matches')
    expect(glance).to_have_text('2 matches')
    search('Rush','1 match')
    expect(glance).to_have_text('1 match')
    saved = page.evaluate('reports.length')
    search('Rush 3DS','1 match')
    page.wait_for_timeout(190)
    assert page.evaluate('reports.length')==saved
    sheet.locator('[data-key=clear]').click()
    expect(glance).to_have_text('12 games')
    keys('b')
    expect(grid.locator('.cq-search-key.current')).to_be_focused()
    keys('down')
    expect(grid.locator('.cq-controls .current')).to_contain_text('Soundtrack')
    keys('l3')
    search('cloud','1 match')
    keys('start')
    expect(grid.locator('.ld-slot.chosen')).to_have_attribute('aria-label','Cloudbound')
    expect(glance).to_have_text('12 games')

    keys('b','start','r')
    choose('Search library')
    search('switch','2 matches')
    keys('b')
    expect(sheet.locator('button.current')).to_contain_text('Search library')
    keys('l')
    choose('Home ribbon')
    choose('Shortcut 1')
    choose('Search library')
    keys('b','b')
    grid.locator('.home-ribbon [aria-label="Shortcut Search library"]').click()
    expect(meter).to_have_text('12 titles')
    field.fill('never-forward-391')
    keys('b')
    page.wait_for_timeout(170)
    expect(glance).to_have_text('12 games')
    assert 'never-forward-391' not in grid.evaluate("localStorage.getItem('thorbit-r3')")

    keys('select')
    search('rescan','No matches')
    receive('roms',[dict(title='Rescan',id='id',uri='fixture',system='3DS'),
                    dict(title='Second',id='id2',uri='fixture2',system='NDS')])
    expect(meter).to_have_text('1 match')
    expect(glance).to_have_text('1 match')
    keys('b')
    for flag in ['eco','journalPrivate','swapped']:
        receive('profile',dict(boot='Off',tourDone=True,music=False,glance='Library',**{flag:True}))
        keys('select')
        search('hidden','No matches')
        expect(glance).to_have_text('2 games')
        keys('b')
    receive('profile',dict(boot='Off',tourDone=True,music=False,glance='Library'))
    keys('start','r')
    choose('Peanuts Native')
    choose('Link by title ID')
    field.fill('ABCDEF0011223344')
    expect(meter).to_have_text('16 / 16')
    expect(glance).to_have_text('2 games')
    assert page.evaluate("reports.every(s=>!/(never-forward-391|ABCDEF0011223344)/.test(JSON.stringify(s)))")
    assert not errors,errors
    browser.close()
print('PASS Search counts, stage isolation, rescan, shortcuts, Quick return and privacy guards')
