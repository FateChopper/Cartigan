"""Independent Chromium QA. Sample each available animation frame during repeat,
reversals and physical pointer tap on each simulated display assignment.
Usage: CHROME=/usr/bin/chromium python tests/continuity.py Cartigan-R8-Dual.html [out]
"""
from pathlib import Path
import hashlib, sys, os, json
from playwright.sync_api import sync_playwright
html=Path(sys.argv[1]).resolve()
out=Path(sys.argv[2]) if len(sys.argv)>2 else None
if out: out.mkdir(parents=True,exist_ok=True)
print('Reviewing', hashlib.sha256(html.read_bytes()).hexdigest(),flush=True)
monitor="""() => {
 const G=document.querySelector('#grid').contentWindow,S=document.querySelector('#stage').contentWindow;
 const g=s=>G.document.querySelector(s),s=t=>S.document.querySelector(t);
 const model=s('#object .ld-model'), spin=model.getAnimations()[0];
 const initial=[g('#tb-sky'),s('#tb-sky')],bounds=[...document.querySelectorAll('iframe')].map(i=>JSON.stringify(i.getBoundingClientRect()));
 const qa=window.qa={frames:[],issues:new Set(),done:false};
 if(!spin||initial.includes(null))throw Error("Missing idle animation or backdrop");
 let prior=new Map();
 let priorTime=0;
 const bad=k=>qa.issues.add(k);
 function sample(){
   const phase=s('.showcase').dataset.insertion||'', active=g('.ld-slot.chosen');
   if (!model.isConnected||s('#object .ld-model')!==model || S.document.querySelectorAll('#object .ld-model').length!==1)bad('replaced mesh');
   if(!phase){
    if(!model.getAnimations().includes(spin)||spin.currentTime<priorTime)bad('spin reset');
    priorTime=spin.currentTime;
   }
   if(g('#tb-sky')!==initial[0]||s('#tb-sky')!==initial[1])bad('new backdrop');
   if([...document.querySelectorAll('iframe')].some((v,i)=>JSON.stringify(v.getBoundingClientRect())!==bounds[i]))bad('moved display');
   if(!active||G.document.querySelectorAll('.ld-slot.chosen').length!==1)bad('selection absent or duplicated');
   const now=new Map();
   for(const btn of G.document.querySelectorAll('.ld-slot')){
     const id=btn.dataset.id,img=btn.querySelector('.ld-cover img');
     if(prior.has(id) && prior.get(id)!==img)bad('visible grid art remounted');
     now.set(id,img);
   }
   prior=now;
   const art=active?.querySelector('.ld-cover img'), upper=s('#object .ld-cover img');
   if(!art?.naturalWidth || !art.complete)bad('blank selection');
   if(!upper?.naturalWidth || !upper.complete)bad('blank stage');
   for(let n=active;n;n=n.parentElement){
     const style=G.getComputedStyle(n);
     if(+style.opacity<.999||style.visibility!=='visible'||style.display==='none')bad('selection faded '+n.className);
   }
   const rect=active?.getBoundingClientRect();
   if(!rect || rect.width<1||rect.height<1||rect.left>=G.innerWidth||rect.right<=0||rect.top>=G.innerHeight||rect.bottom<=0)bad('offscreen selection');
   const box=s('#object').getBoundingClientRect();
   const y=Math.round(box.top*100)/100;
   const visible=Math.max(0,Math.min(S.innerHeight,box.bottom)-Math.max(0,box.top));
   const match=art?.src===upper?.src && active?.getAttribute('aria-label')===s('#name').textContent;
   if(!match && qa.frames.at(-1)?.artMatches===false)bad('stale stage for consecutive samples');
   qa.frames.push({id:active?.dataset.id,page:g('.ld-grid .ld-slot')?.dataset.index,phase,y,visible,game:s('#name').textContent,artMatches:match});
   if(!qa.done)requestAnimationFrame(sample);
 }
 sample();
}"""
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path=os.environ.get('CHROME','/usr/bin/chromium'))
    page=browser.new_page(viewport={'width':900,'height':1110},has_touch=True)
    errors=[]
    page.on('pageerror',lambda err:errors.append(str(err)))
    page.set_default_timeout(4500)
    page.goto(html.as_uri())
    for swapped in (False,True):
        # The default lower page now fits all 12 sample games. Exercise
        # pagination explicitly, on the same two pages in both assignments.
        profile=dict(swapped=swapped,tourDone=True,boot='Off',music=False,sfx=False,
                     layout=dict(handGamesCols=3,handGamesRows=2))
        page.evaluate("cfg=>localStorage.setItem('thorbit-r3',JSON.stringify(cfg))",profile)
        page.reload()
        grid=page.frame(name='cartigan-preview')
        stage=page.frame(name='cartigan-stage')
        grid.wait_for_selector('.ld-folder')
        grid.evaluate("receive('input','a')")
        stage.wait_for_selector('#object .ld-cover img')
        page.wait_for_timeout(420)
        assert grid.locator('.ld-grid .ld-slot').count()==6
        page.evaluate(monitor)
        grid.evaluate("""async () => {
          for(const [keys,ms] of [['rlr',185],['rlrlrlrl',32],['rrrrrrrrrrrrrlllllllllllll',90]]){
           let held='';
           for(const key of keys){
            const before=document.querySelector('.ld-grid .ld-slot')?.dataset.index;
            if(ms===90){
              const next=key==='r'?'ArrowRight':'ArrowLeft';
              if(held && held!==next) document.body.dispatchEvent(new KeyboardEvent('keyup',{key:held,bubbles:true}));
              document.body.dispatchEvent(new KeyboardEvent('keydown',{key:next,bubbles:true,cancelable:true,repeat:held===next}));
              held=next;
            }else receive('input',key==='r'?'right':'left');
            // A software renderer may skip an entire brief visit to a page.
            // Sample that page before returning to the prior set of images.
            if(before!==document.querySelector('.ld-grid .ld-slot')?.dataset.index)
              await new Promise(requestAnimationFrame);
            await new Promise(r=>setTimeout(r,ms));
           }
           if(held) document.body.dispatchEvent(new KeyboardEvent('keyup',{key:held,bubbles:true}));
          }
        }""")
        page.wait_for_timeout(330)
        assert grid.locator('.ld-slot.chosen').get_attribute('aria-label')=='Ember Vale'
        assert stage.locator('#name').inner_text()=='Ember Vale'
        if out: page.screenshot(path=out/f'board-{int(swapped)}.png')
        stage.locator('#object').tap()
        stage.wait_for_selector('[data-insertion="travel"]')
        page.wait_for_timeout(720)
        if out: page.screenshot(path=out/f'insert-{int(swapped)}.png')
        page.wait_for_function("qa.frames.some(f=>f.phase==='seated')")
        result=page.evaluate("""()=>{qa.done=true;return {frames:qa.frames,issues:[...qa.issues]}}""")
        frames=result['frames']
        if out: (out/f'continuity-{int(swapped)}.json').write_text(json.dumps(result))
        travel=[f for f in frames if f['phase']=='travel']
        seated=[f for f in frames if f['phase']=='seated']
        print(dict(swapped=swapped,frames=len(frames),lagFrames=sum(not f['artMatches'] for f in frames),travel=len(travel),issues=result['issues'],end=seated[-1],errors=errors),flush=True)
        assert not errors and not result['issues']
        assert {f['page'] for f in frames}=={'0','6'}, 'Expected both six-game pages'
        assert any(f['id'] in ('demo10','demo11') for f in frames), 'End of page two never reached'
        assert len(travel)>=5 and any(0<f['visible']<travel[0]['visible']-1 for f in travel)
        assert all((b['y']-a['y'])*(-1 if swapped else 1)>=-.5 for a,b in zip(travel,travel[1:]))
        assert all(f['artMatches'] and f['game']=='Ember Vale' for f in travel+seated)
        assert all(f['visible']<1 for f in seated)
        stage.wait_for_selector('[data-insertion]',state='detached')
        assert grid.locator('.ld-slot.chosen').get_attribute('aria-label')=='Ember Vale'
    browser.close()
