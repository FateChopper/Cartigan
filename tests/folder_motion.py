"""Run with a dual HTML file. Check Glide navigation and cancellation offline."""
from pathlib import Path
import os
import sys

from playwright.sync_api import expect, sync_playwright


def check(page):
    errors = []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.add_init_script("""if (window === top) localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off', tourDone:true, music:false, sfx:false,
                        favorites:['demo1'], layout:{handGamesCols:3, handGamesRows:2}}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name="cartigan-preview")
    stage = page.frame(name="cartigan-stage")
    ghosts = grid.locator("#home .folder-flight")

    def selection(item, title):
        expect(grid.locator("#home .ld-tray .chosen")).to_have_attribute("data-id", item)
        expect(stage.locator("#name")).to_have_text(title)

    def send(*keys):
        # Sample in the input task so a slow host cannot miss the animation.
        return grid.evaluate("""keys => keys.map(key => {
            receive('input', key);
            return document.querySelectorAll('#home .folder-flight').length;
        })""", keys)

    def settle():
        page.wait_for_timeout(500)
        assert ghosts.count() == 0, "Folder overlay outlived its transition"
        expect(stage.locator("#object .stage-echo")).to_have_count(0, timeout=500)
        expect(stage.locator("#object > .float-plane > .ld-model")).to_have_count(1)

    selection("all", "Game Library")
    assert send("a") == [1]
    assert ghosts.evaluate("el => getComputedStyle(el).pointerEvents") == "none"
    selection("demo0", "Alpine Rush")
    settle()
    assert grid.evaluate("""() => {
        receive('input','r');
        return document.querySelector('#home .ld-tray').getAnimations().length > 0;
    }""")
    selection("demo6", "Circuit 84")
    assert send("l", "b") == [0, 1]
    settle()
    selection("all", "Game Library")

    grid.locator('.ld-folder[data-id="favorites"]').click()
    selection("demo1", "Ember Vale")
    assert send("b", "a", "b") == [1, 1, 1]
    settle()
    selection("favorites", "Favorites")

    # Simulate a WebView becoming hidden during a flight, then resuming.
    assert send("a") == [1]
    grid.evaluate("""() => {
        Object.defineProperty(document, 'hidden', {value:true, configurable:true});
        document.dispatchEvent(new Event('visibilitychange'));
    }""")
    assert ghosts.count() == 0 and send("b") == [0]
    grid.evaluate("delete document.hidden; document.dispatchEvent(new Event('visibilitychange'))")
    assert send("a") == [1]
    page.emulate_media(reduced_motion="reduce")
    expect(ghosts).to_have_count(0)
    assert send("b", "a", "b") == [0, 0, 0]
    page.emulate_media(reduced_motion="no-preference")

    for options in [
        {"eco": True}, {"motion": False}, {"transition": "Off"},
        {"displayReading": {"hand": {"still": 1}}},
    ]:
        grid.evaluate("p => receive('profile', JSON.stringify(p))", dict(options, boot="Off", music=False))
        assert send("a", "b") == [0, 0], options
        selection("all", "Game Library")
    assert not errors, errors
    print("PASS paired folder flights, paging, rapid reversals, visibility and motion preferences")


if __name__ == "__main__":
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROME"))
        check(browser.new_page(offline=True, viewport={"width": 920, "height": 1100}))
        browser.close()
