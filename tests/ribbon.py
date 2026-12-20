"""Exercise paired Home shortcuts, assignments and layout. Supply Preview.html and Dual.html."""
import os
import sys
from pathlib import Path
from playwright.sync_api import expect, sync_playwright


TOOLS = ['Play picker', 'Music room', 'Browser', 'Change theme']
GEOMETRY = """async () => {
  await document.fonts.ready;
  await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
  const issues = [], buttons = [...document.querySelectorAll('.home-ribbon button')];
  const obstacles = [...document.querySelectorAll('.ld-folder,.ld-tool,.ld-status,.ld-pins')];
  if (buttons.length !== 4 || !document.querySelector(".ld-status span") ||
      document.querySelectorAll(".ld-pins button").length !== 3) return ["missing layout fixture"];
  const box = node => node.getBoundingClientRect();
  for (const [i, key] of buttons.entries()) {
    const a = box(key);
    if (a.left < -1 || a.top < -1 || a.right > innerWidth + 1 || a.bottom > innerHeight + 1 ||
        !key.contains(document.elementFromPoint(a.x+a.width/2, a.y+a.height/2))) issues.push([i,'unreachable']);
    for (const other of [...obstacles, ...buttons.slice(i+1)]) {
      const b = box(other);
      const w = Math.min(a.right,b.right)-Math.max(a.left,b.left);
      const h = Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top);
      if (w>1 && h>1) issues.push([i,other.className,w,h]);
    }
  }
  return issues;
}"""


def check(browser, file, dual):
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport={'width': 920, 'height': 1080})
    page.set_default_timeout(4500)
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.add_init_script("""if (window === top && !localStorage.getItem('thorbit-r3'))
        localStorage.setItem('thorbit-r3', JSON.stringify({
            boot:'Off', music:false, motion:false, tourDone:true,
            pins:['demo1','demo2','demo3'], widgets:['Library','Nameplate','Last played']
        }))""")
    url = 'https://cartigan.test/' + file.name
    page.route(url, lambda route: route.fulfill(body=file.read_bytes(), content_type='text/html'))
    page.goto(url)

    def grid():
        return page.frame(name='cartigan-preview') if dual else page.main_frame

    def keys():
        return grid().locator('.home-ribbon button')

    def saved():
        return grid().evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")

    def choose(label):
        grid().locator('#sheet button').get_by_text(label, exact=True).first.click()

    def edit(*labels):
        page.keyboard.press('s')
        choose('Home ribbon')
        for label in labels:
            choose(label)
        page.keyboard.press('Escape')
        page.keyboard.press('Escape')

    def opened(title):
        if title == 'Browser':
            expect(grid().locator('#sheet')).to_be_hidden()
            toast = grid().locator('#toast')
            expect(toast).to_have_text('Browser opens on your Thor in the Android app.')
            expect(toast).to_be_visible()
            # Each input must show a fresh notice, even on repeated activation.
            toast.evaluate('el => el.hidden = true')
            return
        expect(grid().locator('#sheet h2').first).to_contain_text(title)
        page.keyboard.press('Escape')
        expect(grid().locator('#sheet')).to_be_hidden()

    def home():
        grid().locator('.ld-folder.chosen').first.wait_for()
        expect(keys()).to_have_count(4 if dual else 0)

    home()
    if dual:
        for i, title in enumerate(TOOLS):
            keys().nth(i).tap()
            opened(title)
        for target in ['#grid', '#stage', '#sim-ayn']:
            for i, title in enumerate(TOOLS, 1):
                page.locator(target).focus()
                page.keyboard.press(str(i))
                opened(title)
        for width, height in [(320,568),(390,844),(568,320),(640,360),(1366,768),(920,1080)]:
            page.set_viewport_size(dict(width=width, height=height))
            for _ in range(2):
                assert not (issues := grid().evaluate(GEOMETRY)), (width, height, issues)
                page.locator('#swap').click()
    else:
        page.keyboard.press('1')
        expect(grid().locator('#sheet')).to_be_hidden()

    edit('Shortcut 1', 'Music room')
    assert saved()['ribbonSlots'] == ['music', 'picker', 'browser', 'theme']
    page.reload()
    home()
    if dual:
        page.keyboard.press('1')
        opened('Music room')
        keys().nth(1).tap()
        opened('Play picker')
    # A saved R318 default is also a valid explicit user choice.
    edit('Shortcut 1', 'Play picker')
    edit('Shortcut 3', 'Play later')
    assert saved()['ribbonSlots'] == ['picker', 'music', 'later', 'theme']
    page.reload()
    home()
    if dual:
        keys().nth(2).tap()
        opened('Play later')
    edit('Shortcut 3', 'Browser')
    assert saved()['ribbonSlots'] == ['picker', 'music', 'browser', 'theme']
    if dual:
        keys().nth(2).tap()
        opened('Browser')
    edit('Show ribbon')
    expect(keys()).to_have_count(0)
    page.keyboard.press('2')
    expect(grid().locator('#sheet')).to_be_hidden()
    edit('Restore defaults','Reset everything')
    assert saved()['ribbonOn'] and saved()['ribbonSlots'] == ['picker','music','browser','theme']
    home()
    grid().evaluate("receive('input','a')")
    grid().locator('.ld-slot.chosen').first.wait_for()
    expect(keys()).to_have_count(0)
    page.keyboard.press('1')
    expect(grid().locator('#sheet')).to_be_hidden()
    page.keyboard.press('Escape')
    home()
    assert not errors, errors
    print('PASS', file.name, 'ribbon controls, remapping, reload, disable, reset and folder guard')
    page.close()


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: ribbon.py Preview.html Dual.html')
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for i, path in enumerate(sys.argv[1:]):
            check(chromium, Path(path), dual=bool(i))
        chromium.close()
