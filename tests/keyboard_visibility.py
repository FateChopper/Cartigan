"""Check the first rendered frame, compact windows and missing Android editor focus."""
from pathlib import Path
from playwright.sync_api import expect, sync_playwright
import os

page_url = (Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri()
geometry = """panel=>{
  const keys=[...panel.querySelectorAll('.tk-grid button')];
  const visible=el=>{
    const r=el.getBoundingClientRect();
    return r.width>0 && r.height>0 && r.top>=0 && r.bottom<=innerHeight+1 &&
      el.contains(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2));
  };
  const style=getComputedStyle(panel);
  return [keys.length,style.opacity,style.animationName,keys.every(visible),visible(panel.querySelector('input'))];
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True,has_touch=True,is_mobile=True,viewport=dict(width=440,height=384))
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_default_timeout(4500)
    page.add_init_script("""window.calls=[];
      window.Thor={buzz(){},send(name,value){
        calls.push([name,value]);
        const data=JSON.parse(value);
        if(name==='quickSurface'&&data.open)receive('quickReady',data.ticket);
      }};""")
    page.goto(page_url)
    board = page.locator('#sheet > .tk-board')
    entry = board.locator('input')
    def key(action):
        page.evaluate("a=>receive('input',a)",action)

    def load(role):
        page.evaluate("""side=>{
          receive('profile',JSON.stringify({
            display:side==='tv'?'tv':'auto',swapped:side==='upper',boot:'Off',music:false,
            tourDone:true,theme:'Mint Waves',tvInset:6
          }));
          receive('dual',String(side!=='single'));
        }""",role)

    def check():
        result = board.evaluate(geometry)
        assert result==[46,'1','none',True,True], (role,page.viewport_size,result)

    for role in ('lower','upper','tv','single'):
        load(role)
        key('select')
        expect(board).to_have_count(1)
        check()
        for width,height in [(1240,1080),(672,378),(360,190),(308,152),(440,384)]:
            page.set_viewport_size(dict(width=width,height=height))
            check()
        key('b')
        expect(board).to_have_count(0)

    # A quick second tap at the search icon can land on the keyboard
    # backdrop. Preserve the same input, text and selection through a swap.
    for width,height in [(800,480),(960,540),(1240,1080)]:
        page.set_viewport_size(dict(width=width,height=height))
        load('upper')
        icon = page.locator('#home [data-act=search]').first.bounding_box()
        for _ in range(2):
            page.touchscreen.tap(icon['x']+icon['width']/2,icon['y']+icon['height']/2)
        check()
        entry.fill('amber')
        entry.evaluate('el=>{window.draft=el;el.setSelectionRange(2,2)}')
        page.touchscreen.tap(1,1)
        key('swap')
        check()
        assert entry.evaluate('el=>el===window.draft && el.selectionStart===2')
        board.locator('[data-key=x]').tap()
        expect(entry).to_have_value('amxber')
        key('swap')
        key('b')
        expect(board).to_have_count(0)

    # Transferring the WebView can leave a trailing confirm on the document.
    # An IME processing Enter (229) is also not an editor action.
    load('lower')
    key('quick')
    key('l3')
    entry.evaluate('e=>{window.original=e;e.blur()}')
    page.keyboard.press('Enter')
    assert entry.count()==1, 'unfocused confirm closed a new keyboard'
    expect(entry).to_be_focused()
    entry.evaluate("""e=>e.dispatchEvent(new KeyboardEvent('keydown',{
        key:'Enter',keyCode:229,bubbles:true,cancelable:true}))""")
    assert entry.count()==1, 'IME processing key submitted the search'
    board.locator('[data-key=cancel]').focus()
    page.keyboard.type('abc')
    expect(entry).to_have_value('abc')
    entry.evaluate("e=>{e.setSelectionRange(1,1);e.blur()}")
    key('swap')
    page.evaluate("""receive('pause','');receive('resume','');window.dispatchEvent(new Event('focus'))""")
    expect(entry).to_be_focused()
    assert entry.evaluate('e=>e===window.original && e.selectionStart===1')
    page.keyboard.type('d')
    expect(entry).to_have_value('adbc')
    page.keyboard.press('Enter')
    expect(board).to_have_count(0)

    # A lower Android Presentation can be touchable but lack window focus.
    load('lower')
    page.evaluate("""HTMLInputElement.prototype.focus=function(){}""")
    page.locator('#home [data-act="search"]').first.tap()
    check()
    key('a')
    key('right')
    key('a')
    expect(entry).to_have_value('qw')
    board.locator('[data-key=clear]').tap()
    board.locator('[data-key=g]').tap()
    expect(entry).to_have_value('g')
    page.evaluate("document.activeElement.blur()")
    page.keyboard.type('rid')
    expect(entry).to_have_value('grid')
    page.evaluate("receive('pause','');receive('resume','');receive('keyboardState','off:1')")
    check()
    expect(entry).to_have_value('grid')
    page.evaluate("window.old=document.querySelector('.tk-grid [data-key=apply]')")
    key('b')
    key('quick')
    key('l3')
    check()
    page.evaluate('old.click()')
    expect(entry).to_have_value('')
    key('b')
    expect(board).to_have_count(0)
    assert not page.evaluate("calls.some(([k,v])=>k==='keyboard'&&JSON.parse(v).value==='picker')")
    assert not errors,errors
    browser.close()
print('PASS launcher keys, first frame, resize, focus denial, touch, physical typing, controller and stale tap')
