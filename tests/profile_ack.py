"""Profile confirmation comes from successful JS, never a trailing Java literal."""
from pathlib import Path
import os,json
from playwright.sync_api import sync_playwright,expect

main=Path(__file__).resolve().parents[1]/'app/src/main'
source=(main/'java/dev/thor/home/MainActivity.java').read_text()
assert 'request.source.evaluateJavascript(js,request::complete)' in source
assert 'if(!"true".equals(reply))' in source
assert 'applyOpeningProfile(js);' in source
profile=dict(boot='Off',motion=False,music=False,tourDone=True)
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,viewport={'width':840,'height':540})
    page.set_default_timeout(4000)
    console=[]
    page.on('pageerror',lambda exc:console.append(str(exc)))
    page.on('console',lambda entry:console.append(entry.text) if entry.type=='error' else None)
    page.add_init_script("""window.writes=[];
      window.Thor={send(name,body){if(name==='save')writes.push(JSON.parse(body))},buzz(){}};""")
    page.goto((main/'assets/index.html').as_uri())
    def receive(payload):
        return page.evaluate("raw=>window.receive('profile',raw)",payload)
    def selected():
        page.evaluate("""()=>{
          receive('roms',JSON.stringify([{id:'One',uri:'fixture/1',title:'One',system:'GBA'}]));
          receive('input','a');
          act('favorite');
        }""")
    for failure in ['{private_fixture', 'null', '[]', '"string"', '42']:
        assert receive(json.dumps(profile)) is True
        page.evaluate('writes.length=0')
        assert receive(failure) is False
        expect(page.locator('#toast')).to_contain_text('not be saved')
        selected()
        assert page.evaluate('writes.length')==0
    # Force the same exception boundary as a failed render during a valid import.
    page.evaluate("""()=>{
      window.savedRender=window.renderHome;
      window.renderHome=()=>{throw Error('private_fixture')};
    }""")
    assert receive(json.dumps(profile)) is False
    page.evaluate("()=>{window.renderHome=window.savedRender}")
    selected()
    assert page.evaluate('writes.length')==0
    # A subsequent valid SD selection should enable exactly its own writes.
    assert receive(json.dumps({**profile,'favorites':['Other']})) is True
    selected()
    assert page.evaluate('writes.at(-1).favorites')==['Other','One']
    assert not console,console
    browser.close()
print('PASS profile rejection, render exception, safe writes, retry, private errors and Java handoff')
