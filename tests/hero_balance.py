"""Check optional status widgets and the long-title budget on the actual dual export."""
from pathlib import Path
import os
import sys

from playwright.sync_api import sync_playwright


CHECK = """async ([width,height])=>{
    await document.fonts.ready;
    const node=id=>document.getElementById(id);
    const box=id=>node(id).getBoundingClientRect();
    const issues=[];
    if(innerWidth!==width || innerHeight!==height) return ['wrong fixture size',innerWidth,innerHeight];
    for(const theme of ['Mint Waves','Night Glass']){
        for(let mask=0;mask<8;mask++){
            const widgets=['Date','Clock','Battery'].filter((_,i)=>mask&(1<<i));
            showHero({
                title:'Chronicles of the Lighthouse Keepers and the Miracle of Midnight Harbour',
                id:'hero-balance',system:'PlayStation 2',theme,spin:false,
                swapped:width/height<1.5,battery:100,glance:'Folder 120 / 314',widgets
            });
            const badge=box('glance');
            const check=(condition,reason)=>{if(!condition)issues.push([theme,widgets,reason]);};
            check(Math.abs(badge.x+badge.width/2-width/2)<1,'badge not centred');
            const visible=['day','glance','now','charge'].filter(id=>!node(id).hidden);
            let edge=0;
            for(const id of visible){
                const r=box(id);
                check(r.width>0 && r.left>=edge && r.right<=width,id+' overlap');
                edge=r.right;
            }
            check(box('name').top>=box('object').bottom,'title under model');
            check(box('name').bottom<=box('subtitle').top,'title over subtitle');
            check(box('subtitle').bottom<height*.99,'subtitle too close to edge');
            check(getComputedStyle(node('day'),'::before').webkitMaskImage!=='none','missing mark');
        }
    }
    showHero({spin:false,labels:false,widgets:[]});
    if(box('name').width || document.querySelector('.sys').offsetWidth)issues.push('hidden HUD');
    return issues;
}"""

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True, reduced_motion='reduce')
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',tourDone:true,motion:false,music:false}));""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    stage=page.frame(name='cartigan-stage')
    stage.wait_for_selector('.folio')
    for size in [(1920,1080),(1240,1080),(640,360),(320,180)]:
        page.locator('#stage').evaluate("""(el,[width,height])=>{
            el.style.setProperty('width',width+'px','important');
            el.style.setProperty('height',height+'px','important');
        }""",size)
        issues=stage.evaluate(CHECK,size)
        assert not issues,(size,issues)
    browser.close()
    print('PASS stage alignment at 4 sizes with 8 widget layouts in both light and dark')
