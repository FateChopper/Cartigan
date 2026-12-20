"""Exercise the real lower-screen pointer handlers in the offline launcher."""
import os
import sys
from pathlib import Path

from playwright.sync_api import expect, sync_playwright


def check(page):
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.add_init_script("""if (window === top) localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off', tourDone:true, music:false, sfx:false,
                        favorites:['demo1','demo4'],layout:{handFoldersCols:3,handFoldersRows:2}}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name="cartigan-preview")
    stage = page.frame(name="cartigan-stage")
    tile = grid.locator('.ld-grid .ld-folder[data-id="favorites"]')
    insert = tile.locator(".ld-samples img").first
    rail = grid.locator(".drawer-rail")
    overlays = grid.locator(".flight-outgoing, .folder-flight, .pull-ready")
    sheet = grid.locator("#sheet")

    def press(target):
        box = target.bounding_box()
        x, y = box["x"] + box["width"]/2, box["y"] + box["height"]/2
        page.mouse.move(x, y)
        page.mouse.down()
        return x, y

    def drag(target, dy, dx=0):
        x, y = press(target)
        page.mouse.move(x + dx, y + dy, steps=5)
        page.mouse.up()

    def pad(key):
        grid.evaluate("k=>receive('input',k)", key)

    insert.wait_for()
    expect(tile).to_have_attribute("aria-pressed", "false")
    for dy, dx in [(-12, 0), (-45, 53)]:
        drag(insert, dy, dx)
        expect(rail).to_have_count(0)
    for interrupt in ("resize", "blur", "page"):
        press(tile)
        if interrupt == "page":
            pad("r")
            expect(tile).to_have_count(0)
        else:
            grid.evaluate("event => window.dispatchEvent(new Event(event))", interrupt)
        page.wait_for_timeout(570)
        page.mouse.up()
        expect(sheet).to_be_hidden()
        expect(rail).to_have_count(0)
        if interrupt == "page":
            pad("l")
        expect(insert).to_be_visible()

    # A genuine hold still edits the folder. An immediate tap must work after Back.
    press(tile)
    expect(sheet).to_be_visible()
    page.mouse.up()
    pad("b")
    expect(sheet).to_be_hidden()
    tile.click()
    expect(rail).to_contain_text("Favorites")
    pad("b")
    expect(overlays).to_have_count(0)
    pad("left")
    expect(tile).to_have_attribute("aria-pressed", "false")
    drag(insert, -54)
    expect(rail).to_contain_text("Favorites")
    expect(stage.locator("#name")).to_have_text("Ember Vale")
    expect(overlays).to_have_count(0)
    drag(rail, 95)
    expect(overlays).to_have_count(0)
    expect(tile).to_have_attribute("aria-pressed", "true")
    expect(stage.locator("#name")).to_have_text("Favorites")

    page.emulate_media(reduced_motion="reduce")
    # Allow the browser to re-layout the two WebViews before pressing.
    # A host blocked on the media transition can turn a swipe into a hold.
    grid.wait_for_function("matchMedia('(prefers-reduced-motion: reduce)').matches")
    grid.evaluate("()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())))")
    expect(insert).to_be_visible()
    drag(insert, -54)
    expect(rail).to_be_visible()
    expect(overlays).to_have_count(0)
    rail.tap()
    expect(tile).to_have_attribute("aria-pressed", "true")
    expect(overlays).to_have_count(0)
    assert not errors, errors
    print("PASS lift, diagonal rejection, interrupted holds, edit, quick tap, reverse pull and reduced motion")


if __name__ == "__main__":
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.environ.get("CHROME"))
        page = browser.new_page(offline=True, has_touch=True, viewport={"width": 920, "height": 1080})
        page.set_default_timeout(3000)
        check(page)
        browser.close()
