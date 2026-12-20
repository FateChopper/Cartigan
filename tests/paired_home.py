"""Offline checks for the paired folder grid. Pass the portable Dual HTML."""
import os
from pathlib import Path
import sys

from playwright.sync_api import sync_playwright


# Size the real library frame without changing the application or its settings.
FIT = """([w,h]) => {
  const frame = document.querySelector('#grid');
  frame.style.setProperty('width', w+'px', 'important');
  frame.style.setProperty('height', h+'px', 'important');
}"""
CHECK = """async () => {
  await document.fonts.ready;
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const tiles = [...document.querySelectorAll('.ld-grid .ld-folder')];
  const current = document.querySelector('.ld-grid .ld-folder.chosen');
  const label = current.querySelector('.ld-caption');
  const keys = [...document.querySelectorAll('.home-ribbon button,.ld-tool,.folder-pages button')];
  const failures = [];
  for (const key of keys.concat(tiles)) {
    const r = key.getBoundingClientRect();
    const reachable = key.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
    if (!reachable || r.left < -1 || r.top < -1 || r.right > innerWidth+1 || r.bottom > innerHeight+1)
      failures.push(key.getAttribute('aria-label'));
  }
  for (const tile of tiles) {
    const image = tile.querySelector('.ld-file').getBoundingClientRect();
    const caption = tile.querySelector('.ld-caption');
    if (caption.getBoundingClientRect().top < image.bottom) failures.push('image overlap');
    if (caption.scrollWidth > caption.clientWidth + 1) failures.push('shortened '+caption.textContent);
  }
  const style = getComputedStyle(label);
  const ink = getComputedStyle(current.querySelector('.ld-file'),'::before').borderTopColor;
  if (style.backgroundColor !== ink || style.color === ink) failures.push('cursor and label');
  if (document.querySelectorAll('.folder-pages [aria-current]').length!==1)
    failures.push('page position');
  return [innerWidth,innerHeight,parseFloat(style.fontSize),failures];
}"""


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(viewport=dict(width=1366, height=1080), reduced_motion='reduce', offline=True)
    page.set_default_timeout(6000)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name='cartigan-preview')
    grid.locator('.ld-dual.ld-folders .ld-grid').wait_for()
    for theme in ('Mint Waves', 'Night Glass'):
        grid.evaluate("""theme=>receive('profile', JSON.stringify({
          theme, tourDone:true, boot:'Off', music:false, motion:false,
          layout:{handFoldersCols:3,handFoldersRows:2}
        }))""", theme)
        for width, height, minimum in [(424,369,17), (352,306,13), (298,440,10),
                                       (286,249,9), (672,378,17), (1240,1080,40)]:
            page.evaluate(FIT, [width, height])
            w, h, size, failures = grid.evaluate(CHECK)
            assert (w, h) == (width, height) and size >= minimum and not failures, (
                theme, width, height, w, h, size, failures)
        grid.evaluate("receive('input','right')")
        assert grid.locator('.ld-grid .chosen').get_attribute('data-index') == '1'
        grid.evaluate("receive('input','left')")
    assert not errors, errors
    browser.close()
    print('PASS paired Home, 12 size and theme combinations, reachability, labels and cursor')
