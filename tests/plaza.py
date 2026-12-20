"""Verify C5 profile migration, local rendering, preserved choices and physical layouts."""
from playwright.sync_api import sync_playwright
from pathlib import Path
import os

with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=b.new_page(viewport={'width':920,'height':1090},offline=True, reduced_motion='reduce')
    page.set_default_timeout(6000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.goto(Path('Cartigan-R8-Dual.html').resolve().as_uri())
    for wallpaper,theme,swap,expected in [
        ('Skygarden','Cosmos',True,'Pearl Plaza'),('Skygarden','Pearl Mint',False,'Pearl Plaza'),
        ('Auto','Pearl Mint',True,'Pearl Plaza'), ('Plain','Pearl Mint',False,'Plain'),
        ('Twilight Lake','Dusk',False,'Twilight Lake')]:
        page.evaluate('(p)=>localStorage.setItem("thorbit-r3",JSON.stringify(p))',dict(theme=theme,wallpaper=wallpaper,swapped=swap,boot='Off',tourDone=True))
        page.reload()
        grid=page.frame(name='cartigan-preview')
        grid.wait_for_selector('.ld-tray')
        stage=page.frame(name='cartigan-stage')
        for f,lower in [(grid,not swap),(stage,swap)]:
            f.wait_for_function('w=>document.documentElement.dataset.wallpaper===w',arg=expected)
            if expected=='Pearl Plaza':
                assert f.locator('#tb-sky svg').get_attribute('viewBox')==('0 0 1240 1080' if lower else '0 0 1920 1080')
                assert f.locator('#pl-dots').count()==1
                assert f.locator('#tb-sky img').count()==0
        print(wallpaper,theme,swap,'=>',expected,'OK')
    assert not errors,errors
    b.close()
