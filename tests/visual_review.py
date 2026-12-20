"""Paired Home checks. Run with a fresh 1280 × 800 offline Dual preview."""
from pathlib import Path
from time import perf_counter
import os, sys, json

def review(page, grid, rev):
    """Read both real display layouts in one pass without navigating or changing focus."""
    grid.wait_for_function("""() => document.querySelector('#home .ld-folder.chosen') &&
      parent.document.getElementById('stage').contentDocument?.querySelector('#object .ld-model')""",timeout=3200)
    result = page.evaluate("""async () => {
        const get=id=>document.getElementById(id), box=e=>e.getBoundingClientRect();
        const lower=get('grid'), topFrame=get('stage'), g=lower.contentDocument, t=topFrame.contentDocument;
        await Promise.all([g.fonts.ready,t.fonts.ready]);
        const round=x=>Math.round(10*x)/10, small=a=>round(Math.min(...a));
        const inFrame=(r,d)=>r.width>0 && r.height>0 && r.left>=-1 && r.top>=-1 &&
            r.right<=d.defaultView.innerWidth+1 && r.bottom<=d.defaultView.innerHeight+1;
        const dimension=e=>[e.contentWindow.innerWidth,e.contentWindow.innerHeight];
        const visible=(e,d)=>inFrame(box(e),d) && +getComputedStyle(e).opacity>0 && getComputedStyle(e).visibility==='visible';
        const tiles=[...g.querySelectorAll('#home .ld-folder')], selected=tiles.filter(x=>x.classList.contains('chosen'));
        const caps=tiles.map(e=>e.querySelector('.ld-caption')), files=tiles.map(e=>e.querySelector('.ld-file'));
        const i=tiles.indexOf(selected[0]), cap=getComputedStyle(caps[i]), cap2=getComputedStyle(caps[i===0?1:0]);
        const ring=getComputedStyle(files[i], '::before'), stroke=parseFloat(ring.borderLeftWidth);
        const r=box(files[i]), ribbon=box(g.querySelector('.home-ribbon'));
        const offset=Number.parseFloat(ring.right)||0;
        const adj=files.map(box).filter(b=>b.left>r.left && b.top<r.bottom && b.bottom>r.top);
        const stageModel=box(t.querySelector('#object .ld-model')), title=t.querySelector('#name'), plaque=box(t.querySelector('.plaque'));
        const below=box(lower), above=box(topFrame);
        return {
            lower:dimension(lower), upper:dimension(topFrame),
            panelGap:round(below.top-above.bottom),
            count:tiles.length, selected:selected.length, label:caps[i].innerText.trim(),
            captionSize:round(parseFloat(cap.fontSize)),
            minHit:small(tiles.map(e=>Math.min(box(e).width,box(e).height))),
            captionOverflow:caps.filter(c=>c.scrollWidth>c.clientWidth+1).map(e=>e.innerText),
            clipped:tiles.filter((e,k)=>![files[k],caps[k]].every(n=>visible(n,g))).map(e=>e.dataset.id),
            blocked:tiles.filter(e=>{const b=box(e);return !e.contains(g.elementFromPoint(b.x+b.width/2,b.y+b.height/2))}).map(e=>e.dataset.id),
            distinct:cap.backgroundColor!==cap2.backgroundColor || cap.color!==cap2.color || stroke>0,
            ringWidth:stroke, ringToRight:adj.length?small(adj.map(b=>b.left-r.right+offset)):null,
            ringToRibbon:round(r.top+(parseFloat(ring.top)||0)-ribbon.bottom),
            artToLabel:small(files.map((e,k)=>box(caps[k]).top-box(e).bottom)),
            heading:title.innerText.trim(), headingVisible:visible(title,t),
            modelFits:inFrame(stageModel,t), modelToHeading:round(plaque.top-stageModel.bottom),
            deviceFits:inFrame(below,document)&&inFrame(above,document)
        };
    }""")
    r=result
    checks={
        'paired displays':r['deviceFits'] and r['panelGap']>=0 and r['upper'][0]>r['upper'][1],
        'eleven reachable folders':r['count']==11 and not r['blocked'] and not r['clipped'] and r['minHit']>=44,
        'one visible selection':r['selected']==1 and r['distinct'] and bool(r['label']),
        'readable captions':r['captionSize']>=12 and r['artToLabel']>=0 and not r['captionOverflow'],
        'uncrowded focus':all(v is None or v>=0 for v in (r['ringToRight'],r['ringToRibbon'])),
        'upper art and text':r['modelFits'] and r['headingVisible'] and bool(r['heading']) and r['modelToHeading']>=0
    }
    failures=[k for k,v in checks.items() if not v]
    assert not failures, (rev, failures, r)
    return r

if __name__ == '__main__':
    from playwright.sync_api import sync_playwright
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        page=browser.new_page(viewport={'width':1280,'height':800},reduced_motion='reduce')
        page.goto(Path(sys.argv[1]).resolve().as_uri())
        grid=page.frame(name='cartigan-preview')
        start=perf_counter()
        report=review(page,grid,sys.argv[1])
        print(json.dumps(report,ensure_ascii=False),round((perf_counter()-start)*1000),'ms')
        browser.close()
