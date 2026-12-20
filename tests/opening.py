"""Browser-only checks of coordinated startup, skip, accessibility and four media sections."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright
url=Path(sys.argv[1]).resolve().as_uri() if len(sys.argv)>1 else (Path(__file__).resolve().parents[1]/'Cartigan-R8-Dual.html').as_uri()
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(viewport=dict(width=864,height=1080))
    page.set_default_timeout(4000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    for boot,swapped,eco,reduced in [('Bloom',False,False,False),('First Light',True,False,False),('Shuffle',False,False,False),('Off',False,False,False),('Bloom',False,True,False),('Bloom',False,False,True)]:
        page.emulate_media(reduced_motion='reduce' if reduced else 'no-preference')
        page.goto(url)
        page.frame(name='cartigan-preview').evaluate("""cfg=>localStorage.setItem('thorbit-r3',JSON.stringify(cfg))""",dict(boot=boot,swapped=swapped,eco=eco,tourDone=True))
        page.reload()
        grid,stage=(page.frame(name='cartigan-'+n) for n in ['preview','stage'])
        stage.wait_for_selector('.folio')
        if boot!='Off' and not eco and not reduced:
            stamps=[frame.locator('[data-opening]').get_attribute('data-opening') for frame in [grid,stage]]
            assert stamps[0] and stamps[0]==stamps[1],stamps
            top,bottom=(grid,stage) if swapped else (stage,grid)
            assert top.locator('[data-opening] .word').text_content()=='CARTIGAN'
            assert bottom.locator('[data-opening] .word,[data-opening] image').count()==0
            assert bottom.locator('[data-opening]').get_attribute('data-role')=='lower'
            if boot=='Bloom' and os.environ.get('CAPTURE'):
                page.wait_for_timeout(890)
                page.screenshot(path='../boot.png')
            if boot!='Bloom':grid.evaluate("receive('input','a')")
        for frame in (grid,stage):
            frame.wait_for_selector('[data-opening]',state='detached',timeout=2300 if boot=='Bloom' and not eco and not reduced else 550)
        assert page.locator('#frame.swap').count()==int(swapped)
        print(boot,swapped,eco,reduced,'OK',flush=True)
    if os.environ.get('CAPTURE'):page.screenshot(path='../home.png')
    grid.evaluate("receive('input','quick')")
    grid.locator('.cq-banks').get_by_text('Library',exact=True).click()
    grid.get_by_text('Media lounge',exact=True).click()
    for label in ['Photos','Gallery','Music','Videos']:
        grid.get_by_text(label,exact=True).click()
        d=grid.locator('dialog.duo')
        d.wait_for()
        assert d.get_attribute('aria-label').startswith(label.rstrip('s') if label=='Videos' else label)
        d.get_by_text('Close',exact=True).click()
        d.wait_for(state='detached')
    assert not errors,errors
    print('All four media sections opened and returned')
    browser.close()
