"""Optional smoke test. Requires Python Playwright and Playwright Chromium or CHROME set."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'))
    for width, height in [(1920,1080),(960,540),(1280,720)]:
        page = browser.new_page(viewport=dict(width=width, height=height))
        errors = []
        page.on('pageerror',lambda error: errors.append(str(error)))
        page.on('console',lambda msg: errors.append(msg.text) if msg.type == 'error' else None)
        page.goto((root/'Cartigan-R8-Preview.html').as_uri())
        page.wait_for_selector('.ld-tray',timeout=5000)
        page.wait_for_timeout(2500)
        page.get_by_text('Skip setup',exact=True).click(timeout=3500)
        home = page.locator('#home')
        before = home.inner_text()
        assert before
        assert page.locator("#ld-time").inner_text() and page.locator(".ld-power").is_visible()
        page.keyboard.press('Enter')
        page.wait_for_timeout(500)
        assert home.inner_text() != before
        page.keyboard.press('Escape')
        page.keyboard.press('s')
        page.wait_for_selector('#sheet',timeout=2500)
        assert page.locator('#sheet h2').inner_text()=='Settings' and 'Android Home app' in page.locator('#sheet').inner_text()
        page.keyboard.press('Escape')
        assert page.locator('#sheet').is_hidden()
        assert not errors, errors
        print(width,height,'OK')
        page.close()
    browser.close()
