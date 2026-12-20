"""Guard against Android WebView drawing a pale stroke over the upper text."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True, viewport=dict(width=920,height=1100), reduced_motion='reduce')
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',tourDone:true,motion:false,music:false}));""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    frame=page.frame(name='cartigan-stage')
    frame.wait_for_selector('.folio')
    for name in frame.evaluate('Themes.names'):
        result=frame.evaluate("""async theme=>{
          showHero({theme,title:'All games',system:'148 titles',folder:true,spin:false,
            battery:80, widgets:['Date','Battery','Clock'],glance:'Folder 1 / 12'});
          await document.fonts.ready;
          const labels=document.querySelectorAll('#day,#charge,#now,#name,#subtitle,#glance');
          return [...labels].map(el=>{
            el.style.paintOrder='normal';
            const s=getComputedStyle(el);
            return [el.id,s.opacity,s.webkitTextFillColor,s.webkitTextStrokeWidth,
                    getComputedStyle(el.parentElement).opacity,el.hidden];
          });
        }""",name)
        assert len(result)==6
        for label,opacity,color,width,parent,hidden in result:
            assert opacity==parent=='1' and not hidden and width=='0px',(name,label,width)
            assert color in ('rgb(10, 34, 40)','rgb(255, 255, 255)'),(name,label,color)
            if name=='Moonlit Glass':
                assert color=='rgb(255, 255, 255)',(name,label,color)
    for theme,wall,ink in [('Pocket Glass','Moonlit Glass','rgb(255, 255, 255)'),
                           ('Moonlit Glass','Pocket Glass','rgb(10, 34, 40)')]:
        frame.evaluate('([theme,wallpaper])=>showHero({theme,wallpaper,title:"All games",folder:true,spin:false})',[theme,wall])
        assert frame.locator('#name').evaluate('node=>getComputedStyle(node).color')==ink
    for name in ['Mint Waves','Night Glass','Opal Tide','Pocket Glass','Moonlit Glass']:
        frame.evaluate("theme=>showHero({theme,title:'All games',system:'148 titles',folder:true,spin:false})",name)
        plaque=frame.locator('.plaque')
        old=plaque.screenshot()
        frame.evaluate("document.querySelectorAll('.plaque>*').forEach(t=>t.style.paintOrder='stroke fill')")
        assert plaque.screenshot()==old,name
    browser.close()
    print('PASS solid text in 31 themes and identical title pixels with both WebView paint orders')
