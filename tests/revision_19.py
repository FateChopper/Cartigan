"""Readability profiles, real library controls and imported data, offline."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as driver:
    browser=driver.chromium.launch(executable_path=os.environ['CHROME'])
    page=browser.new_page(viewport={'width':1040,'height':700},offline=True,reduced_motion='reduce')
    page.set_default_timeout(3000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    page.evaluate("""localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',tourDone:true,music:false,displayReading:{hand:{size:-1,strip:'img',ring:42},tv:null}}))""")
    page.reload()
    def key(name): page.evaluate("k=>receive('input',k)",name)
    def openstudio():
        page.evaluate("act('settings')")
        page.locator('#sheet button span',has_text='Display studio').first.click()
        page.wait_for_selector('#sheet .d19')
    def click(label): page.locator('#sheet button span',has_text=label).first.click()
    def attr(field):return page.locator('html').get_attribute('data-read-'+field)
    assert not attr('scale') and not attr('strip')
    openstudio()
    key('down');key('right')
    assert attr('scale')=='1'
    click('Focus outline');click('Title strip');click('Library ends');click('Reduce motion')
    assert attr('ring')=='1' and attr('still')=='1'
    click('Edit profile');click('Reading preset');click('Text size')
    assert attr('scale')=='1'
    key('b');key('b')
    page.wait_for_selector('#home .ld-sr',state='visible')
    before=page.locator('#home .ld-sr').text_content()
    key('left')
    assert page.locator('#home .ld-sr').text_content()==before
    key('right')
    assert page.locator('#home .ld-sr').text_content()!=before
    page.evaluate("""()=>{const val=JSON.parse(localStorage.getItem('thorbit-r3'));val.display='tv';localStorage.setItem('thorbit-r3',JSON.stringify(val))}""")
    page.reload()
    assert attr('scale')=='2' and not attr('still')
    openstudio();click('Restore defaults')
    assert not attr('scale') and not attr('ring')
    page.set_viewport_size({'width':320,'height':240})
    for _ in range(10):
        key('down')
        assert page.evaluate("""()=>{const b=document.activeElement,r=b.getBoundingClientRect();return r.width<=innerWidth&&r.bottom<=innerHeight+1&&r.top>=-1}""")
    assert not errors,errors
    print('Display studio passed on handheld and TV, with isolated resets and navigation')
    browser.close()
