"""Use the actual console menu with a delayed profile switch and retained buttons."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright, expect

main = Path(__file__).resolve().parents[1]/'app/src/main'
host = (main/'java/dev/thor/home/MainActivity.java').read_text()
assert host.index('if(!acceptsSession(command,session))return;') < host.index('case "useLocalProfile":') < host.index('storage.useLocalProfile();')

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=540,height=460))
    page.set_default_timeout(4000)
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.requests=[];
        window.Thor={send(cmd,body,s){if(cmd==='useLocalProfile')requests.push(s)},buzz(){}};
        window.openProfile=(session,where)=>{
          receive('profile',JSON.stringify({tourDone:true,boot:'Off',music:false}),session);
          receive('profileInfo',where+'|0|0|0',session);
          receive('input','start');
        };""")
    page.goto((main/'assets/index.html').as_uri())
    sheet = page.locator('#sheet')
    label = 'Use on-device profile'
    def choose(name):
        sheet.get_by_text(name, exact=True).first.click()
    def report(n,where):
        page.evaluate('([session,where])=>openProfile(session,where)',[n,where])
        sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
        choose('Game library')
        choose('Profile storage')

    report(1,'local')
    expect(sheet).not_to_contain_text(label)
    report(2,'external')
    choose(label)
    expect(sheet.locator('button.current')).to_have_text('Cancel')
    expect(sheet).to_contain_text('SD profile stays unchanged')
    page.evaluate("receive('input','a')")
    expect(sheet.locator('h2')).to_have_text('Profile storage')
    choose(label)
    page.evaluate("receive('input','b')")
    expect(sheet.locator('h2')).to_have_text('Profile storage')
    choose(label)
    stale = sheet.get_by_text('Use device storage',exact=True).element_handle()
    report(3,'fallback')
    stale.evaluate('item=>item.click()')
    assert page.evaluate('requests') == []
    choose(label)
    expect(sheet).to_contain_text('temporarily')
    expect(sheet.locator('button.current')).to_have_text('Cancel')
    confirm = sheet.get_by_text('Use device storage',exact=True).element_handle()
    confirm.click()
    confirm.evaluate('item=>item.click()')
    assert page.evaluate('requests') == [3]
    report(4,'external')
    choose(label)
    choose('Use device storage')
    assert page.evaluate('requests') == [3,4]
    assert not errors,errors
    browser.close()
print('PASS report-only local return, default cancel, B, stale button, fallback and single submission')
