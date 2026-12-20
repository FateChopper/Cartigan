"""Check the direct Peanuts folder with a simulated Android bridge and the Dual preview."""
import os,sys
from pathlib import Path
from playwright.sync_api import expect,sync_playwright

entry=Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
pkg='dev.nxnative.android.peanuts'
game='040074A01BF12000'
system='Peanuts Native'
prefs=dict(boot='Off',tourDone=True,music=False,motion=False,front=['peanut-links','all','system:'+system])
links={game:dict(name='Turquoise Skies',pkg=pkg)}
target='.ld-folder[data-id="peanut-links"]'
build=dict(id=pkg,uri=pkg,system='Android',title=system,peanuts=True,shortcutOnly=True)
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    errors=[]
    page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=640,height=480))
    page.set_default_timeout(4500)
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.log=[];window.Thor={buzz(){},send(cmd,body,session){
      log.push([cmd,JSON.parse(body),session]);
    }};window.last=cmd=>log.filter(([k])=>k===cmd).at(-1)?.[1]""")
    page.goto(entry.as_uri())
    sheet=page.locator('#sheet')
    def choose(name):sheet.locator('button span').get_by_text(name,exact=True).first.click()
    def event(kind,payload,s=1):page.evaluate('([k,d,s])=>receive(k,JSON.stringify(d),s)',[kind,payload,s])
    def pad(*keys):page.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)
    event('profile',prefs)
    event('dual',True)
    event('roms',[dict(title='SD Cart',id='doc',system=system,uri='content://games/document')])
    event('apps',[build])
    tile=page.locator(target)
    expect(tile).to_have_count(0)
    pad('start')
    choose(system)
    expect(sheet).to_contain_text('Peanuts can use both screens.')
    choose('Import Frontend folder')
    token=page.evaluate("last('peanutFolder').value")
    event('peanutFolder',dict(token=token,status='ok',entries=[dict(id=game,**links[game])]))
    expect(sheet).to_contain_text('1 added')
    pad('b')
    choose('Peanuts links on Home')
    assert page.evaluate("last('save').peanutHome===false")
    expect(tile).to_have_count(0)
    choose('Peanuts links on Home')
    assert page.evaluate("last('save').peanutHome===true")
    pad('b','b')
    expect(tile).to_be_visible()
    expect(page.locator('.ld-folder[data-id="all"] .ld-pocket b')).to_have_text('1')
    expect(page.locator('.ld-folder[data-id="system:Peanuts Native"] .ld-pocket b')).to_have_text('1')
    if os.getenv('PEANUT_QA'):page.screenshot(path='links-on-home.png')
    tile.click()
    expect(sheet.locator('h2')).to_have_text('Peanuts links')
    expect(sheet.locator('.linked-cart')).to_have_text('TU')
    assert page.evaluate("!JSON.stringify(last('scene')).includes('Turquoise Skies')&&!JSON.stringify(last('scene')).includes('040074A01BF12000')")
    pad('b')
    expect(sheet).to_be_hidden()
    expect(tile).to_have_attribute('aria-pressed','true')
    pad('a','a')
    expect(sheet).to_contain_text('Play with Peanuts Native')
    page.evaluate("window.stale=document.querySelector('#sheet button.current')")
    event('apps',[])
    page.evaluate('stale.click()')
    expect(sheet).to_contain_text('No build')
    assert not page.evaluate("last('launchPeanut')")
    event('apps',[build])
    pad('a','a')
    request=page.evaluate("last('launchPeanut')")
    assert request==dict(titleId=game,pkg=pkg,dual=True,token=request['token'])
    assert not page.evaluate("log.some(([k])=>['launch','scan','roms','fill'].includes(k))")
    page.evaluate("receive('launchFailed',JSON.stringify([last('launchPeanut').token,'Cancelled']),1)")
    pad('a','a')
    choose('Remove link')
    choose('Remove from profile')
    expect(sheet).to_be_hidden()
    expect(tile).to_have_count(0)
    event('profile',{**prefs,'peanutLinks':links},2)
    tile.click()
    pad('a')
    page.evaluate("window.stale=document.querySelector('#sheet button.current')")
    event('profile',prefs,3)
    page.evaluate("stale.click()")
    expect(tile).to_have_count(0)
    assert page.evaluate("log.filter(([k])=>k==='launchPeanut').length")==1
    page.close()

    page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=920,height=1080))
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_default_timeout(4500)
    page.add_init_script("""if(window===top)localStorage.setItem("thorbit-r3",
      JSON.stringify({boot:"Off",tourDone:true,motion:false,music:false,front:['peanut-links'],
        peanutLinks:{"040074A01BF12000":{name:'Turquoise Skies'}}}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid=page.frame(name='cartigan-preview')
    grid.locator(target).click()
    grid.evaluate("receive('input','a')")
    expect(grid.locator('#sheet')).to_contain_text('Launch on Android')
    grid.evaluate("receive('input','b');receive('input','b')")
    expect(grid.locator('#sheet')).to_be_hidden()
    assert not errors,errors
    browser.close()
print('PASS Peanuts Home folder, direct launch, stale build, count, return, toggle, removal, profile change and Dual')
