"""Test local HTML reloads without preloading any storage on navigation."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright,expect
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ['CHROME'])
    for dual,path in enumerate(sys.argv[1:3]):
        page=b.new_page(offline=True,viewport=dict(width=960,height=1080),reduced_motion='reduce')
        errors=[]
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.set_default_timeout(6500)
        page.goto(Path(path).resolve().as_uri())
        def frame():return page.frame(name='cartigan-preview') if dual else page.main_frame
        def key(k):frame().evaluate("key=>receive('input',key)",k)
        frame().evaluate("receive('profile',JSON.stringify({tourDone:true,boot:'Off',music:false,motion:false,recent:['demo1','demo2']}))")
        for n in range(16):
            key('hub')
            key('x');key('right');key('a');key('start')
            first='find' if n%2 else 'shelf'
            assert frame().evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).hubTiles[0]")==first
            if n%2==1:
                # Inject a missing local profile to exercise file-only restore.
                frame().evaluate("localStorage.removeItem('thorbit-r3')")
            page.reload()
            frame().locator('.ld-folder.chosen').first.wait_for()
            key('hub')
            expect(frame().locator('[data-tool]').first).to_have_attribute('data-tool',first)
            key('b')
        assert not errors, errors
        print('PASS','dual' if dual else 'single','16 offline reloads, including 8 simulated missing local profiles')
        page.close()
    b.close()
