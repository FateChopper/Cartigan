"""Navigate the production ROM folder browser on a fake Android bridge."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

index=Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
profile=dict(tourDone=True,boot='Off',music=False,motion=False,
             metadata={'a':dict(title='Zéphyr',manual=True)})

def game(key,path,title='Snow',system='GBA'):
    return dict(id=key,uri='content://private/'+key,title=title,path=path,system=system)

games=[game('a','Arcade/Europe/Snow (EU).gba'),game('b','Arcade/Asia/Snow (JP).gba'),
       game('c','Arcade 2/Europe/Snow (EU).gba'),game('d','<b>home</b>/Mountains.nds','Mountains','NDS'),
       game('e','content://private/data.gba','Older index'),game('f','../hidden/title.gba','Root game')]
games.extend(game('n'+str(i),'Games/No '+str(i)+'.gba','Game '+str(i)) for i in range(1,1002))
with sync_playwright() as api:
    browser=api.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=424,height=369))
    page.set_default_timeout(3500)
    errors=[]
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script("""window.log=[];window.Thor={buzz(){},send(type,json){log.push([type,JSON.parse(json)]);}}""")
    page.goto(index.as_uri(),timeout=30000)
    sheet=page.locator('#sheet')
    current=sheet.locator('button.current')
    header=sheet.locator('h2')

    def send(event,data):
        page.evaluate("([k,d])=>receive(k,JSON.stringify(d))",[event,data])

    def pad(*keys):
        page.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def choose(name):
        sheet.locator('button span').get_by_text(name,exact=True).first.click()

    def submit(value):
        sheet.locator('input').fill(value)
        pad('start')

    send('profile',profile)
    send('roms',games)
    send('apps',[dict(title='Snow',id='other.app',uri='other.app',system='Android')])
    page.evaluate("log.length=0")
    pad('start')
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Game library')
    choose('Browse ROM folders')
    expect(header).to_have_text('ROM folders')
    expect(sheet.locator('output')).to_have_text(str(len(games)))
    expect(sheet).not_to_contain_text('private')
    expect(sheet).not_to_contain_text('hidden')
    expect(sheet).to_contain_text('<b>home')
    choose('Games')
    expect(current).to_contain_text('Game 1')
    expect(sheet).to_contain_text('1 / 84')
    assert sheet.locator('button').count()<=17
    for w,h in [(280,240),(424,369),(800,480)]:
        page.set_viewport_size(dict(width=w,height=h))
        if os.getenv('ROM_QA'):page.screenshot(path=f'/tmp/rom{w}.png')
        assert page.evaluate("""()=>{
          const section=document.querySelector('.rom-browser'),frame=section.getBoundingClientRect();
          return section.scrollHeight<=section.clientHeight+1&&[...section.querySelectorAll('button')].every(b=>{
            const r=b.getBoundingClientRect();
            return r.width>=40&&r.height>=40&&r.left>=frame.left&&r.right<=frame.right;
          });
        }""")
    pad('r')
    expect(current).to_contain_text('Game 13')
    pad('down')
    expect(current.locator('span')).to_have_text('Game 14')
    send('roms',[game('n0','Games/No 0.gba','Game 0'),*games])
    expect(current.locator('span')).to_have_text('Game 14')
    send('roms',games)
    expect(current.locator('span')).to_have_text('Game 14')
    choose('2 / 84')
    submit('84')
    expect(current).to_contain_text('Game 997')
    pad('r')
    expect(sheet).to_contain_text('1 / 84')
    pad('b')
    expect(current).to_contain_text('Games')
    choose('Arcade')
    pad('x')
    submit('EU snow')
    expect(sheet.locator('output')).to_have_text('1')
    expect(current).to_contain_text('Zéphyr')
    expect(current).to_contain_text('Europe/Snow (EU).gba')
    pad('b','x')
    submit('zephyr')
    expect(current).to_contain_text('Zéphyr')
    pad('b')
    choose('Europe')
    expect(current).to_contain_text('Snow (EU).gba')
    assert not page.evaluate("log.some(x=>['save','roms','scan','profile','launch'].includes(x[0]))")
    assert not page.evaluate("JSON.stringify(log).includes('EU snow')")
    pad('a')
    expect(page.locator('.ld-slot.chosen')).to_have_attribute('aria-label','Zéphyr')
    pad('y')
    choose('Show in ROM folder')
    expect(header).to_have_text('Arcade/Europe')
    expect(current).to_contain_text('Zéphyr')
    page.evaluate("window.old=document.querySelector('.rom-browser button.current')")
    send('roms',[game('new','Other/Boat.gba','Boat')])
    expect(header).to_have_text('ROM folders')
    page.evaluate("old.click()")
    expect(header).to_have_text('ROM folders')
    choose('Other')
    pad('x')
    send('roms',[])
    submit('Boat')
    expect(sheet).to_contain_text('No scanned games')
    send('roms',games)
    choose('Games')
    page.evaluate("window.old=document.querySelector('.rom-browser button.current')")
    send('profile',dict(tourDone=True,boot='Off',music=False))
    page.evaluate('old.click()')
    expect(sheet).to_be_hidden()
    assert not page.evaluate("log.some(x=>['roms','scan','profile','launch'].includes(x[0]))")
    assert not errors,errors
    browser.close()
print('PASS ROM browser · nested paths, scoped search, mixed formats, paging, game focus, rescan and profile replacement')
