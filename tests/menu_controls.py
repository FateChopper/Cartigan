"""Controller traversal and surface checks. Supply Preview.html and Dual.html."""
import os
from pathlib import Path
import sys
from playwright.sync_api import expect, sync_playwright


# Scroll every group boundary in both directions, including Back and wraparound.
WALK = """box => {
  const labels = [...box.querySelectorAll(':scope > button')];
  const header = box.querySelector('.settings-header');
  const errors = [];
  for (const key of ['down','up']) {
    for (let i = 0; i < labels.length; i++) {
      const button = box.querySelector('button.current');
      const r = button.getBoundingClientRect();
      const clip = box.getBoundingClientRect();
      const top = header ? header.getBoundingClientRect().bottom : clip.top;
      const css = getComputedStyle(button);
      const hit = document.elementFromPoint(r.x+r.width/2, r.y+r.height/2);
      if (r.height < 47 || r.y < top-1 || r.bottom > clip.bottom+1 ||
          button !== document.activeElement || !button.contains(hit) ||
          button.scrollWidth > button.clientWidth+1 || css.outlineStyle==='none' ||
          !css.backgroundColor.startsWith('rgb(')) {
        errors.push([key,button.textContent,top,r.y,r.bottom,clip.bottom]);
      }
      receive('input',key);
    }
  }
  return errors;
}"""


def check(browser, path, dual):
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport=dict(width=920,height=1080))
    page.set_default_timeout(4000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(path.resolve().as_uri())
    grid = page.frame(name='cartigan-preview') if dual else page.main_frame

    def pad(*keys):
        grid.evaluate("keys=>keys.forEach(key=>receive('input',key))", keys)

    def verify(section):
        issues = section.evaluate(WALK)
        assert not issues, (theme, issues[:5])
        assert section.evaluate("s=>s.scrollWidth<=s.clientWidth+1")

    box = grid.locator('#sheet > section')
    current = box.locator('button.current > span').first
    layouts = [('Midnight',920,1080)] if dual else [
        ('Graphite',320,240), ('Mint Waves',424,369), ('High contrast',1280,720)]
    for theme, w, h in layouts:
        page.set_viewport_size(dict(width=w,height=h))
        grid.evaluate("theme=>receive('profile',JSON.stringify({theme,boot:'Off',tourDone:true,music:false}))",theme)
        pad('start')
        expect(current).to_have_text('Android Home app')
        verify(box)
        pad('down','r','l')
        expect(current).to_have_text('Appearance')
        current.tap()
        expect(box.locator('h2')).to_have_text('Appearance')
        verify(box)
        pad('b','x')
        expect(box.locator('h2')).to_contain_text('Console hub')
        assert not box.evaluate("s=>getComputedStyle(s).getPropertyValue('--key-face')")
        pad('b','b','select')
        expect(box.locator('input')).to_be_focused()
        assert not box.evaluate("s=>getComputedStyle(s).getPropertyValue('--key-face')")
        pad('b')
    assert not errors, errors
    page.close()
    print('PASS',path.name,'menu traversal, touch, shoulder memory, hub and keyboard isolation')


if __name__ == '__main__':
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for i, name in enumerate(sys.argv[1:]):
            check(chromium, Path(name), bool(i))
        chromium.close()
