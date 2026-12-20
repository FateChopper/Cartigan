"""Inspect the real in-game preview at exact positions across a full tilt cycle."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright,expect

panel=Path(__file__).resolve().parents[1]/'tools/playmat.html'
image='data:image/svg+xml,%3Csvg xmlns="http://www.w3.org/2000/svg" width="60" height="80"%3E%3Ccircle cx="30" cy="40" r="28" fill="orange"/%3E%3C/svg%3E'
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True,viewport={'width':620,'height':540})
    errors=[]
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script('window.requestAnimationFrame=callback=>{window.nextFrame=callback;return 1};')
    signatures=set()
    for system in ('Android','3DS','Switch','Native PC','GBA','Custom / 1996'):
        page.goto(panel.as_uri())
        page.evaluate("""([art,system])=>showPlaymat({art,system,title:'Sample title',tools:true,
            motion:true,dim:false,labels:true,spotlight:true,startedAt:Date.now()})""",[image,system])
        page.wait_for_function("document.querySelector('#art').naturalWidth>0",polling=50)
        expect(page.locator('#live p')).to_have_text(system)
        if system=='Android':
            expect(page.locator('#beacon')).to_be_visible()
            expect(page.locator('#poster')).to_be_hidden()
        else: expect(page.locator('#poster')).to_be_visible()
        sig=page.evaluate("""()=>[document.querySelector('#turn').style.getPropertyValue('--case-ink'),
            ...Array.from(document.querySelectorAll('#stamp rect'),bar=>bar.getAttribute('height'))]""")
        signatures.add(tuple(sig))
        samples = []
        for ms in (0, 2040, 2400, 4500, 4800, 6400, 9000, 9400, 13500, 14000, 18000):
            pose = page.evaluate("""t=>{
              nextFrame(100+t);
              const face = document.querySelector('#front');
              const matrix = new DOMMatrix(getComputedStyle(face).transform);
              return [face.getBoundingClientRect().width, matrix.a, matrix.e];
            }""", ms)
            assert pose[0] > 1 and .97 <= pose[1] <= 1.001, (system, ms, pose)
            samples.append(pose)
        assert samples[3][2] > 1 and samples[8][2] < -1, samples
        assert abs(samples[-1][2]) < .001, samples
        if len(sys.argv)>1 and system=='Android':page.screenshot(path=Path(sys.argv[1])/'android-case.png')
    assert len(signatures)==6 and not errors,(signatures,errors)
    print('PASS Android, four console or native systems and a custom system, icon, stamp, 18 s front-facing tilt')
    browser.close()
