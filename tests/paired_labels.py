"""Regression for 4 × 3 folder and game captions. Pass the paired HTML."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright


def inspect(grid, selector):
    return grid.locator(selector).evaluate_all("""labels => labels.flatMap(label => {
      const clipped = label.scrollWidth > label.clientWidth + 1 ||
                      label.scrollHeight > label.clientHeight + 1;
      return clipped ? [label.textContent] : [];
    })""")


with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce',
                            viewport=dict(width=1366, height=1080))
    page.set_default_timeout(6000)
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name='cartigan-preview')
    grid.locator('.ld-grid .ld-folder').first.wait_for()
    for size in [(312, 272), (368, 321), (620, 540), (1240, 1080)]:
        page.evaluate("""([w,h]) => {
          const slot = document.getElementById('grid');
          slot.style.setProperty('width', w+'px', 'important');
          slot.style.setProperty('height', h+'px', 'important');
        }""", size)
        grid.evaluate("() => document.fonts.ready")
        clipped = inspect(grid, '.ld-grid .ld-folder .ld-caption')
        assert not clipped, (size, clipped)
        grid.evaluate("receive('input','up')")
        assert grid.locator('.home-ribbon [data-dock-key]').count() == 1
        selected = grid.locator('.ld-folder.chosen .ld-caption')
        assert selected.evaluate("n => getComputedStyle(n).backgroundColor") == 'rgba(0, 0, 0, 0)'
        grid.evaluate("receive('input','down')")
        grid.evaluate("receive('input','a')")
        grid.locator('.ld-slot.chosen').wait_for()
        assert grid.locator('.ld-slot .ld-caption span').count() == 12
        clipped = inspect(grid, '.ld-slot .ld-caption span')
        assert not clipped, (size, clipped)
        # A short label and a longer label in the same row leave the
        # cartridge edges aligned, even when switching the cursor.
        grid.evaluate("receive('input','down')")
        positions = grid.locator('.ld-slot .ld-cart').evaluate_all(
            'els => els.slice(4,8).map(el => el.getBoundingClientRect().top)')
        assert max(positions) - min(positions) < 1, (size, positions)
        grid.evaluate("receive('input','b')")
        grid.locator('.ld-folder.chosen').wait_for()
        print('PASS', *size, 'folder names, dock focus, game labels and shell alignment')
    browser.close()
