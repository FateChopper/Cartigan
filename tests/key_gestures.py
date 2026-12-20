from pathlib import Path
from playwright.sync_api import sync_playwright
import os,sys

with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.getenv("CHROME"))
    for file in sys.argv[1:]:
        p=b.new_page(offline=True,viewport={"width":980,"height":1040})
        p.add_init_script("localStorage.setItem('thorbit-r3',JSON.stringify({boot:'Off',tourDone:true,music:false}))")
        p.goto(Path(file).resolve().as_uri())
        g=p.frame(name='cartigan-preview') or p.main_frame
        g.locator('.ld-folder.chosen').first.wait_for(timeout=4200)
        g.evaluate("receive('input','select')")
        f=g.locator('.tk-entry input')
        f.fill('abc🙂')
        def move(key):
            box=g.locator(f'[data-key="{key}"]').bounding_box()
            x,y=box['x']+box['width']/2,box['y']+box['height']/2
            p.mouse.move(x,y)
            return x,y,max(9,box['width']*.095)
        x,y,step=move('space')
        p.mouse.down()
        p.mouse.move(x-step*1.5,y)
        p.mouse.up()
        assert f.input_value()=='abc🙂' and f.evaluate('el=>el.selectionStart')==3
        g.evaluate("receive('input','y')")
        assert f.input_value()=='abc 🙂'
        f.fill('abcdefgh')
        move('delete')
        p.mouse.down()
        p.wait_for_function("()=>true")
        p.wait_for_timeout(575)
        p.mouse.up()
        v=f.input_value()
        assert len(v)<7
        p.wait_for_timeout(220)
        assert f.input_value()==v
        g.evaluate("receive('input','b');receive('input','select')")
        assert f.input_value()==''
        p.close()
        print('PASS',file,'space drag, Unicode caret, deletion repeat, release, editor isolation')
    b.close()
