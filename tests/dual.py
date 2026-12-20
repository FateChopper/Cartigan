"""Run after tools/dual.py. Give the path to the portable demo."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import sys, os

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for w,h in [(864,1080),(390,844),(1366,768)]:
        page=browser.new_page(viewport={'width':w,'height':h})
        page.set_default_timeout(5000)
        errors=[]
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
        grid=page.frame(name='cartigan-preview')
        stage=page.frame(name='cartigan-stage')
        page.wait_for_timeout(380)
        for screen in (stage,grid):
            assert screen.evaluate("!!document.querySelector('body > div[aria-hidden=true] > svg')"),screen.name
        grid.get_by_text('Skip setup',exact=True).click()
        stage.wait_for_selector('.folio')
        def below():
            return page.locator('#grid').bounding_box()['y']>page.locator('#stage').bounding_box()['y']
        assert below() and not grid.locator('.ld-hero').count()
        assert not grid.locator("#ld-time,.ld-power,#ld-date").count()
        assert stage.locator("#charge").inner_text()=="86%" and stage.locator("#now").inner_text() and stage.locator("#day").inner_text()
        grid.evaluate("receive('input','a')")
        grid.evaluate("receive('input','right')")
        stage.wait_for_function("document.querySelector('#name').textContent==='Ember Vale'")
        assert stage.evaluate("document.querySelector('.ld-model').getAnimations().length>0")
        page.locator('#swap').click()
        assert not below() and stage.locator('#name').inner_text()=='Ember Vale'
        assert stage.locator("#charge").is_visible() and not grid.locator(".ld-power").count()
        assert grid.locator('[aria-label="Ember Vale"]').get_attribute('aria-pressed')=='true'
        page.reload()
        page.wait_for_selector('.swap')
        assert not below()
        grid=page.frame(name='cartigan-preview')
        grid.wait_for_timeout(2100)  # Allow the saved intro to finish before opening Quick panel
        grid.evaluate("act('quick')")
        grid.get_by_text('Swap screens',exact=True).click()
        assert below() and not errors, errors
        print(w,h,'passed')
        page.close()
    browser.close()
