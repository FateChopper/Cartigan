"""Repeatable UI, audio and Android source review for the current build.

Run python3 tools/export.py and python3 tests/checkpoint.py from the project.
Set CHROME if Playwright should use a specific Chromium executable.
"""
from pathlib import Path
from playwright.sync_api import sync_playwright
import json
import os
import re
import subprocess
import android_review, visual_review, perf_review, controls_review

root = Path(__file__).resolve().parents[1]
version = int(re.search(r"versionCode\s+(\d+)", (root/'app/build.gradle').read_text())[1]) - 21
web = root/'build/web'
dual = (web/f'Cartigan-R{version}-Dual.html').as_uri()
single = (web/f'Cartigan-R{version}-Preview.html').as_uri()
source = (root/'app/src/main/assets/index.html').as_uri()
report = {'revision':version, 'android':android_review.review(None, None, version)}
errors = []

def view(url, w, h, bridge=False):
    p = browser.new_page(viewport=dict(width=w,height=h), offline=True, reduced_motion='reduce')
    p.on('pageerror', lambda x:errors.append(str(x)))
    p.on('console', lambda x:errors.append(x.text[:180]) if x.type=='error' else None)
    p.set_default_timeout(5500)
    if bridge:
        p.add_init_script('window.sent=[]; window.Thor={send(cmd){sent.push(cmd)},buzz(){}}')
    p.goto(url)
    return p

def simulated_device(w, h):
    p = view(source,w,h,True)
    p.evaluate("""receive('profile',JSON.stringify({tourDone:false,boot:'Off',music:false,eco:true}));
                  receive('dual','true')""")
    p.locator('.tour').wait_for()
    checks = p.evaluate("""()=>{
      const q=s=>document.querySelector(s), go=k=>receive('input',k), checks=[];
      const check=expected=>{
        const sheet=q('.tour'), b=q('.tour .current'), r=b.getBoundingClientRect();
        const name=b.querySelector('span').textContent;
        if(name!==expected||b!==document.activeElement||!b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)))
          throw Error('Unreachable or misplaced button '+name+' expected '+expected);
        if(sheet.scrollWidth>sheet.clientWidth||sheet.scrollHeight>sheet.clientHeight)
          throw Error('Layout overflow '+sheet.dataset.step+' at '+innerWidth+'x'+innerHeight);
        checks.push(name);
      };
      check('Get started');go('a');check('Continue');go('a');check('Choose game folder');
      go('a');receive('apps','[]');check('Choose game folder');
      const item={title:'Test',system:'GBA',id:'a',uri:'a'};
      receive('roms',JSON.stringify([item]));check('Continue');receive('apps','[]');check('Continue');
      go('a');check('Open Home');go('down');check('Set as default Home');
      receive('homeState','held');check('Android Home settings');
      receive('roms',JSON.stringify([item,{...item,id:'b',uri:'b'}]));
      if(q('.ready-summary small').textContent!=='2 games')throw Error('Late scan');
      check('Android Home settings');go('up');go('a');receive('roms','[]');
      if(!q('#sheet').hidden||q('#home').inert||!sent.includes('roms')||sent.includes('home'))throw Error('Dismissal or role');
      return checks.length;
    }""")
    p.close()
    return checks

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    p = view(dual,1280,800)
    grid = p.frame(name='cartigan-preview')
    grid.locator('#home .ld-folder.chosen').wait_for()
    for name, module in [('visual', visual_review),('performance', perf_review),('controls', controls_review)]:
        report[name] = module.review(p, grid, version)
    p.set_viewport_size(dict(width=390,height=844))
    p.locator('#sim-tv').click()
    grid.locator('.ld-tv').wait_for()
    assert grid.evaluate('Math.abs(innerWidth/innerHeight - 16/9)<.016')
    p.keyboard.down('ArrowRight')
    key = p.locator('#tv-remote [data-key="right"].down')
    key.wait_for()
    assert key.bounding_box()['width']>=44
    p.keyboard.up('ArrowRight')
    assert not key.count()
    p.set_viewport_size(dict(width=844,height=390))
    p.locator('#zoom').click()
    p.locator('body.theater').wait_for()
    assert p.evaluate("""document.querySelector('footer').getBoundingClientRect().top>=
                         document.querySelector('#grid').getBoundingClientRect().bottom""")
    p.close()
    p = view(single,480,418)
    p.locator('.tour').wait_for()
    report['looks'] = p.evaluate("""()=>{
      const go=k=>receive('input',k), q=s=>document.querySelector(s);
      const selected=()=>q('.tour button.current span').textContent;
      go('a');go('down');const visited=new Set();
      for(const name of Themes.names){visited.add(selected());go('right')}
      if(!Themes.names.every(n=>visited.has(n))||selected()!=='Mint Waves')throw Error('Missing theme');
      go('right');go('a');
      if(document.documentElement.dataset.theme!=='Night Glass')throw Error('Theme trial');
      go('b');if(document.documentElement.dataset.theme!=='Mint Waves')throw Error('Undo');
      for(let i=0;i<4;i++){if(q('.tour').scrollHeight>q('.tour').clientHeight)throw Error('Step overflow');go('a')}
      if(!q('#sheet').hidden||q('#home').inert)throw Error('Home inaccessible');
      return visited.size;
    }""")
    p.close()
    report['simulatedBridge'] = {f'{w}x{h}':simulated_device(w,h) for w,h in
        [(320,279),(368,321),(480,418),(620,540),(640,360),(960,540)]}
    browser.close()
assert not errors, errors
for test in sorted((root/'tests').glob('*.cjs')):
    subprocess.run(['node', test],cwd=root,check=True)
print(json.dumps(report,indent=2))
