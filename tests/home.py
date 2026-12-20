"""Chromium mock-bridge regression tests for the Android Home chooser.
Run CHROME=/path/to/chromium python tests/home.py [screenshot-directory].
This cannot grant a role or validate the OS dialog on the device.
"""
from pathlib import Path
import os
import sys

from playwright.sync_api import sync_playwright

INDEX = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else None
if OUT:
    OUT.mkdir(exist_ok=True, parents=True)

HELPERS = """
window.calls=[];
window.btn=()=>Array.from(document.querySelectorAll('#sheet button'));
window.keys=(...sequence)=>sequence.forEach(k=>receive('input',k));
window.state=s=>receive('homeState',s);
window.hint=()=>btn()[0]?.querySelector('small')?.textContent;
window.label=b=>b?.querySelector('span')?.textContent;
window.current=()=>label(document.querySelector('#sheet button.current'));
window.clickRow=name=>{
  const b=btn().find(b=>label(b)===name);
  if(!b)throw Error('Missing '+name+' among '+btn().map(label));
  b.click();
};
window.check=(value,label)=>{if(!value)throw Error(label+' | '+document.querySelector('#sheet').innerText)};
window.commands=()=>calls.filter(c=>['home','homeSettings','settings'].includes(c)).join(',');
"""

ROLE = """()=>{
  check(current()==='Android Home app' && hint()==='Choose','initial Home row');
  check(btn().length===18 && new Set(btn().map(label)).size===18,'missing or duplicate Settings row');
  check(btn().every(b=>b.offsetHeight>=48 && b.scrollWidth<=b.clientWidth+1),'Settings touch target');
  state('available');
  check(hint()==='Set default','role available');
  keys('a');
  check(current()==='Set Cartigan as default' && !commands(),'no automatic request');
  keys('a');
  check(commands()==='home','single request');
  receive('pause','');
  state('available');
  receive('resume','');
  check(current()==='Set Cartigan as default' && commands()==='home','cancel remains retryable');
  keys('a');
  state('held');
  check(commands()==='home,home' && current()==='Open Home settings' &&
        btn().length===2 && document.querySelector('#sheet').innerText.includes('your default'),'held actions');
  keys('a','b');
  check(commands()==='home,home,homeSettings' && hint()==='Cartigan active' && current()==='Android Home app','held Back');
  keys('down');
  state('unknown');
  check(current()==='Appearance' && hint()==='Choose','role fallback preserves focus');
  keys('up','a','down','a');
  check(commands()==='home,home,homeSettings,homeSettings','manual fallback');
  const msg='In Android Settings, open Apps → Default apps → Home app.';
  receive('status',msg);
  check(document.querySelector('#toast').textContent.includes(msg),'fallback directions');
  state('held');state('available');
  check(current()==='Set Cartigan as default','role removed');
  clickRow('Back');
  check(current()==='Android Home app','touch Back');
  keys('up');
  check(current()==='Back','wrap to Back');
  keys('down');
  check(current()==='Android Home app','wrap to Home');
}"""

NAV = """()=>{
  for(const [key,name] of [['r','Game library'],['r','Displays & controls'],['r','Android Home app'],
                          ['l','Displays & controls'],['l','Game library'],['l','Android Home app']]){
    keys(key);
    check(current()===name && label(document.activeElement)===name,'group jump to '+name);
    const rect=document.activeElement.getBoundingClientRect();
    check(rect.top>=0 && rect.bottom<=innerHeight,'off-screen group '+name);
  }
  for(const name of ['Appearance','Grid layout','Shortcuts & widgets','Game library',
    'Emulator defaults','Connected services','Displays & controls','Sound & haptics','Device setup','Controls']){
    clickRow(name);
    check(!document.querySelector('#sheet .preferences'),'open '+name);
    keys('b');
    check(current()===name,'wrong Back row for '+name+': '+current());
  }
  calls.length=0;
  clickRow('System controls');
  check(commands()==='settings','system settings command');
  clickRow('Device setup');
  clickRow('Choose default Home app');
  check(commands()==='settings,homeSettings','Device setup shortcut');
  if(document.querySelector('#sheet').hidden)keys('start');
  else keys('b');
  clickRow('Welcome tour');
  clickRow('Get started');
  clickRow('Continue');
  clickRow('Set up later');
  check(commands()==='settings,homeSettings','tour request must be optional');
  clickRow('Set as default Home');
  check(commands()==='settings,homeSettings,home','tour Home shortcut');
  state('available');
  clickRow('Open Home');
  check(document.querySelector('#sheet').hidden && !document.querySelector('#home').inert,'exit setup');
  keys('start','b');
  check(document.querySelector('#sheet').hidden,'exit Settings');
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for width, height in [(960, 540), (1240, 1080), (640, 360)]:
        page = browser.new_page(viewport=dict(width=width, height=height))
        errors = []
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.on('console', lambda m: errors.append(m.text) if m.type == 'error' else None)
        page.add_init_script(HELPERS + 'window.Thor={send:c=>calls.push(c)};')
        page.goto(INDEX)
        page.evaluate("""receive('profile',JSON.stringify({boot:'Off',tourDone:true,music:false,sfx:false}))""")
        page.wait_for_function("calls.includes('ready')")
        page.evaluate("keys('start')")
        page.evaluate(ROLE)
        if OUT:
            page.locator("#toast").wait_for(state="hidden",timeout=6000)
            page.wait_for_timeout(250)
            page.screenshot(path=OUT / f'settings-{width}.png')
        page.evaluate(NAV)
        assert not errors, errors
        page.close()
        print(f'{width}x{height} Home role, setup and navigation passed', flush=True)
    page = browser.new_page()
    page.add_init_script(HELPERS + """localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off'}))""")
    page.goto(INDEX)
    page.evaluate("""()=>{
      keys('start','a');
      check(hint()==='Android only' && document.querySelector('#toast').textContent.includes('on Android'),'preview guidance');
      check(!calls.length,'preview sent a native command');
    }""")
    browser.close()
    print('Browser-only fallback passed')
