"""Check rescan and profile boundaries during title actions and animated launch."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright,expect

INDEX=(Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri()

def run(browser,system):
    page=browser.new_page(offline=True,viewport=dict(width=840,height=540),has_touch=True)
    errors=[]
    page.on('pageerror',lambda err:errors.append(str(err)))
    page.set_default_timeout(6500)
    page.add_init_script("""
      window.trace=[];
      window.Thor={send(method,body){
        if(['launch','save','scene','room'].includes(method))
          trace.push({method,...JSON.parse(body)});
      },buzz(){}};
      window.pad=(...keys)=>keys.forEach(k=>receive('input',k));
      window.calls=kind=>trace.filter(x=>x.method===kind);
      window.update=(...ids)=>receive(platform==='Android'?'apps':'roms',JSON.stringify(ids.map(key=>{
        const [id,uri,system]=key.split(':');
        return {id,title:id,uri:uri||id,system:system||platform};
      })));
      window.fresh=(sys,motion)=>{
        window.platform=sys;
        receive('profile',JSON.stringify({boot:'Off',tourDone:true,music:false,motion}));
        receive('dual','true');
        update('Alpha','Bravo');
        if(platform==='Android')act('android');else pad('a');
        act('details');
        trace.length=0;
      };
    """)
    page.goto(INDEX)
    title=page.locator('#sheet h2')
    def fresh(motion=False):
        page.evaluate('([sys,m])=>fresh(sys,m)',[system,motion])
        expect(title).to_have_text('Alpha')
    def row(name):
        return page.locator('#sheet button').filter(has=page.get_by_text(name,exact=True)).first
    def safe():
        assert page.evaluate("!trace.some(x=>['save','launch','room'].includes(x.method))")
    def gone():
        expect(title).to_have_text('Library changed')
        expect(page.locator('#sheet button')).to_have_count(1)
        page.evaluate("pad('a')")
        safe()
    for label in ['Launch','Add to Favorites','Lower screen for this title']:
        fresh()
        button=row(label).element_handle()
        page.evaluate("update('Bravo')")
        button.evaluate('b=>b.click()')
        gone()
    fresh()
    row('Companion style').tap()
    old=row('Gallery').element_handle()
    page.evaluate("update('Bravo')")
    old.evaluate('b=>b.click()')
    gone()
    fresh()
    old=row('Lower screen for this title').element_handle()
    page.evaluate("receive('profile',JSON.stringify({boot:'Off',tourDone:true,motion:false}))")
    old.evaluate('b=>b.click()')
    safe()
    fresh()
    page.evaluate("pad('down')")
    selected=page.locator('#sheet button.current')
    old_label=selected.text_content()
    page.evaluate("update('Bravo','Alpha')")
    expect(title).to_have_text('Alpha')
    expect(selected).to_have_text(old_label)
    row('Lower screen for this title').tap()
    assert page.evaluate("calls('save').at(-1).dual.Alpha===true")
    if system!='Android':
        fresh()
        row('Play together').tap()
        page.evaluate("update('Alpha:moved','Bravo')")
        gone()
        fresh()
        page.evaluate("update('Alpha:Alpha:NDS','Bravo')")
        gone()
        # A new URI for the same ID during insertion must not dispatch the old URI.
        fresh(True)
        page.evaluate("pad('a')")
        page.wait_for_function("calls('scene').some(s=>s.insertion)")
        page.evaluate("""()=>{
          const ticket=calls('scene').find(s=>s.insertion).insertion;
          update('Alpha:moved','Bravo');
          receive('stageSeated',ticket);
        }""")
        expect(page.locator('#toast')).to_contain_text('Library changed')
        safe()
    fresh()
    page.evaluate("update('Bravo','Alpha');pad('a')")
    assert page.evaluate("calls('launch').map(x=>[x.id,x.uri])")==[['Alpha','Alpha']]
    assert not errors,errors
    page.close()

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for sys in ('GBA','Android'):
        run(browser,sys)
    browser.close()
    print('PASS rescan-safe title actions, ROM/app removal, profile changes, reorder, lower screen, URI and system replacement, late insertion')
