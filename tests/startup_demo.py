"""Visit Android and simulated startup choices without writing any device settings."""
import os, sys
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

root=Path(__file__).resolve().parents[1]
index=root/'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ['CHROME'])
    issues=[]
    page=browser.new_page(offline=True,has_touch=True,reduced_motion='reduce')
    page.set_default_timeout(6000)
    page.on('pageerror',lambda e:issues.append(str(e)))
    page.on('request',lambda r: issues.append(r.url) if r.url.startswith(('http:','https:')) else None)
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid=page.frame(name='cartigan-preview')
    grid.locator('.ld-folder.chosen').first.wait_for()
    demo=page.locator('#console-demo')
    def row(name):
        return demo.locator('#demo-body > button').filter(has=page.get_by_text(name,exact=True)).first
    def key(name):
        page.keyboard.press(name)
    def snap(name):
        if len(sys.argv)>2:
            demo.screenshot(path=Path(sys.argv[2])/(name+'.png'))
        assert demo.evaluate("el=>[el,el.querySelector('#demo-body')].every(d=>d.scrollWidth<=d.clientWidth+1)"),name
    def profile():
        return grid.evaluate("localStorage.getItem('thorbit-r3')")

    for width,height in [(320,640),(700,380),(1366,768)]:
        page.set_viewport_size(dict(width=width,height=height))
        initial=profile()
        page.locator('#sim-setup').tap()
        snap('setup'+str(width))
        key('ArrowDown')
        key('ArrowDown')
        expect(row('Display report')).to_be_focused()
        key('Enter')
        expect(row('Close')).to_be_focused()
        expect(demo).to_contain_text('Next startup · Full library')
        row('Start with Native Home').tap()
        expect(row('Preview next startup')).to_be_focused()
        snap('report'+str(width))
        key('Enter')
        expect(row('Open apps')).to_be_focused()
        snap('native'+str(width))
        row('Browse games').tap()
        row('Ember Vale').tap()
        expect(demo).to_contain_text('checks the saved file')
        key('Escape')
        expect(row('Ember Vale')).to_be_focused()
        key('Escape')
        expect(row('Browse games')).to_be_focused()
        row('Open apps').tap()
        row('Files').tap()
        key('Escape')
        key('Escape')
        row('Console controls').tap()
        row('Buttons & volume').tap()
        row('Use AYN shortcut').tap()
        expect(row('Cancel')).to_be_focused()
        row('Continue').tap()
        for _ in range(2): key('Escape')
        expect(row('Console controls')).to_contain_text('AYN shortcut')
        row('Open full library once').tap()
        expect(row('Return to setup')).to_contain_text('Native Home')
        key('Escape')
        expect(row('Open full library once')).to_be_focused()
        row('Console controls').tap()
        row('Display report').tap()
        row('Start with full library').tap()
        expect(demo).to_contain_text('Next startup · Full library')
        row('Start with Native Home').tap()
        page.locator('#demo-exit').tap()
        expect(page.locator('#sim-setup')).to_be_focused()
        assert initial==profile() and grid.evaluate('!window.Thor')
    grid.evaluate("act('settings')")
    grid.locator('#sheet').get_by_text('Displays & controls',exact=True).tap()
    grid.locator('#sheet').get_by_text('Display report',exact=True).tap()
    expect(demo).to_contain_text('Next startup · Full library')
    page.locator('#demo-exit').tap()
    expect(grid.locator('#sheet button').filter(has_text='Display report')).to_be_focused()
    page.close()
    page=browser.new_page(offline=True,has_touch=True,reduced_motion='reduce',viewport=dict(width=520,height=420))
    page.set_default_timeout(6000)
    page.on('pageerror',lambda e:issues.append(str(e)))
    page.add_init_script("""window.commands=[];
        window.Thor={send(name){commands.push(name)},buzz(){}};""")
    page.goto(index.as_uri())
    page.evaluate("""()=>{
        receive('profile',JSON.stringify({boot:'Off',music:false,tourDone:true,motion:false}));
        act('settings');
    }""")
    page.locator('#sheet').get_by_text('Displays & controls',exact=True).tap()
    page.locator('#sheet').get_by_text('Display report',exact=True).tap()
    assert page.evaluate("commands.filter(c=>c==='displayReport').length")==1
    assert not issues,issues
    browser.close()
print('PASS startup report, consent, one-time library, AYN hint, sample actions, reset, three viewport sizes and Android dispatch')
