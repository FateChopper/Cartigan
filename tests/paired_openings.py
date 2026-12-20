"""Review sampled frames of each Cartigan startup on both paired arrangements.
Usage: CHROME=... python tests/paired_openings.py Cartigan-R8-Dual.html outputdir
The captured timeline is sampled from Web Animations, not a device benchmark.
"""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright
url=Path(sys.argv[1]).resolve().as_uri()
out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(viewport={'width':700,'height':886},device_scale_factor=1)
    page.set_default_timeout(3000)
    errors=[]
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.goto(url)
    frame=lambda role:page.frame(name='cartigan-'+role)
    grid=frame('preview')
    variants=grid.evaluate("Motion.boots.slice(0,-2)")
    assert len(set(variants))==len(variants)==22
    assert variants[-8:]==['Cloudlift','Prism','Tidepool','Daytrip','Night train','Twin light','Sea glass','First click']
    for swapped in (False,True):
        for number,name in enumerate(variants):
            frame('preview').evaluate("cfg=>localStorage.setItem('thorbit-r3',JSON.stringify(cfg))",dict(boot=name,swapped=swapped,tourDone=True,music=False))
            page.reload()
            grid,stage=frame('preview'),frame('stage')
            top,bottom=(grid,stage) if swapped else (stage,grid)
            for screen in (top,bottom):
                screen.wait_for_selector('[data-opening]',state='attached')
            assert top.locator('[data-opening] .word').text_content()=='CARTIGAN'
            assert top.locator('[data-opening] image').count()==1
            assert bottom.locator('[data-opening] .word,[data-opening] image').count()==0
            assert top.locator('[data-opening]').get_attribute('data-opening')==bottom.locator('[data-opening]').get_attribute('data-opening')
            assert page.locator('#frame.swap').count()==int(swapped)
            page.evaluate("""()=>{window.clocks=Array.from(document.querySelectorAll('iframe'),f=>{
                const panel=f.contentDocument.querySelector('[data-opening]');
                const animations=panel.getAnimations({subtree:true});
                animations.forEach(a=>a.pause());
                return animations;
            })}""")
            prefix=f"{int(swapped)}-{number:02d}"
            for n,ms in enumerate((40,280,500,780,1040,1230,1390,1550,1710)):
                page.evaluate("""ms=>{for(const a of clocks.flat())a.currentTime=ms}""",ms)
                page.screenshot(path=str(out/f'{prefix}-{n}.jpg'),quality=82)
            grid.evaluate("receive('input','a')")
            for screen in (top,bottom):
                screen.wait_for_selector('[data-opening]',state='detached')
            page.screenshot(path=str(out/f'{prefix}-9.jpg'),quality=82)
            assert not errors,errors
            print(prefix,name,'OK',flush=True)
    # Simulate a companion that arrives midway through the existing opening.
    stage.evaluate("""()=>{Motion.boot('Bloom',Date.now()-900,'upper')}""")
    phase=stage.evaluate("document.querySelector('[data-opening]').getAnimations()[0].currentTime")
    assert 890<=phase<1450,phase
    stage.wait_for_selector('[data-opening]',state='detached',timeout=1300)
    assert stage.evaluate("""async()=>{await Motion.boot('Bloom',Date.now()-2500,'upper');return !document.querySelector('[data-opening]')}""")
    print('Late attachment in phase, expired sequence ignored')
    browser.close()
