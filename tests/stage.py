"""Check dual preview spin continuity, selection and hinge clipping in Chromium."""
import os
import time
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright


def await_trace(stage, predicate):
    deadline=time.monotonic()+6
    while not stage.evaluate(predicate):
        if time.monotonic()>deadline:
            raise AssertionError("No frame matched " + predicate)
        stage.page.wait_for_timeout(30)


def check_flight(stage, swapped):
    # Check recorded paint frames. A selector poll can skip the short seated
    # interval entirely when the host is busy. Require proof of all three states.
    await_trace(stage,"trace.started && trace.frames.at(-1)?.state === 'rest'")
    assert stage.locator('[data-insertion]').count()==0
    frames = stage.evaluate("trace.frames")
    phases=[]
    for frame in frames:
        if not phases or phases[-1]!=frame['state']:
            phases.append(frame['state'])
    assert phases==['rest','travel','seated','rest'],phases
    if os.getenv('CARTIGAN_TRACES'):
        import json
        out=Path(os.environ['CARTIGAN_TRACES'])
        out.mkdir(exist_ok=True,parents=True)
        (out/f'flight-{int(swapped)}.json').write_text(json.dumps(frames))
    assert frames and all(frame['stable'] for frame in frames), [f for f in frames if not f['stable']][:2]
    travel = [frame['y'] for frame in frames if frame['state'] == 'travel']
    assert len(travel) > 3
    assert all((y - x) * (-1 if swapped else 1) >= -.1 for x, y in zip(travel, travel[1:]))
    assert any(.1 < frame['visible'] < .9 for frame in frames)
    assert any(frame['state'] == 'seated' and frame['visible'] == 0 for frame in frames)
    assert frames[-1]['visible'] == 1 and frames[-1]['state'] == 'rest'
    print('swapped' if swapped else 'standard', len(frames), 'frames, clipped fractions',
          [round(f['visible'],2) for f in frames if 0 < f['visible'] < .999])


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(viewport={'width':864,'height':1080})
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    grid.get_by_text('Skip setup', exact=True).click()
    stage.wait_for_selector('.folio')
    grid.evaluate("receive('input','a')")
    stage.wait_for_selector('.ld-model .ld-cover img')
    stage.evaluate("""() => {
        window.mesh=document.querySelector('.ld-model');
        window.spin=mesh.getAnimations()[0];
        window.cover=mesh.querySelector('.ld-cover img').src;
    }""")
    for swapped in [False, True]:
        if swapped:
            page.locator('#swap').click()
            stage.wait_for_selector('[data-screen=lower]')
        for key in ('right','left','right','left','right'):
            grid.evaluate("key=>receive('input',key)",key)
            await_trace(stage,"mesh.querySelector('.ld-cover img')?.src!==cover")
            assert stage.evaluate("""() => {
                cover=mesh.querySelector('.ld-cover img').src;
                return mesh.isConnected && mesh.getAnimations()[0]===spin &&
                  mesh.querySelector('.ld-cover img').naturalWidth>0;
            }""")
        stage.evaluate("""() => {
            const obj=document.getElementById('object'),root=document.querySelector('.showcase');
            const art=mesh.querySelector('.ld-cover img'),sky=document.getElementById('tb-sky');
            spin.currentTime=3850;
            const trace=window.trace={frames:[],started:false};
            function sample(){
                const bounds=obj.getBoundingClientRect();
                const state=root.dataset.insertion||'rest';
                const visible=Math.max(0,Math.min(bounds.bottom,innerHeight)-Math.max(bounds.top,0))/bounds.height;
                const stable=mesh.isConnected && art.isConnected && sky.isConnected && document.getElementById('tb-sky')===sky &&
                    document.querySelectorAll('.ld-model').length===1 &&
                    [root,obj,mesh].every(el=>getComputedStyle(el).opacity==='1' && getComputedStyle(el).visibility==='visible');
                trace.frames.push({state,stable,y:bounds.y,visible:Math.round(visible*1000)/1000});
                if(state!=='rest')trace.started=true;
                if(!trace.started || state!=='rest')requestAnimationFrame(sample);
            }
            sample();
        }""")
        if swapped:
            grid.evaluate("receive('input','a')")
        else:
            stage.locator('#object').click()
        check_flight(stage,swapped)
        assert stage.evaluate("mesh.getAnimations()[0]===spin && spin.playState==='running'")
    assert not errors, errors
    browser.close()
