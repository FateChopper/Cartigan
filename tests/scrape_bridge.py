"""Offline user-facing scrape controls with a fake, recording-only Android bridge."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

doc = Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROME"))
    page=browser.new_page(viewport={'width':900,'height':780},reduced_motion='reduce')
    page.set_default_timeout(3500)
    errors=[]
    page.on('pageerror',lambda err:errors.append(str(err)))
    page.add_init_script("""window.sent=[]; window.Thor={buzz(){},send(cmd,body){sent.push([cmd,JSON.parse(body)])}}""")
    page.goto(doc.as_uri())
    page.evaluate("""()=>{
        receive('profile', JSON.stringify({boot:'Off',tourDone:true,metadata:{'rom-a':{title:'Keep',manual:true}}}));
        receive('roms',JSON.stringify(['a','b'].map(id=>({id:'rom-'+id,title:'File '+id,system:'NDS',uri:'content://private/'+id,path:'games/'+id+'.nds',hasArt:id==='a'}))));
        act('settings');
    }""")
    page.locator('.settings-header nav').get_by_text('Games',exact=True).click()
    page.get_by_text('Game library',exact=True).click()
    page.get_by_text('Scrape now',exact=True).click()
    games = page.evaluate("sent.find(x=>x[0]==='fill')[1].games")
    assert games==[{'id':'rom-a','title':'File a','locked':True,'hasMetadata':True,'system':'NDS'},
                   {'id':'rom-b','title':'File b','locked':False,'hasMetadata':False,'system':'NDS'}],games
    page.evaluate("""()=>{for(const id of ['rom-a','rom-b'])receive('metadata',JSON.stringify({id,title:'New',source:'Steam'}))}""")
    page.wait_for_timeout(550)
    meta=page.evaluate("sent.filter(x=>x[0]==='save').at(-1)[1].metadata")
    assert meta['rom-a']['title']=='Keep' and meta['rom-b']['source']=='Steam'
    # A late collision and a unique title must reach the native picker.
    page.evaluate("""()=>{
        const games=Array.from({length:20006},(_,i)=>({
            id:i?'rom-'+i:'rom-a', title:i===0?'Beacon':i===20000?'Beacon (USA)':
                i===20001?'Final Landing':'Game '+i,system:'NDS',
            uri:'content://private/'+i,path:'games/'+i+'.nds'
        }));
        receive('roms',JSON.stringify(games));
        act('settings');
    }""")
    page.locator('.settings-header nav').get_by_text('Games',exact=True).click()
    page.get_by_text('Game library',exact=True).click()
    page.get_by_text('Import local covers',exact=True).click()
    check=page.evaluate("""()=>{
        const calls=sent.filter(x=>x[0]==='fillLocal');
        const games=calls[0]?.[1]?.games || [];
        return [calls.length,games.length,games.every(g=>Object.keys(g).sort().join()==='id,title'),
                games[0],games[20000],games[20001],games.at(-1)];
    }""")
    assert check==[1,20006,True,{'id':'rom-a','title':'Beacon'},
                  {'id':'rom-20000','title':'Beacon (USA)'},
                  {'id':'rom-20001','title':'Final Landing'},
                  {'id':'rom-20005','title':'Game 20005'}],check
    print('Local import sent all 20,006 original titles without paths or display overrides.')
    assert not errors,errors
    browser.close()
    print('Library → Scrape now bridge passed. No paths in request. Manual title preserved and automatic metadata saved.')
