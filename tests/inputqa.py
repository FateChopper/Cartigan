"""Exercise the actual Cartigan settings UI offline. No Android services are enabled.

Run with one or more generated Preview or Dual HTML paths. R104 lacks the
outside-volume controls, so its pass stops after keyboard setup.
"""
from pathlib import Path
import os
import sys
from playwright.sync_api import expect, sync_playwright

BRIDGE = """window.calls=[];
window.Thor={buzz(){},send(command,value){calls.push([command,JSON.parse(value)]);}};
"""
START = """receive('profile',JSON.stringify({
    boot:'Off',music:false,sfx:false,motion:false,tourDone:true,theme:'Mint Waves'
}));
receive('dual','true');
receive('input','start');
"""
HIT = """e=>{
  const r=e.getBoundingClientRect();
  const hit=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);
  return r.width>0 && r.height>=30 && r.top>=0 && r.bottom<=innerHeight+1 &&
    e.contains(hit) && e===document.activeElement;
}"""
CLIPPED = """items=>items.filter(e=>e.scrollWidth>e.clientWidth+1||
  e.scrollHeight>e.clientHeight+1).map(e=>e.textContent)"""


def check(browser, path):
    page = browser.new_page(offline=True, is_mobile=True, has_touch=True,
                            viewport=dict(width=380,height=660) if "Dual" in path.name else dict(width=440,height=384), reduced_motion='reduce')
    errors = []
    page.on('pageerror',lambda e: errors.append(str(e)))
    page.set_default_timeout(3000)
    page.add_init_script(BRIDGE)
    page.goto(path.resolve().as_uri())
    frame = page.frame(name='cartigan-preview') or page.main_frame
    frame.evaluate(START)
    sheet = frame.locator('#sheet')
    current = sheet.locator('button.current')

    def row(label):
        return sheet.locator('button').filter(has=frame.get_by_text(label,exact=True)).first

    def key(action):
        frame.evaluate("action=>receive('input',action)",action)

    def focused(label):
        expect(current.locator('span').first).to_have_text(label,timeout=1000)
        expect(current).to_be_focused(timeout=1000)
        assert current.evaluate(HIT), (label,current.bounding_box())
        clipped=sheet.locator('p, button span, button small').evaluate_all(CLIPPED)
        assert not clipped, clipped

    def reply(name,value):
        # Native state replies are asynchronous. They must not steal focus.
        frame.evaluate("""([name,value])=>new Promise(resolve=>{
          setTimeout(()=>{receive(name,value);resolve()},45)
        })""",[name,value])

    def calls(name):
        return frame.evaluate("""name=>calls.filter(([key])=>key===name)
            .map(([,payload])=>payload.value).filter(v=>v!=='status')""",name)

    def hint(label,text):
        expect(row(label).locator('small')).to_have_text(text,timeout=900)

    tabs=sheet.locator('.settings-header nav')
    if tabs.count():
        tabs.get_by_text('Device',exact=True).tap()
    row('Keyboard').tap()
    focused('Keycap theme')
    assert not calls('keyboard')
    key('down')
    focused('Try launcher keys')
    key('a')
    field=sheet.locator('.tk-board input')
    expect(field).to_be_focused()
    expect(sheet.locator('.tk-grid button')).to_have_count(46)
    key('a')
    sheet.locator('[data-key=w]').tap()
    page.keyboard.type('sample42')
    expect(field).to_have_value('qwsample42')
    reply('keyboardState','enabled:1')
    expect(field).to_have_value('qwsample42')
    key('b')
    focused('Try launcher keys')
    assert not frame.evaluate("JSON.stringify(calls).includes('sample42')")
    key('a')
    expect(field).to_have_value('')
    key('b')
    key('down')
    setting='Android keyboard settings'
    for state, status in [('missing:1','Not listed'),('off:1','Off'),
                          ('enabled:1','Enabled'),('selected:1','Selected'),
                          ('__proto__:1','Selected'),('off:2','Selected')]:
        reply('keyboardState',state)
        focused(setting)
        hint(setting,status)
    assert not calls('keyboard')
    actions=[]
    for label,command in [(setting,'settings'),('Choose keyboard','picker'),
                          ('Test Android keyboard','test'),('Prefer lower screen','lower'),
                          ('Physical keyboard','hardware')]:
        focused(label)
        key('a')
        actions.append(command)
        assert calls('keyboard')==actions
        if command=='lower':
            reply('keyboardState','selected:0')
            focused(label)
            hint(label,'Off')
        key('down')
    focused('Back')
    key('b')
    reply('keyboardState','enabled:0')
    focused('Keyboard')
    assert calls('keyboard')==actions
    row('Sound & haptics').tap()
    title='Volume in other apps'
    available=bool(row(title).count())
    if available:
        volume(frame, row, key, calls, reply, focused, hint, sheet, title, "R105-" in path.name)
    elif 'R104-' not in path.name:
        raise AssertionError('Outside volume controls missing')
    assert not frame.evaluate("calls.some(([c])=>['aynSetup','aynRestore','learn'].includes(c))")
    assert not errors, errors
    print('PASS',path.name,frame.evaluate('[innerWidth,innerHeight]'),
          'setup, controller, privacy, focus, delayed replies'+(', volume consent' if available else ''))
    page.close()


def volume(frame, row, key, calls, reply, focused, hint, sheet, title, legacy):
    scope='volumeScope'
    use='Use themed rocker'
    revert='Use Android volume'
    settings='Android Accessibility'
    hint(title,'Android')
    row(title).tap()
    focused(use)
    if not legacy:
        hint(use,'Enable')
        assert not row(settings).count()
    info=sheet.locator('p')
    assert info.evaluate("""e=>{const r=e.getBoundingClientRect(),s=e.parentElement.getBoundingClientRect();
        return r.top>=s.top && r.bottom<=s.bottom && /Accessibility/.test(e.textContent)}""")
    key('b')
    focused(title)
    assert not calls(scope)
    key('a')
    focused(use)
    reply(scope,'bogus')
    assert not calls(scope)
    key('a')
    assert calls(scope)==['on']
    reply(scope,'pending')
    focused(use)
    hint(use,'Needs access')
    key('down')
    focused(settings)
    key('a')
    assert calls(scope)==['on','settings']
    frame.evaluate("receive('pause','');receive('resume','')")
    reply(scope,'on')
    if legacy:
        focused(settings)
    else:
        assert not row(settings).count()
        focused(use)
    hint(use,'Cartigan')
    key('down')
    focused(revert)
    reply(scope,'pending')
    focused(revert)
    reply(scope,'on')
    focused(revert)
    key('a')
    reply(scope,'off')
    hint(use,'Android' if legacy else 'Enable')
    key('b')
    focused(title)
    hint(title,'Android')
    assert calls(scope)==['on','settings','off']
    # Device-local consent never rides in a saved profile.
    row('Volume indicator').tap()
    reply(scope,'pending')
    focused('Volume indicator')
    hint(title,'Paused')
    assert calls(scope)==['on','settings','off']
    assert frame.evaluate("""calls.filter(([c])=>c==='save').every(([,p])=>
        !('volumeScope' in p)&&!('outside' in p))""")
    key('b')
    reply(scope,'on')
    focused('Sound & haptics')


if __name__=='__main__':
    if len(sys.argv)<2:
        raise SystemExit('Pass generated Preview or Dual HTML files.')
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
        for filename in sys.argv[1:]:
            check(browser, Path(filename))
        browser.close()
