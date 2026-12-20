"""Offline acceptance checks for the R355 checklist and saved notes."""
import json
import os
from pathlib import Path

from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.getenv("CHROME"))
    page = browser.new_page(offline=True, viewport={"width": 360, "height": 740})
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.goto((root / "checklist.html").as_uri())
    assert page.locator("#total").inner_text() == "49 of 116 checked"
    assert page.locator("#softwareBar").evaluate("el=>el.max") == 56
    assert page.locator("#acceptanceBar").evaluate("el=>el.max") == 60
    assert page.locator("#stats + progress").evaluate("el=>el.max") == 116
    assert page.locator("article input:checked").count() == 49
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.click("#jump")
    assert page.locator("article").count() == 10
    page.click("#thor")
    assert page.locator("article").count() == 12
    assert page.locator("#task-42").count() == 1 and page.locator("#task-43").count() == 1
    page.click("[data-show=open]")
    assert page.locator("article").count() == 67
    page.fill("#find", "Held volume buttons")
    page.click("[data-show=all]")
    assert page.locator("#task-84").is_checked()
    page.fill("#find", "")
    page.click("[data-revision='352']")
    assert "Quick remembers" in page.inner_text("#revisionNote")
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
    assert saved["revision"] == 355
    assert {v["id"] for v in saved["entries"]} == {"task-" + str(i) for i in range(116)}
    # A pre-R355 backup should affect matching rows only, even if their display order changed.
    previous = {"format": "cartigan-review-1", "revision": 354, "entries": [
        {"id": "task-42", "title": "Keyboard", "done": False, "note": "R354 draft"},
    ]}
    page.check("#task-98")
    page.once("dialog", lambda dialog: dialog.accept())
    page.set_input_files("#reviewFile", {"name": "old.json", "mimeType": "application/json",
                                        "buffer": json.dumps(previous).encode()})
    page.wait_for_function("document.getElementById('save').textContent.startsWith('Imported 1 ')")
    page.reload()
    assert page.input_value("article:has(#task-42) textarea") == "R354 draft"
    assert not page.is_checked("#task-42") and page.is_checked("#task-98")
    assert not errors, errors
    browser.close()
print("PASS checklist totals, filters, navigation, phone width, note persistence, backup and R354 import")
