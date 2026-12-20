"""Exercise the paired lower display's defaults in the real Android script path."""
import os
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright


CHECK = """() => {
    const grid = () => document.querySelector('#home .ld-grid');
    const tap = k => receive('input',k);
    const check = (ok, message) => { if(!ok) throw Error(message) };
    function expectGrid(type, cols, rows, count, index){
        const list = grid();
        const tiles = [...list.querySelectorAll(type)];
        const name = type+' '+cols+'×'+rows+' at '+index;
        check(+list.dataset.cols===cols && +list.dataset.rows===rows, name+' dimensions');
        check(tiles.length===count, name+' rendered '+tiles.length);
        const active = list.querySelectorAll('.chosen');
        check(active.length===1 && +active[0].dataset.index===index, name+' selected '+active[0]?.dataset.index);
        check(active[0].getAttribute('aria-pressed')==='true',name+' spoken selection');
        const first = tiles[0].getBoundingClientRect();
        const col = tiles[1].getBoundingClientRect();
        const row = tiles[cols].getBoundingClientRect();
        check(col.left>=first.right-1 && row.top>=first.bottom-1, name+' overlapping cells');
        for(const tile of tiles){
            const box=tile.getBoundingClientRect();
            const x=box.left+box.width/2, y=box.top+box.height/2;
            check(box.width>=36 && box.height>=36 && tile.contains(document.elementFromPoint(x,y)),
                name+' inaccessible '+tile.dataset.index);
        }
    }
    const folders = '.ld-folder', games = '.ld-slot';
    check(document.documentElement.dataset.screen==='lower','wrong display');
    expectGrid(folders,4,3,12,0);
    tap('down'); tap('down');
    expectGrid(folders,4,3,12,8);
    tap('up'); tap('up'); tap('a');
    expectGrid(games,4,3,12,0);
    tap('right'); tap('down'); tap('down');
    expectGrid(games,4,3,12,9);
    tap('down');
    expectGrid(games,4,3,7,13);
    tap('l');
    expectGrid(games,4,3,12,1);
    tap('r');
    expectGrid(games,4,3,7,13);
    tap('b');
    expectGrid(folders,4,3,12,0);
    // Explicit older settings still take precedence independently in each grid.
    const p = {handFoldersCols:3, handFoldersRows:2, handGamesCols:5, handGamesRows:2};
    load(p);
    expectGrid(folders,3,2,6,0);
    tap('a');
    expectGrid(games,5,2,10,0);
    tap('down'); tap('r');
    expectGrid(games,5,2,9,15);
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for width, height in [(480,418), (1240,1080)]:
        page = browser.new_page(viewport=dict(width=width,height=height),
                                offline=True,reduced_motion='reduce')
        errors = []
        page.on('pageerror',lambda e: errors.append(str(e)))
        page.add_init_script("window.Thor={send(){},buzz(){}}")
        page.goto(Path(sys.argv[1]).resolve().as_uri())
        page.evaluate("""()=>{
            const library=Array.from({length:19},(_,i)=>({
                title:'Game '+i,id:'rom-'+i,system:'System '+(i%10),uri:'example:'+i
            }));
            window.load = layout => {
                receive('profile',JSON.stringify({layout,tourDone:true,boot:'Off',music:false,motion:false}));
                receive('dual','true');
                receive('roms',JSON.stringify(library));
            };
            load({});
        }""")
        page.locator('.ld-dual .ld-grid').wait_for(timeout=5000)
        page.evaluate("""()=>{
            receive('roms','[]');
        }""")
        page.locator('.connect-library').click(timeout=3000)
        page.locator('#sheet').get_by_text('Choose ROM folder',exact=True).wait_for(timeout=2500)
        page.evaluate("receive('input','b');receive('input','b');load({})")
        assert page.locator('.connect-library').count()==0
        page.evaluate(CHECK)
        assert not errors, errors
        page.close()
        print('PASS',width,height,'lower folders and cartridges, partial pages, saved layouts')
    browser.close()
