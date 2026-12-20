"""Exercise the actual file picker, replacement, cancel and URL lifetime without network."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright,expect
import base64
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,viewport=dict(width=900,height=1060))
    page.set_default_timeout(6000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on('request',lambda r:errors.append(r.url) if r.url.startswith(('https:','http:')) else None)
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',tourDone:true,music:false,motion:false,sfx:false}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid=page.frame(name='cartigan-preview')
    grid.locator('.ld-folder.chosen').first.click()
    grid.locator('.ld-slot.chosen').first.wait_for()
    grid.evaluate("""()=>{
        window.blobs=[]; window.released=[];
        const make=URL.createObjectURL.bind(URL), release=URL.revokeObjectURL.bind(URL);
        URL.createObjectURL=file=>{const u=make(file);blobs.push(u);return u;};
        URL.revokeObjectURL=u=>{released.push(u);release(u);};
        act('details');
    }""")
    def choose(label):
        grid.locator('#sheet button').get_by_text(label,exact=True).first.click()
    def upload(color):
        png=grid.evaluate("""c=>{
            const canvas=document.createElement('canvas'),ctx=canvas.getContext('2d');
            canvas.width=118;canvas.height=144;
            ctx.fillStyle=c; ctx.fillRect(0,0,118,144);
            return canvas.toDataURL().split(',')[1];
        }""",color)
        with page.expect_file_chooser() as fc:
            choose('Choose a cover from device')
        fc.value.set_files(dict(name='cover.png',mimeType='image/png',buffer=base64.b64decode(png)))
        expect(grid.locator('.cover-pair img')).to_have_count(2)
        expect(grid.locator('#sheet button.current')).to_have_text('Cancel')
        assert grid.evaluate("""()=>[...document.querySelectorAll('.cover-pair img')].every(
          img=>img.clientWidth>0 && img.clientHeight>0)""")
    choose('Choose artwork')
    upload('#16896c')
    grid.evaluate("receive('input','a')")
    assert grid.evaluate("released[0]===blobs[0]")
    upload('#17759a')
    choose('Use cover')
    assert grid.evaluate("!released.includes(blobs[1])")
    upload('#934387')
    assert grid.evaluate("document.querySelector('.cover-pair img').src===blobs[1]")
    choose('Use cover')
    assert grid.evaluate("released.includes(blobs[1])&&!released.includes(blobs[2])")
    upload('#165492')
    grid.evaluate("receive('input','b')")
    assert grid.evaluate("released.includes(blobs[3])&&!released.includes(blobs[2])")
    assert not errors,errors
    browser.close()
print('PASS local comparison, Cancel-first, new cover, superseded image cleanup, B dismissal and no network')
