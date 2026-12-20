"""Check matched lower tiles and upper folders using a paired preview."""
import os
from pathlib import Path
import sys
from playwright.sync_api import expect, sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport={'width': 1140, 'height': 1250})
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({tourDone:true,boot:'Off',music:false,motion:false}))""")
    page.goto(Path(sys.argv[-1]).resolve().as_uri())
    lower = page.frame(name='cartigan-preview')
    upper = page.frame(name='cartigan-stage')
    tile = lower.locator('.ld-folder.chosen')
    face = upper.locator('.folio .pocket')
    inserts = upper.locator('.inserts span:visible')
    for mode, size in [('Off', 0), ('Cover', 1), ('Fan', 3)]:
        lower.evaluate("""mode=>receive('profile',JSON.stringify({
          tourDone:true,boot:'Off',music:false,motion:false,folderArt:mode}))""", mode)
        expect(tile.locator('.ld-samples i')).to_have_count(size)
        expect(inserts).to_have_count(size)
        expect(inserts.locator('img')).to_have_count(size)
        expect(face.locator('img')).to_be_visible()
    for _ in range(5):
        lower.evaluate("receive('input','right')")
        expect(face).to_have_attribute('data-emblem', tile.get_attribute('data-id'))
        kind = tile.locator('[data-pocket]').get_attribute('data-pocket')
        if kind in ['all', 'three']:
            expect(face.locator('img')).to_be_visible()
        else:
            expect(face.locator('svg')).to_have_attribute('data-pocket', kind)
            path = tile.locator('[data-pocket] path').get_attribute('d')
            expect(face.locator('path')).to_have_attribute('d', path)
        expect(upper.locator('.cover-back img')).to_have_count(1)
    for n in (3, 2, 1, 0):
        upper.evaluate("""n=>showHero({title:'Samples',folder:true,hubKey:'favorites',
          folderCount:n,prints:['North Star','Blue Sky','Sun'].slice(0,n)
            .map(title=>folderPrint({title})),arts:Array(n).fill('')})""", n)
        expect(inserts).to_have_count(n)
        expect(inserts.locator('b')).to_have_count(n)
        if n:
            expect(upper.locator('.inserts span:last-child b')).to_have_text('NS')
    # An empty pocket must not reveal a mirrored, partially occluded logo.
    assert upper.locator('.folio .cover-back').evaluate('''back=>{
        const stamp=getComputedStyle(back.querySelector('img'));
        const grip=getComputedStyle(back,'::before');
        return getComputedStyle(back).transformStyle==='preserve-3d' &&
          [stamp,grip].every(node=>node.backfaceVisibility==='hidden' &&
             new DOMMatrixReadOnly(node.transform).m33 < -.99);
    }''')
    assert not errors, errors
    browser.close()
    print('PASS both displays, artwork preferences, category stamps and missing cover counts')
