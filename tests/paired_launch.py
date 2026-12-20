"""Check dual preview spin continuity, selection and hinge clipping in Chromium."""
import os
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(viewport={'width':864,'height':1080})
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    page.evaluate("""localStorage.setItem("thorbit-r3",JSON.stringify({theme:"Pearl Mint",wallpaper:"Pearl Plaza",boot:"Off",tourDone:true}))""")
    page.reload()
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    stage.wait_for_selector('.folio')
    grid.evaluate("receive('input','a')")
    stage.wait_for_selector('.ld-model .ld-cover img')
    stage.evaluate("""() => {
        window.mesh=document.querySelector('.ld-model');
        window.spin=mesh.getAnimations()[0];
        window.cover=mesh.querySelector('.ld-cover img').src;
    }""")
    for swapped in [False, True]:
        if swapped:
            page.locator('#swap').click()
            stage.wait_for_selector('[data-screen=lower]')
        for key in ('right','left','right','left','right'):
            grid.evaluate("key=>receive('input',key)",key)
            stage.wait_for_function("mesh.querySelector('.ld-cover img')?.src!==cover")
            assert stage.evaluate("""() => {
                cover=mesh.querySelector('.ld-cover img').src;
                return mesh.isConnected && mesh.getAnimations()[0]===spin &&
                  mesh.querySelector('.ld-cover img').naturalWidth>0;
            }""")
        # A paused Web Animation does not pause the library's 2600ms
        # safety timeout. Take at most two samples per real handoff and
        # assert the actual preview outcome before starting the next one.
        for sample in [(0,175),(350,500),(620,700),(780,925),(1050,1099)]:
            grid.locator('#toast').wait_for(state='hidden')
            stage.evaluate("spin.currentTime=3850")
            if swapped:
                grid.evaluate("receive('input','a')")
            else:
                stage.locator('#object').click()
            stage.wait_for_selector('[data-insertion="travel"]')
            assert stage.evaluate("""() => {
                const a=window.anims=document.getAnimations().filter(a=>a.effect.getTiming().duration===1100);
                a.forEach(el=>el.pause());
                return a.length>0;
            }""")
            for t in sample:
                stage.evaluate("t=>anims.forEach(a=>a.currentTime=t)",t)
                assert stage.evaluate("document.querySelector('.showcase').dataset.insertion==='travel'")
                # Inspect the hinge directly. Saving a full PNG on a busy runner
                # can outlast the app's real 2.6 s handoff deadline.
                lip, beam = stage.evaluate("""() => {
                    const lip=document.querySelector('.slot-lip');
                    return [lip,lip.firstElementChild].map(el=>Number(getComputedStyle(el).opacity));
                }""")
                if t >= 500:
                    assert lip > .98, (swapped,t,lip)
                if t >= 1050:
                    assert beam > .6, (swapped,t,beam)
                if os.environ.get('CARTIGAN_CAPTURE_FRAMES')=='1':
                    page.screenshot(path=f'evidence/paired/{int(swapped)}-{t:04}.jpg', quality=95)
                assert stage.evaluate("document.querySelector('.showcase').dataset.insertion==='travel'")
            stage.evaluate("anims.forEach(a=>a.play())")
            grid.locator('#toast').wait_for(state='visible')
            result=grid.locator('#toast').inner_text()
            assert 'Preview only' in result and 'interrupted' not in result, result
            stage.wait_for_selector('[data-insertion]',state='detached')
            print('PASS paired frames',swapped,sample,result,flush=True)
    assert not errors,errors
    browser.close()
