"""Large Peanuts profiles should never create an unbounded controller menu."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

index = Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
stable = 'dev.nxnative.android.peanuts'
links = {f'{i:016X}':dict(name='Game '+str(i),pkg=stable) for i in range(512,0,-1)}
links['0000000000000200']['name']='Zéphyr'
profile = dict(tourDone=True,boot='Off',music=False,motion=False,peanutLinks=links)

with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=424,height=369))
    page.set_default_timeout(3000)
    errors = []
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script("""window.log=[];window.Thor={buzz(){},send(type,json){
      window.log.push([type,JSON.parse(json)]);
    }}""")
    page.goto(index.as_uri(),timeout=30000)
    sheet = page.locator('#sheet')
    current = sheet.locator('button.current')

    def receive(event,data):
        page.evaluate("([k,d])=>receive(k,JSON.stringify(d))",[event,data])

    def pad(key):
        page.evaluate("k=>receive('input',k)",key)

    def choose(label):
        sheet.locator('button span').get_by_text(label,exact=True).first.click()

    def submit(text):
        sheet.locator('input').fill(text)
        pad('start')

    receive('profile',profile)
    pad('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Peanuts Native')
    assert sheet.locator('button').count() < 15
    choose('Linked games')
    expect(sheet).to_contain_text('No build')
    receive('apps',[dict(id=stable,title='Peanuts Native',uri=stable,system='Android',peanuts=True)])
    expect(sheet).not_to_contain_text('No build')
    expect(current).to_contain_text('Game 1')
    assert sheet.locator('button').count() <= 18
    expect(sheet).to_contain_text('1 / 43')
    for w,h in [(424,369),(280,240),(800,480)]:
        page.set_viewport_size(dict(width=w,height=h))
        if os.getenv('SHELF_QA'):page.screenshot(path=f'shelf{w}.png')
        assert page.evaluate("""()=>{
          const section=document.querySelector('.peanut-shelf');
          const box=section.getBoundingClientRect();
          return [...section.querySelectorAll('button')].every(button=>{
            const rect=button.getBoundingClientRect();
            return rect.width>=40&&rect.height>=40&&rect.left>=box.left&&rect.right<=box.right;
          })&&section.scrollHeight<=section.clientHeight+1;
        }""")
    page.set_viewport_size(dict(width=280,height=240))
    pad('x')
    submit('game')
    if os.getenv('SHELF_QA'):page.screenshot(path='filtered.png')
    assert sheet.locator('button span').get_by_text('Search',exact=True).first.evaluate('s=>s.scrollWidth<=s.clientWidth')
    choose('Clear')
    pad('r')
    expect(current).to_contain_text('Game 13')
    choose('L')
    pad('l')
    expect(current).to_contain_text('Game 505')
    choose('43 / 43')
    submit('10')
    expect(current).to_contain_text('Game 109')
    pad('x')
    submit('zephyr')
    expect(current).to_contain_text('Zéphyr')
    pad('a')
    expect(sheet).to_contain_text('Play with Peanuts Native')
    pad('b')
    expect(current).to_contain_text('Zéphyr')
    choose('Search')
    submit('nonsense')
    expect(sheet).to_contain_text('No games match')
    choose('Clear')
    pad('x')
    submit('000000000000000a')
    expect(current).to_contain_text('Game 10')
    choose('Game 10')
    choose('Remove link')
    choose('Remove from profile')
    expect(sheet).to_contain_text('No games match')
    choose('Clear')
    expect(sheet.locator('output')).to_have_text('511')
    pad('a')
    choose('Play with Peanuts Native')
    assert page.evaluate("log.find(x=>x[0]==='launchPeanut')[1].titleId")=='0000000000000001'
    assert not page.evaluate("log.some(x=>['scan','roms'].includes(x[0]))")
    assert not errors,errors
    browser.close()
print('PASS Peanuts shelf · 512 links, paging, title/ID search, build refresh, play and removal')
