"""Measure the scrape menu and verify all touch and pad targets without a network."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
if (root / 'Cartigan/app').is_dir():
    root = root / 'Cartigan'
source = root / 'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    errors = []
    for w,h in [(320,279),(480,418),(960,540)]:
        for theme in ('Mint Waves','Night Glass'):
            page = browser.new_page(viewport=dict(width=w,height=h),offline=True,reduced_motion='reduce')
            page.on('pageerror',lambda e:errors.append(str(e)))
            page.add_init_script('window.Thor={buzz(){},send(){}}')
            page.goto(source.as_uri())
            page.evaluate("""theme=>{
                receive("profile",JSON.stringify({theme,boot:"Off",tourDone:true,motion:false,music:false}));
                receive("dual","true");
                const games=Array.from({length:1205},(_,i)=>({
                    title:"Dawn "+i,system:i%2?"GBA":"NDS",uri:"content://private/"+i,
                    id:"rom-"+i,path:"path"+i,hasArt:i<530
                }));
                receive("roms",JSON.stringify(games));
                receive("input","start");
            }""",theme)
            page.locator('.settings-header nav').get_by_text('Games',exact=True).click()
            page.locator('#sheet button').get_by_text('Scrape',exact=True).first.click()
            page.locator('.scrape-meter').wait_for()
            result = page.evaluate("""()=>{
                const s=document.querySelector('#sheet section'), rect=s.getBoundingClientRect();
                const buttons=[...s.querySelectorAll('button')];
                const visible=b=>{
                    const r=b.getBoundingClientRect();
                    return r.bottom<=rect.bottom+1&&r.top>=rect.top-1&&r.height>=48&&
                        b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
                };
                const initial=buttons.filter(visible).map(b=>b.querySelector('span').textContent);
                const moves=[];
                for(let i=0;i<buttons.length;i++){
                    const b=s.querySelector('button.current');
                    if(!b||!visible(b)||document.activeElement!==b)throw Error('Lost focus on move '+i);
                    moves.push(buttons.indexOf(b));
                    receive('input',i%2===0?'right':'down');
                }
                return {initial, moves, count:buttons.length, overflow:s.scrollWidth-s.clientWidth};
            }""")
            assert set(result['initial']) >= {'Entire library','By system','One game','Missing covers'}, result
            if h >= 279:
                assert len(result['initial']) == result['count'], result
            assert result['moves']==[0,1,3,2,4,5,7,6] and result['overflow']==0 and len(set(result['moves']))==result['count'], result
            print(w,h,theme,len(result['initial']),'visible,',result['count'],'reachable')
            page.close()
    browser.close()
    assert not errors,errors
