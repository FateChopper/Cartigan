"""Offline acceptance checks for the R366 checklist and saved notes."""
import json
import os
from pathlib import Path

from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
checked = (root / 'REQUIREMENTS.md').read_text().count('- [x] **')
assert checked == 90
with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.getenv("CHROME"))
    page = browser.new_page(offline=True, viewport={"width": 360, "height": 740})
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.goto((root / "checklist.html").as_uri())
    assert page.locator("#total").inner_text() == f"{checked} of 153 checked"
    assert page.locator("#softwareBar").evaluate("el=>el.max") == 90
    assert page.locator("#acceptanceBar").evaluate("el=>el.max") == 63
    assert page.locator("#stats + progress").evaluate("el=>el.max") == 153
    assert page.locator("article input:checked").count() == checked
    assert page.locator("article details.path365").count()==63
    page.locator("article:has(#task-27) details.path365 summary").click()
    assert "pearl.css" in page.locator("article:has(#task-27) details.path365").inner_text()
    assert not page.is_checked("#task-27")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.click("#results366")
    assert page.locator("article").count()==32
    assert page.locator("article input:checked").count()==0
    page.click("#resetView")
    page.click("#showRedesign")
    assert page.locator("article").count() == 1
    assert not page.is_checked("#task-152")
    assert "Cocoon" in page.locator("article label").inner_text()
    page.click("#resetView")
    page.click("#references summary")
    assert page.locator("#references li a").count() == 10
    assert page.locator("#showcaseRefs a").all_text_contents() == ["iiSU", "Zakuroishi"]
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.click("#references summary")
    page.click("#evidence summary")
    assert page.locator("#groups section").count() == 5
    assert page.locator("#remaining").inner_text().endswith("63 open")
    page.locator("#groups button").first.click()
    assert page.locator("article").count() == 14
    page.click("#related")
    assert page.locator("article").count() == 5
    for task in (27, 28, 29, 30, 40):
        assert not page.is_checked(f"#task-{task}")
    page.click("#jump")
    assert page.locator("article").count() == 4
    assert page.locator("#task-151").count() == 1
    assert page.locator("#task-148").count() == 1
    page.click("#openSoftware")
    assert page.locator("article").count() == 90-checked
    page.click("#openAcceptance")
    assert page.locator("article").count() == 63
    assert page.locator("#rows h2").count() == 5
    assert not page.is_checked("#task-68")
    page.click("#thor")
    assert page.locator("article").count() == 14
    assert page.locator("#task-42").count() == 1 and page.locator("#task-43").count() == 1
    page.click("[data-show=open]")
    assert page.locator("article").count() == 153-checked
    page.fill("#find", "Held volume buttons")
    page.click("[data-show=all]")
    assert page.locator("#task-84").is_checked()
    page.fill("#find", "")
    page.click("[data-revision='360']")
    assert "timing report" in page.inner_text("#revisionNote")
    page.click("[data-revision='359']")
    assert "spacing between Classic folders" in page.inner_text("#revisionNote")
    page.click("[data-revision='358']")
    assert "Classic folders" in page.inner_text("#revisionNote")
    page.click("[data-revision='357']")
    assert "superseded" in page.inner_text("#revisionNote")
    assert "Pearl tiles" in page.inner_text("#revisionNote")
    page.click("[data-revision='364']")
    assert "Saltglass" in page.inner_text("#revisionNote")
    page.click("[data-revision='353']")
    assert "Find" in page.inner_text("#revisionNote")
    page.click("[data-revision='354']")
    assert "touchpad" in page.inner_text("#revisionNote")
    page.click("[data-revision='355']")
    assert "game notes" in page.inner_text("#revisionNote")
    page.click("article:has(#task-42) button")
    page.fill("article:has(#task-42) textarea", "Offline test only")
    page.check("#task-42")
    page.reload()
    assert page.is_checked("#task-42")
    assert page.input_value("article:has(#task-42) textarea") == "Offline test only"
    with page.expect_download() as event:
        page.click("#backup")
    saved = json.loads(event.value.path().read_text())
    assert saved["revision"] == 366
    assert {v["id"] for v in saved["entries"]} == {"task-" + str(i) for i in range(153)}
    # A pre-R355 backup should affect matching rows only, even if their display order changed.
    previous = {"format": "cartigan-review-1", "revision": 354, "entries": [
        {"id": "task-42", "title": "Keyboard", "done": False, "note": "R354 draft"},
    ]}
    page.check("#task-98")
    page.once("dialog", lambda dialog: dialog.accept())
    page.set_input_files("#reviewFile", {"name": "old.json", "mimeType": "application/json",
                                        "buffer": json.dumps(previous).encode()})
    page.locator("#save").filter(has_text="Imported 1 ").wait_for()
    page.reload()
    assert page.input_value("article:has(#task-42) textarea") == "R354 draft"
    assert not page.is_checked("#task-42") and page.is_checked("#task-98")
    page.click("article:has(#task-151) button")
    page.fill("article:has(#task-151) textarea", "Keep R360")
    old = {"format": "cartigan-review-1", "revision": 359, "entries": [
        row for row in saved["entries"] if int(row["id"][5:]) < 135
    ]}
    page.once("dialog", lambda dialog: dialog.accept())
    page.set_input_files("#reviewFile", {"name": "r359.json", "mimeType": "application/json",
                                        "buffer": json.dumps(old).encode()})
    page.locator("#save").filter(has_text="Imported 135 ").wait_for()
    page.reload()
    assert page.input_value("article:has(#task-151) textarea") == "Keep R360"
    assert page.input_value("article:has(#task-42) textarea") == "Offline test only"
    assert not errors, errors
    browser.close()
print("PASS checklist totals, filters, navigation, phone width, note persistence, backup and R354/R359 imports")
