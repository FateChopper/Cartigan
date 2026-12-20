"""Open a real dual preview and turn its existing cartridge from either panel."""
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, has_touch=True, viewport={'width': 1152, 'height': 1152})
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror', lambda err: errors.append(str(err)))
    page.goto(Path(sys.argv[-1]).resolve().as_uri() + '#setup')
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    grid.get_by_text('Skip setup', exact=True).click()
    stage.wait_for_selector('.folio')

    def press(*keys):
        grid.evaluate("keys=>keys.forEach(key=>receive('input',key))", keys)

    press('a')
    stage.wait_for_selector('#object .game-pack .ld-cover img')
    stage.wait_for_selector('[data-exchange]', state='detached')
    stage.evaluate("window.mesh=document.querySelector('.game-pack')")
    press('y', 'x')
    stage.wait_for_function("new DOMMatrixReadOnly(getComputedStyle(document.querySelector('#rotor')).transform).m33 < -.99")
    expect(stage.locator('[data-side=back] .pack-info b')).not_to_be_empty()
    expect(stage.locator('.pack-info small')).to_contain_text('launch')
    assert stage.evaluate("mesh.isConnected && document.querySelector('.game-pack')===mesh")
    ticket = grid.evaluate("document.querySelector('#sheet section').inspectKey")
    stage.locator('#object').tap()
    stage.wait_for_selector('[data-side=front]')
    grid.get_by_text('Turn cartridge', exact=True).tap()
    stage.wait_for_selector('[data-side=back]')
    press('x', 'x', 'b', 'y')
    grid.evaluate("token=>receive('stageTurn',token)", ticket)
    stage.wait_for_selector('[data-side=front]')
    page.emulate_media(reduced_motion='reduce')
    press('x')
    stage.wait_for_selector('[data-side=back]')
    assert stage.evaluate("getComputedStyle(document.querySelector('#rotor')).transitionDuration==='0s'")
    press('b')
    stage.wait_for_selector('[data-inspect]', state='detached')
    assert stage.locator('.pack-info,[data-insertion]').count() == 0
    assert not errors, errors
    browser.close()
    print('PASS one cartridge, reverse print, X, touch, stale tap rejection and reduced motion')
