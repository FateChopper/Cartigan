"""Play journal checks against an isolated, offline preview."""
import json, os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright
single=Path(sys.argv[1]).resolve().as_uri()
profile=dict(boot='Off',music=False,motion=False,sfx=False,tourDone=True,display='handheld',
             playtime={'demo2':3601,'demo4':1799,'lost':300,'demo1':-123},
             plays={'demo2':3,'demo4':6,'lost':1,'demo6':'42'},recent=['demo2','demo4'],
             journalEntries={'demo4':{'state':'Not valid','note':[]},'demo5':None},
             journalFilter='Unknown')
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ['CHROME'])
    page=b.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=960,height=540))
    page.set_default_timeout(9000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on('request',lambda r:errors.append(r.url) if r.url.startswith(('http:','https:')) else None)
    page.goto(single)
    def load(data):
        page.evaluate('data=>localStorage.setItem("thorbit-r3",JSON.stringify(data))',data)
        page.reload()
        page.wait_for_function("typeof window.act==='function'")
    def press(key):page.evaluate("k=>receive('input',k)",key)
    def choose(key):
        page.locator('#sheet button').filter(has=page.locator(f'xpath=./span[text()="{key}"]')).first.click()
    def enter():
        page.evaluate("act('settings')")
        choose('Play journal')
    def saved():return page.evaluate('JSON.parse(localStorage.getItem("thorbit-r3"))')
    def visible():return page.locator('#sheet').inner_text()
    def dock(flag):page.evaluate("x=>receive('dock',String(x))",flag)
    load(profile);enter()
    assert page.locator('.pj18-number').inner_text()=='1h 35m'
    assert page.locator('.pj18-stat b').all_inner_texts()==['3','10']
    for w,h in [(960,540),(670,500),(320,240),(390,690)]:
        page.set_viewport_size({'width':w,'height':h})
        section=page.locator('.pj18-paper')
        dims=section.evaluate('s=>[s.scrollWidth-s.clientWidth,s.scrollHeight-s.clientHeight]')
        assert dims[0]<=2,(w,h,dims)
        if os.getenv('PJ18_SHOTS'):
            page.screenshot(path=str(Path(os.environ['PJ18_SHOTS'])/f'journal-{w}.jpg'))
        print(w,h,dims,flush=True)
    page.set_viewport_size({'width':670,'height':500})
    choose('Platforms')
    assert page.locator('.pj18-chart').count()==3
    choose('Dreamcast');choose('Orbital Drift')
    assert '3 launches' in visible()
    press('b');press('b');press('b')
    choose('Most played');choose('Sort by')
    assert 'Moonlit Harbor' in page.locator('#sheet button').nth(1).inner_text()
    press('b');choose('Recent games');choose('Orbital Drift')
    choose('Set progress');choose('Finished');choose('Add note')
    text='Private <b>last checkpoint</b>'
    page.locator('#sheet input').fill(text)
    press('start')
    assert text in visible() and not page.locator('.pj18-note b').count()
    choose('Edit note');dock(True)
    assert 'Show totals only' in visible() and text not in visible()
    choose('Show totals only');assert 'Orbital Drift' not in visible()
    dock(False);choose('Progress');choose('Filter');choose('Finished')
    assert 'Orbital Drift' in visible() and 'Moonlit Harbor' not in visible()
    snap=saved()
    assert snap['journalEntries']=={'demo2':{'note':text,'state':'Finished'}}
    for k in ('plays','playtime','recent'):assert snap[k]==profile[k]
    page.reload();enter();choose('Progress')
    assert 'Finished' in visible()
    choose('Orbital Drift');assert text in visible()
    choose('Play again')
    page.wait_for_function("JSON.parse(localStorage.getItem('thorbit-r3')).plays.demo2===4")
    enter();choose('Privacy & data');choose('Ask before opening')
    press('b');press('b');choose('Play journal')
    assert 'Open journal' in visible() and 'Orbital Drift' not in visible()
    choose('Open journal');choose('Privacy & data');choose('Clear all notes')
    press('b');assert saved()['journalEntries']['demo2']['note']==text
    choose('Clear all notes');choose('Clear notes')
    assert saved()['journalEntries']['demo2']=={'state':'Finished','note':''}
    load(dict(tourDone=True,boot='Off',theme='Cosmos',music=False));enter()
    assert 'Open a title' in visible()
    choose('Recent games');assert 'No recent titles' in visible()
    load(profile)
    page.evaluate("act('folder',0); act('select',2)")
    enter();choose('Selected game')
    assert 'Orbital Drift' in visible() and '3 launches' in visible()
    if len(sys.argv)>2:
        page.set_viewport_size(dict(width=980,height=1100))
        page.add_init_script("if(top===window)localStorage.setItem('thorbit-r3',"+json.dumps(json.dumps(snap))+")")
        page.goto(Path(sys.argv[2]).resolve().as_uri())
        grid=page.frame(name='cartigan-preview')
        page.evaluate('''() => {
          const original=window.showPanel;
          window.pjPayloads=[];
          window.showPanel=(data,...rest)=>{pjPayloads.push(JSON.stringify(data));original(data,...rest)};
        }''')
        grid.evaluate("act('settings')")
        grid.get_by_text('Play journal',exact=True).first.click()
        grid.get_by_text('Recent games',exact=True).first.click()
        grid.evaluate("receive('input','a')")
        assert grid.locator('.pj18-note').text_content()==text
        grid.evaluate("receive('battery','90')")
        assert page.evaluate('pjPayloads.length>0 && !pjPayloads.some(s=>s.includes("last checkpoint"))')
        print('Private journal notes stayed out of paired scene data')
    assert not errors,errors
    print('Journal totals, chart drill-down, sorting, status filters, escaped notes, physical dock shielding, replay, clear notes and empty profile passed')
    b.close()
