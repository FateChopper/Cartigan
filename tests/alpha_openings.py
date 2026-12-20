"""Exercise the new startup choices in both paired display assignments."""
import os
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

scenes = {"Sea glass": (".facet", ".gem"), "First click": (".ignition", ".boot-card")}


def check(page):
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid = page.frame(name="cartigan-preview")
    for name, (upper, lower) in scenes.items():
        assert grid.evaluate("n=>Motion.boots.includes(n)", name)
        for swapped in (False, True):
            grid.evaluate("""prefs=>localStorage.setItem('thorbit-r3', JSON.stringify(prefs))""",
                          dict(boot=name, swapped=swapped, tourDone=True, music=False, sfx=False))
            page.reload()
            grid, stage = [page.frame(name="cartigan-" + role) for role in ("preview", "stage")]
            top, bottom = (grid, stage) if swapped else (stage, grid)
            for screen, expected in ((top, upper), (bottom, lower)):
                screen.wait_for_selector("[data-opening] " + expected, state="attached")
            assert top.locator("[data-opening] .word").text_content() == "Cartigan"
            assert top.locator("[data-opening] image").count() == 1
            assert bottom.locator("[data-opening] .word,[data-opening] image").count() == 0
            assert top.locator("[data-opening]").get_attribute("data-opening") == \
                bottom.locator("[data-opening]").get_attribute("data-opening")
            for screen in (top, bottom):
                assert screen.evaluate("""() => {
                    const panel=document.querySelector('[data-opening]');
                    const clips=panel.getAnimations({subtree:true});
                    clips.forEach(a=>{a.pause();a.currentTime=850});
                    return clips.length>3 && clips.every(a=>a.effect.getComputedTiming().endTime<=1800);
                }""")
            if os.environ.get("CARTIGAN_CAPTURE_FRAMES"):
                page.screenshot(path=f"{name.replace(' ', '-')}-{int(swapped)}.jpg", quality=92)
            if swapped:
                grid.evaluate("receive('input','a')")
            else:
                stage.locator("[data-opening]").dispatch_event("pointerdown")
            for screen in (top, bottom):
                screen.wait_for_selector("[data-opening]", state="detached", timeout=1200)

        # The simulated companion can attach late or change role mid-animation.
        assert grid.evaluate("""name=>{
            Motion.boot(name,Date.now()-700,'single');
            const panel=document.querySelector('[data-opening]');
            const mark=panel.querySelector('image');
            Motion.position('lower');
            const ok=!mark.isConnected && panel.dataset.role==='lower' &&
                panel.getAnimations({subtree:true}).every(a=>a.currentTime>=700);
            Motion.skip();
            return ok && !panel.isConnected;
        }""",name)
        print("PASS",name,"paired clocks, role changes, late attachment and skip",flush=True)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROME"))
    page = browser.new_page(offline=True, viewport={"width": 855, "height": 1050})
    page.set_default_timeout(3200)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    check(page)
    assert not errors, errors
    browser.close()
