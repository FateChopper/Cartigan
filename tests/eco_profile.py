"""Verify one active display clock, exact artwork updates and quiet repeats."""
import os
import sys
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv("CHROME"))
    page = browser.new_page(offline=True, reduced_motion="reduce")
    page.set_default_timeout(5000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""(()=>{
      const every=window.setInterval, cancel=window.clearInterval;
      const clocks=new Map();
      window.clockIntervals=()=>[...clocks.values()];
      window.setInterval=(fn,ms,...args)=>{
        const id=every(fn,ms,...args);
        if(ms===15000||ms===30000)clocks.set(id,ms);
        return id;
      };
      window.clearInterval=id=>{clocks.delete(id);cancel(id);};
      window.visibility=hidden=>{
        Object.defineProperty(document,'hidden',{value:hidden,configurable:true});
        document.dispatchEvent(new Event('visibilitychange'));
      };
    })()""")
    page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
    grid=page.frame(name='cartigan-preview')
    stage=page.frame(name='cartigan-stage')
    grid.get_by_text('Skip setup',exact=True).click()
    expect(stage.locator('.folio .inserts img')).to_have_count(3)

    def clocks():
        return [f.evaluate('clockIntervals()') for f in (grid,stage)]

    def visibility(hidden):
        for frame in (grid, stage):
            frame.evaluate('hidden=>visibility(hidden)', hidden)

    paired, docked, idle = [[],[15000]], [[30000],[]], [[],[]]
    initial = clocks()
    result = stage.evaluate("""async()=>{
        const mesh=document.querySelector('.showcase');
        const arts=[...mesh.querySelectorAll('.inserts img')].map(img=>img.src);
        const active={id:'G',folder:true,title:'Test',widgets:['Clock'],art:arts[0],arts};
        showHero(active);
        await new Promise(r=>setTimeout(r,250));
        const observer=new MutationObserver(()=>{});
        observer.observe(mesh,{attributes:true,subtree:true,childList:true});
        const start=performance.now();
        for(let i=0;i<200;i++)showHero({...active,arts:[...arts]});
        const elapsed=performance.now()-start;
        const changes=observer.takeRecords().length;
        observer.disconnect();
        [arts[0],arts[1]]=[arts[1],arts[0]];
        showHero(active);
        return {changes,elapsed,bytes:arts.join('').length,expected:arts[1]};
    }""")
    print('Dual intervals',initial,'200 repeated snapshots',
          result['changes'],'DOM writes',round(result['elapsed'],2),
          'ms for',result['bytes'],'characters',flush=True)
    expect(stage.locator(".inserts img").first).to_have_attribute("src", result["expected"])
    visibility(True)
    hidden=clocks()
    visibility(False)
    spin=stage.evaluate("document.querySelector('.showcase').dataset.spin")
    print('Hidden intervals',hidden,'resume spin',spin)
    assert initial == paired and hidden == idle and clocks()==paired
    assert result['changes']==0 and spin=='true'
    for _ in range(3):
        page.locator('#sim-tv').click()
        grid.wait_for_selector('#ld-time')
        assert clocks()==docked,clocks()
        visibility(True)
        assert clocks()==idle
        visibility(False)
        assert clocks()==docked
        page.locator('#sim-tv').click()
        grid.wait_for_selector('#ld-time',state='detached')
        assert clocks()==paired
    # Drive the real controller too. A late media-query redraw can supersede a synthetic scene.
    for i in range(4):
        grid.evaluate("""() => receive('profile',JSON.stringify({tourDone:true,boot:'Off',widgets:['Battery'],eco:true,music:false}))""")
        for dock in [True,False]:
            page.locator('#sim-tv').click()
            grid.wait_for_function("dock=>document.documentElement.classList.contains('tv-active')===dock",arg=dock)
            grid.evaluate("() => new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())))")
            assert clocks()==idle,clocks()
        visibility(True)
        visibility(False)
        assert clocks()==idle,clocks()
        assert stage.evaluate("document.querySelector('.showcase').dataset.spin")=='false'
        print('Eco profile cycle',i+1,'PASS')
    assert not errors,errors
    print('Clock ownership, dock cycles, cover replacement, resume and Eco passed')
    browser.close()
