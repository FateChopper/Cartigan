"""Count full index rebuilds for independent artwork batches on 15,000 games."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import os

doc = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    p = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=480,height=418))
    errors = []
    p.on('pageerror', lambda e: errors.append(str(e)))
    p.add_init_script("window.Thor={buzz(){},send(){}}")
    p.goto(doc.as_uri())
    result = p.evaluate("""()=>{
      const games=Array.from({length:15000},(_,i)=>({
        id:'rom-'+i, title:'Fjord '+(7919*i%15000), system:'GBA', uri:'content://private/'+i
      }));
      const start=(session,art)=>{
        receive('profile',JSON.stringify({boot:'Off',tourDone:true,motion:false,music:false,
          folders:{all:{sort:'Title A–Z'}},
          shelfSpecs:{'shelf:art':{name:'Artwork',systems:[],favorite:'any',played:'any',art,text:''}}
        }),session);
        receive('roms',JSON.stringify(games),session);
      };
      const realBuild=Catalog.build, realTimer=setTimeout;
      let builds=0, snapshot, flush;
      Catalog.build=(...args)=>{builds++;return snapshot=realBuild(...args)};
      window.setTimeout=(fn,ms,...args)=>ms===350 ? (flush=fn) : realTimer(fn,ms,...args);
      function commit(){
        const fn=flush;
        flush=undefined;
        fn();
      }
      start(1,'any');
      builds=0;
      const before=performance.now();
      for(let i=0;i<6;i++){
        receive('artSaved','rom-'+i,1);
        commit();
      }
      const elapsedMs=Math.round(performance.now()-before);
      const ordinary=builds;
      const updated=snapshot.groups.find(g=>g.key==='all').titles.filter(t=>t.art).length;
      builds=0;
      receive('metadata',JSON.stringify({id:'rom-5',title:'A new title',source:'Steam'}),1);
      commit();
      const renamed=snapshot.groups.find(g=>g.key==='all').titles[0].title;
      const metadata=builds;
      start(2,'no');
      builds=0;
      receive('artSaved','rom-0',2);
      commit();
      const missing=snapshot.groups.find(g=>g.key==='shelf:art').count;
      return {ordinary,elapsedMs,updated,metadata,renamed,shelf:builds,missing};
    }""")
    print(result)
    assert result['ordinary']==0 and result['updated']==6, result
    assert result['metadata']==1 and result['renamed']=='A new title', result
    assert result['shelf']==1 and result['missing']==14999, result
    assert not errors, errors
    browser.close()
print('PASS artwork-only refresh bypasses title sorting, preserves metadata and smart shelf rebuilds')
