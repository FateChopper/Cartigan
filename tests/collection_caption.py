"""Verify the visible, spoken and hidden forms of the top-screen count."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright,expect

with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    p=b.new_page(offline=True,viewport={'width':980,'height':1240}, reduced_motion='reduce')
    p.add_init_script("if(self===top&&!localStorage.getItem('thorbit-r3'))localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off',motion:false,music:false}));")
    p.goto(Path(sys.argv[1]).resolve().as_uri())
    stage=p.frame(name='cartigan-stage')
    grid=p.frame(name='cartigan-preview')
    name=stage.locator('#name')
    count=stage.locator('#subtitle')
    expect(name).to_have_text('Game Library')
    expect(count).to_have_text('12')
    expect(count).to_have_attribute('aria-label','12 titles')
    expect(grid.locator('.ld-folder.chosen').first).to_have_attribute('aria-label','All games, 12 titles')
    grid.evaluate("receive('input','a')")
    expect(name).to_have_text('Alpine Rush')
    expect(count).to_have_text('3DS')
    assert count.get_attribute('aria-label') is None
    grid.evaluate("receive('input','b')")
    expect(name).to_have_text('Game Library')
    def key(k):
        grid.evaluate("k=>receive('input',k)",k)
    def choose(title):
        grid.locator('#sheet button').get_by_text(title,exact=True).first.click()
    key('start')
    choose('Home style')
    choose('Folder heading')
    expect(count).to_be_hidden()
    expect(name).to_be_visible()
    choose('Folder heading')
    expect(name).to_be_hidden()
    key('b')
    key('b')
    p.reload()
    stage=p.frame(name='cartigan-stage')
    grid=p.frame(name='cartigan-preview')
    name=stage.locator('#name')
    count=stage.locator('#subtitle')
    expect(stage.locator('.folio')).to_be_visible()
    expect(name).to_be_hidden()
    key('a')
    expect(name).to_have_text('Alpine Rush')
    expect(name).to_be_visible()
    expect(count).to_have_text('3DS')
    key('b')
    key('start')
    choose('Home style')
    choose('Folder heading')
    expect(count).to_be_visible()
    choose('Folder counts')
    expect(count).to_be_hidden()
    expect(name).to_be_visible()
    key('b')
    key('b')
    grid.evaluate("""receive('profile',JSON.stringify({tourDone:true,boot:'Off',motion:false,
        folderCaption:'bad',folders:{all:{label:'The Vault'}}}))""")
    expect(name).to_have_text('The Vault')
    expect(count).to_be_visible()
    # Only the default folder gets the new presentation name. An unrelated
    # collection or real game can have the very same string as its title.
    for key,folder,expected in [('all',True,'Game Library'),('set:mine',True,'All games'),('all',False,'All games')]:
        stage.evaluate("""([hubKey,folder])=>showHero({folder,hubKey,folderCount:1,
            title:'All games',system:'3DS',spin:false})""",[key,folder])
        expect(name).to_have_text(expected)
    for amount in [0,1,999,12345,1234567]:
        stage.evaluate("n=>showHero({folder:true,folderCount:n,title:'A new collection',spin:false})",amount)
        expect(count).to_have_text(f'{amount:,}')
        expect(count).to_have_attribute('aria-label',f'{amount:,} '+('title' if amount==1 else 'titles'))
    stage.evaluate("showHero({folder:true,folderCount:4,title:'New',labels:false,spin:false})")
    expect(name).to_be_hidden()
    # Reuse the exact embedded stage without the simulator's aspect-ratio constraints.
    screen=b.new_page(offline=True,reduced_motion='reduce')
    screen.set_content(p.locator('#stage').evaluate('f=>f.srcdoc'))
    screen.evaluate("document.fonts.ready")
    for width,height in [(320,180),(1080,1240),(521,454),(1920,1080),(1000,257),(320,240),(320,280),(600,400)]:
        screen.set_viewport_size(dict(width=width,height=height))
        problems=screen.evaluate("""()=>{
          const failed=[];
          for(const theme of ['Mint Waves','Moonlit Glass'])
            for(const n of [0,1,12345,1000000])
              for(const title of ['Game Library','Αγαπημένα ηλεκτρονικά παιχνίδια','My extremely long collection',
                  'W'.repeat(32),'W'.repeat(22),'W'.repeat(15),'PlayStation Portable','Super Nintendo Entertainment Sys']){
                showHero({title,folder:true,hubKey:'set:custom',folderCount:n,
                  swapped:innerWidth/innerHeight<1.3,theme,spin:false});
                const heading=document.querySelector('#name'),count=document.querySelector('#subtitle');
                const box=heading.getBoundingClientRect(),badge=count.getBoundingClientRect();
                const art=document.querySelector('#object').getBoundingClientRect();
                if(heading.scrollHeight>heading.clientHeight+.2*parseFloat(getComputedStyle(heading).lineHeight)||count.scrollWidth>count.clientWidth+1||
                   box.top<art.bottom||badge.right>innerWidth||Math.max(badge.bottom,box.bottom)>innerHeight||
                   box.left<0||(box.right>badge.left+1&&badge.top<box.bottom-1))failed.push([title,n,theme]);
              }
          return failed;
        }""")
        assert not problems,(width,height,problems[:3])
    print("PASS 512 folder heading layouts including the narrow screen, large library and dark theme")
    b.close()
    print("Visible counts, proper singular, lower folder context and game handoff passed")
