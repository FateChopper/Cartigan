"""Independent TV geometry checks. Run against the bundled single-screen preview."""
import os
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright

sample = """async ({title, inset}) => {
    await new Promise(requestAnimationFrame);
    const issues = [];
    const el = s => document.querySelector(s);
    const hero = el('.ld-tv .ld-hero-action');
    const grid = el('.ld-tv .ld-grid');
    if (!hero || !grid) return ['missing grid or featured art'];
    const safe = Math.min(innerWidth, innerHeight) * inset / 100;
    const list = [...document.querySelectorAll('.ld-tv .ld-tool, .ld-tv .ld-grid>button, .ld-tv .ld-hero-action')];
    if (list.length < 8) issues.push('missing controls');
    for (const e of list) {
        const b = e.getBoundingClientRect();
        const label = e.getAttribute('aria-label');
        if (!(b.width>0 && b.height>0)) {issues.push('invisible '+label); continue;}
        if (Math.min(b.left,b.top,innerWidth-b.right,innerHeight-b.bottom)<safe-1)
            issues.push('outside inset '+label);
        if (!e.contains(document.elementFromPoint(b.x+b.width/2,b.y+b.height/2))) issues.push('blocked '+label);
    }
    const ctx=document.createElement('canvas').getContext('2d');
    const solid=node=>{
        ctx.clearRect(0,0,1,1);
        ctx.fillStyle=getComputedStyle(node).backgroundColor;
        ctx.fillRect(0,0,1,1);
        return ctx.getImageData(0,0,1,1).data[3]===255;
    };
    const open=el('.ld-tv .ld-workspace.is-open');
    if (open && !solid(grid) && !solid(open)) issues.push('open folder has no opaque backing');
    if (!open) {
        const surfaces=[...grid.querySelectorAll('.ld-back,.ld-pocket')];
        if (!surfaces.length || !surfaces.every(solid)) issues.push('transparent folder face');
    }
    for (let node=grid; node; node=node.parentElement)
        if (getComputedStyle(node).opacity!=='1') issues.push('fade on '+node.className);
    const a=hero.getBoundingClientRect(), b=grid.getBoundingClientRect();
    if (Math.min(a.right,b.right)-Math.max(a.left,b.left)>1 &&
        Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)>1) issues.push('art overlaps grid');
    const current = el('.ld-tv .ld-grid .chosen .ld-caption')?.textContent;
    if (current!==title || el('.ld-tv .ld-info strong')?.textContent!==(title==='All games'?'Game Library':title) ||
        hero.getAttribute('aria-label')!==(title==='All games'?'Open ':'Launch ')+title)
        issues.push('selection or artwork drift');
    if (inset && parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--tv-inset'))!==inset)
        issues.push('profile inset not applied');
    return issues;
}"""
preview = Path(sys.argv[1] if len(sys.argv)>1 else 'Cartigan-R8-Preview.html')
sizes = [(390,600), (640,640), (1024,768), (1920,1080), (360,560), (1280,720)]
failures, frames = [], 0
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True)
    page.set_default_timeout(5500)
    page.on('pageerror',lambda e: failures.append(str(e)))
    page.add_init_script("localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off'}))")
    page.goto(preview.resolve().as_uri())
    page.evaluate("receive('dock','true')")
    for theme, inset in [('Pearl Mint',0), ('Cosmos',3), ('High contrast',6)]:
        page.evaluate("profile=>receive('profile',JSON.stringify(profile))",
                      dict(theme=theme, boot='Off', tourDone=True, tvInset=inset, transition='Off'))
        page.wait_for_selector('.ld-tv .ld-grid')
        for title in ('All games','Ember Vale'):
            if title=='Ember Vale':
                page.locator('.ld-hero-action').click()
                page.evaluate("receive('input','right')")
            page.wait_for_timeout(350)
            for width,height in sizes:
                page.set_viewport_size(dict(width=width,height=height))
                for frame in (1,2,3):
                    issues=page.evaluate(sample,dict(title=title,inset=inset))
                    frames+=1
                    if issues:
                        failures.append((theme,inset,title,width,height,frame,issues))
            print(theme,inset,title,frames,'frames sampled',len(failures),'failures',flush=True)
    browser.close()
assert not failures, failures[:6]
print('Experience checks passed including live portrait and landscape resize')
