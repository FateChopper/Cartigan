"""Exercise the physical shell, deliberate turns and low-motion mode."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(viewport={'width': 1152, 'height': 1152})
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.goto(Path(sys.argv[-1]).resolve().as_uri() + '#setup')
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    grid.get_by_text('Skip setup', exact=True).click()
    stage.wait_for_selector('.folio')
    grid.evaluate("receive('input','a')")
    stage.wait_for_selector('#object .game-pack .ld-cover img')
    stage.wait_for_selector('[data-exchange]', state='detached')
    data = stage.evaluate("""() => {
        const el = window.mesh = document.querySelector('#object .game-pack');
        const track = window.idle = el.getAnimations()[0];
        const serial = window.code = el.querySelector('.pack-code').textContent;
        const depth = selector => new DOMMatrixReadOnly(
            getComputedStyle(el.querySelector(selector)).transform).m43;
        const facing = [];
        const duration = track.effect.getTiming().duration;
        track.pause();
        for(let i=0;i<13;i++){
            track.currentTime = duration*i/12;
            facing.push(new DOMMatrixReadOnly(getComputedStyle(el).transform).m33);
        }
        track.play();
        return {
            duration, facing, front:depth('.ld-cart'), back:depth('.ld-reverse'),
            sides:el.querySelectorAll('.pack-edge').length,
            rail:!!el.querySelector('.pack-right i'), contacts:!!el.querySelector('.pack-base i'),
            code:serial
        };
    }""")
    assert data['sides'] == 14 and data['rail'] and data['contacts'], data
    assert data['front'] > 0 and abs(data['front'] + data['back']) < .02, data
    assert data['duration'] >= 12000 and min(data['facing']) > .8, data
    grid.evaluate("receive('input','right')")
    stage.wait_for_function("mesh.querySelector('.pack-code').textContent !== code")
    assert stage.evaluate("mesh.isConnected && mesh.getAnimations()[0] === idle")
    rect = stage.locator('#object').bounding_box()
    x, y = rect['x'] + rect['width'] * .2, rect['y'] + rect['height'] * .5
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + rect['width'] * .9, y, steps=12)
    assert stage.evaluate("""() => {
        const obj = document.querySelector('[data-turning=drag] #object');
        return obj && new DOMMatrixReadOnly(getComputedStyle(obj).transform).m33 < -.9;
    }""")
    page.mouse.up()
    stage.wait_for_selector('[data-turning]', state='detached')
    assert stage.locator('[data-insertion]').count() == 0
    page.emulate_media(reduced_motion='reduce')
    stage.wait_for_function("mesh.getAnimations().length===0")
    assert not errors, errors
    print('Verified cartridge front and rear, 14 edge panels, live labels, drag and reduced motion')
    browser.close()
