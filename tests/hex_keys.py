"""Exercise title ID entry, rejection and profile storage in the actual paired preview."""
from pathlib import Path
import os
import sys

from playwright.sync_api import expect, sync_playwright

sizes = [(442,385), (352,307), (289,251), (424,369), (381,332),
         (1240,1080), (960,540), (672,378), (286,249)]
title = '040074A01BF12000'
fit = """([w,h])=>{
  const frame=document.getElementById('grid');
  frame.style.setProperty('width',w+'px','important');
  frame.style.setProperty('height',h+'px','important');
}"""
check = """async board=>{
  await document.fonts.ready;
  await new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done)));
  const hits=[...board.querySelectorAll('input,button')];
  const unclipped=[...board.children,...hits].every(el=>{
    const r=el.getBoundingClientRect();
    return r.top>=0 && r.left>=0 && r.bottom<=innerHeight+.5 && r.right<=innerWidth+.5;
  });
  const enabled=hits.every(el=>{
    const r=el.getBoundingClientRect();
    return el.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
  });
  return [innerWidth,innerHeight,unclipped,enabled,board.scrollHeight<=board.clientHeight+1];
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=1366,height=1080))
    page.set_default_timeout(5000)
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({tourDone:true,music:false,sfx:false,boot:'Off'}));""")
    errors = []
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name='cartigan-preview')
    grid.locator('.ld-grid .ld-folder.chosen').wait_for()
    board = grid.locator('.tk-board')
    field = board.locator('input')

    def pad(*keys):
        grid.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def choose(label):
        grid.locator('#sheet button span').get_by_text(label,exact=True).first.click()

    def tap(key):
        board.locator(f'[data-key="{key}"]').click()

    def all_sizes():
        for width,height in sizes:
            page.evaluate(fit,[width,height])
            result = board.evaluate(check)
            assert result==[width,height,True,True,True],result
        page.evaluate(fit,[442,385])

    pad('start')
    grid.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Peanuts Native')
    choose('Link by title ID')
    expect(field).to_have_attribute('maxlength','16')
    chars = board.locator('button').evaluate_all('items=>items.map(n=>n.dataset.key)')
    assert sorted(key for key in chars if len(key)==1)==list('0123456789ABCDEF')
    all_sizes()
    pad('a','right','a','l','x','r')
    expect(field).to_have_value('2')
    tap('prev')
    tap('D')
    tap('next')
    tap('A')
    expect(field).to_have_value('D2A')
    tap('clear')
    expect(field).to_have_value('')
    field.press_sequentially('0a5')
    expect(field).to_have_value('0a5')
    field.press('Escape')
    choose('Link by title ID')
    for bad in (title+'A',title[:-1]+'G',title[:15]):
        field.fill(bad)
        pad('start')
        expect(grid.locator('#toast')).to_contain_text('16 characters')
        expect(field).to_have_attribute('maxlength','16')
    tap('clear')
    grid.evaluate("""()=>Object.defineProperty(navigator,'clipboard',{configurable:true,
      value:{readText:async()=>window.pasteText}})""")
    grid.evaluate("t=>window.pasteText=t",title+'A')
    tap('paste')
    expect(field).to_have_value('')
    grid.evaluate("t=>window.pasteText=t",title.lower())
    pad('y')
    expect(field).to_have_value(title.lower())
    expect(board.locator('output')).to_have_text('16 / 16')
    tap('F')
    pad('start')
    expect(field).to_have_attribute('maxlength','16')
    tap('delete')
    tap('0')
    field.press('Enter')
    expect(field).to_have_attribute('aria-label','Game name')
    expect(field).to_have_attribute('maxlength','240')
    all_sizes()
    field.fill('Winter Sun')
    pad('start')
    expect(grid.locator('#sheet')).to_contain_text('Winter Sun')
    links = grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).peanutLinks")
    assert links=={title:{'name':'Winter Sun','pkg':''}},links
    assert not errors,errors
    browser.close()
print('PASS 18 title ID and name layouts, controller, physical typing, paste, overflow, validation and saving')
