"""Pinned shortcuts must not transfer a pending launch across a library refresh."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os

root = Path(__file__).resolve().parents[1]
games = [dict(title='Game '+i,id=i,system='GBA',uri='content://test/'+i) for i in 'abcd']
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport={'width': 760, 'height': 520}, has_touch=True)
    page.set_default_timeout(2200)
    errors = []
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script("""window.launches=[];
      window.Thor={send(cmd,body){if(cmd==='launch') launches.push(JSON.parse(body).id)},buzz(){}};
      const focus=HTMLButtonElement.prototype.focus;
      HTMLButtonElement.prototype.focus=function(...args){
        if(!window.deny||!this.matches('.ld-pins button'))focus.apply(this,args);
      };""")
    page.goto((root/'app/src/main/assets/index.html').as_uri())
    chosen=page.locator('[data-dock-key]')
    sr=page.locator('#home .ld-sr')
    sheet=page.locator('#sheet')
    session = 0
    def event(channel,data):
        page.evaluate('([k,d,s])=>receive(k,JSON.stringify(d),s)',[channel,data,session])

    def key(*keys):
        page.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)

    def lineup(rows=games, *, tv=False, deny=False, channel='roms'):
        global session
        session+=1
        page.evaluate('(flag)=>{window.deny=flag;window.launches=[]}',deny)
        event('profile',dict(boot='Off',tourDone=True,motion=False,music=False,
            pins=['a','b','c'],display='tv' if tv else 'auto',
            layout=dict(handFoldersCols=3,handFoldersRows=2,tvFoldersCols=3,tvFoldersRows=2)))
        event('dual',True)
        event(channel,rows)
        key('down','down','right')
        expect(chosen).to_have_attribute('aria-label','Launch Game b')

    # A lower Presentation may accept a press without accepting focus. Hold
    # both the DOM node and its file steady while only the route changes.
    page.evaluate("""()=>{
        const draw=window.renderHome;
        window.renderHome=options=>{
            window.pins=options.pinned;
            return draw(options);
        };
    }""")
    lineup(deny=True)
    key('b')
    expect(chosen).to_have_count(0)
    page.evaluate("""()=>{
        const b=document.querySelectorAll('.ld-pins button')[1];
        if(!b||pins[1]?.id!=='b')throw Error('Missing pin');
        b.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,isPrimary:true,button:0}));
        pins[1]={...pins[1],system:'NDS'};
        b.dispatchEvent(new MouseEvent('click',{bubbles:true,button:0,detail:1}));
    }""")
    assert page.evaluate('launches')==[]
    expect(sheet).to_be_hidden()
    for tv in (False,True):
        for deny in (False,True):
            lineup(tv=tv,deny=deny)
            event('roms',games[1:])
            expect(chosen).to_have_attribute('data-index','0')
            expect(chosen).to_have_attribute('aria-label','Launch Game b')
            event('battery',60)
            expect(sr).to_have_text('Launch Game b')
            event('roms',games)
            expect(chosen).to_have_attribute('data-index','1')
            event('roms',games[1:])
            if deny:
                assert not page.locator('.ld-pins button:focus').count()
                key('a')
            else:
                expect(chosen).to_be_focused()
                page.keyboard.press('Enter')
            assert page.evaluate('launches')==['b']

    for rows in (games[2:],[],[games[0],dict(games[1],uri='content://other/b')],
                 [games[0],dict(games[1],system='NDS')]):
        lineup()
        event('roms',rows)
        expect(chosen).to_have_count(0)
        expect(sheet.locator('h2')).to_have_text('Shortcut changed')
        key('a')
        expect(sheet).to_be_hidden()
        assert not page.evaluate('launches')

    lineup()
    key('b')
    expect(sr).to_have_text('Media')
    page.locator('.ld-pins button').last.tap()
    assert page.evaluate('launches')==['c']

    apps=[dict(t,system='Android',uri=t['id']) for t in games]
    event('roms',[])
    lineup(apps,channel='apps')
    event('apps',apps[1:])
    expect(chosen).to_have_attribute('data-index','0')
    key('a')
    assert page.evaluate('launches')==['b']
    assert not errors,errors
    browser.close()
print('PASS pin identity through ROM and app refresh, changed URI and system, TV and handheld, denied focus, touch and Enter')
