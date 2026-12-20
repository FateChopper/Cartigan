"""Exercise paired grid navigation with a changing widget in the real Home UI."""
import os
from pathlib import Path
import sys

from playwright.sync_api import sync_playwright


assets = Path(__file__).resolve().parents[1] / 'app/src/main/assets'
home = Path(sys.argv[1]) if len(sys.argv) > 1 else assets / 'index.html'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', timezone_id='UTC',
                            viewport={'width': 820, 'height': 540})
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.clock.set_fixed_time('2025-01-01T12:00:00Z')
    page.add_init_script("""window.Thor={
      send(cmd,body){
        if(cmd==='scene'){window.rawScene=body;window.scene=JSON.parse(body)}
        if(cmd==='card')window.onCard?.(body);
      },buzz(){}
    }""")
    page.goto(home.resolve().as_uri())
    page.evaluate("""()=>{
      const profile={tourDone:true,boot:'Off',eco:true,music:false,signature:'<img src=x>',
        widgets:['Clock','Battery','Day of year','Nameplate','Count','Library','Soundtrack','Last played'],
        layout:{handGamesCols:6,handGamesRows:5}};
      const games=Array.from({length:64},(_,i)=>({
        id:'rom'+i,title:'Game '+String(i).padStart(3,'0'),
        system:['3DS','NDS','PS2','GBA'][i%4],uri:'example:'+i
      }));
      receive('profile',JSON.stringify(profile));
      receive('dual','true');
      receive('roms',JSON.stringify(games));
      window.key=k=>receive('input',k);
      const create=document.createElement.bind(document);
      window.parses=0;
      document.createElement=(tag,...args)=>{
        if(tag==='template')parses++;
        return create(tag,...args);
      };
    }""")
    page.locator('.ld-dual .ld-grid').wait_for(timeout=5000)
    status = page.locator('.ld-status > span')
    counts = []
    for day, grid in [(1, 'folders'), (2, 'games')]:
        if grid == 'games':
            page.evaluate("key('a')")
        count = page.evaluate("scene.total + (scene.folder ? ' folders' : ' titles')")
        assert status.all_text_contents() == [f'Day {day}', '<img src=x>', count, '64 games', 'Music off']
        page.clock.set_fixed_time(f'2025-01-0{day+1}T12:00:00Z')
        result = page.evaluate("""()=>{
          const row=document.querySelector('.ld-status'), fields=[...row.children];
          const grid=document.querySelector('.ld-grid'), tiles=[...grid.children];
          const first=parses;
          key('right');
          const chosen=grid.querySelector('.chosen');
          if(chosen!==tiles[1] || chosen.getAttribute('aria-pressed')!=='true' ||
             document.querySelector('.ld-sr').textContent!==scene.title)throw Error('Lost focus');
          const observer=new MutationObserver(()=>{});
          observer.observe(row,{subtree:true,childList:true,characterData:true,attributes:true});
          for(let i=0;i<40;i++){key('left');key('right')}
          const writes=observer.takeRecords().length;
          observer.disconnect();
          if(tiles.some((node,i)=>node!==grid.children[i]||!node.isConnected) ||
             fields.some((node,i)=>node!==row.children[i]||!node.isConnected))
            throw Error('Replaced a grid tile or widget');
          key('left');
          return {parses:parses-first,writes};
        }""")
        counts.append(result)
        assert status.all_text_contents() == [f'Day {day+1}', '<img src=x>', count, '64 games', 'Music off']
        assert page.locator('.ld-status img').count() == 0
    # The delayed card and its immediate scene must serialize identically.
    assert page.evaluate("""async()=>{
      const before=parses;
      const card=await new Promise((resolve,reject)=>{
        const timeout=setTimeout(()=>reject(new Error('Missing card')),2500);
        window.onCard=body=>{clearTimeout(timeout);resolve(body)};
        key('r');
      });
      return card===rawScene && parses>before &&
        document.querySelector('.ld-slot.chosen').dataset.index==='30';
    }""")
    page.set_viewport_size({'width': 625, 'height': 540})
    page.evaluate("key('right')")
    assert status.all_text_contents() == ['Day 3', '<img src=x>', '64 titles']
    page.set_viewport_size({'width': 820, 'height': 540})
    page.evaluate("""receive('roms',JSON.stringify([
      {id:'rom0',title:'New title',system:'GBA',uri:'example:0'},
      {id:'rom1',title:'Another title',system:'GBA',uri:'example:1'}
    ]))""")
    assert status.all_text_contents() == ['Day 3', '<img src=x>', '2 titles', '2 games', 'Music off']
    assert not errors, errors
    assert all(not record['parses'] and not record['writes'] for record in counts), counts
    browser.close()
    print('PASS 164 paired moves, no grid parses or unchanged widget writes, day rollover, paging and rescan')
