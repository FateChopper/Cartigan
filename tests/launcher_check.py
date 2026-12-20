"""Offline launch audit. One mocked Android bridge, one plain paired preview."""
import os
import sys
from pathlib import Path

from playwright.sync_api import expect, sync_playwright


def exercise(browser, file, native):
    page=browser.new_page(offline=True, reduced_motion="reduce",
                          viewport={"width":480 if native else 900,"height":340 if native else 1050})
    page.set_default_timeout(3500)
    errors=[]
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',music:false,tourDone:true}))""")
    if native:
        page.add_init_script("""window.Thor={
            send(k,p){if(k==='launcherAudit')window.ticket=JSON.parse(p).value;
                      if(k==='save')window.saved=JSON.parse(p);},buzz(){}
        }""")
    page.goto(Path(file).resolve().as_uri())
    grid=page.main_frame if native else page.frame(name="cartigan-preview")
    send=lambda k,v:grid.evaluate("([k,v])=>receive(k,JSON.stringify(v))",[k,v])
    pad=lambda *keys:grid.evaluate("keys=>keys.forEach(k=>receive('input',k))",keys)
    profile=dict(tourDone=True,boot="Off",music=False,players={"3DS":{"pkg":"com.retroarch"}},
                 titlePlayers={"g1":{"pkg":"missing.player"},"g2":{"pkg":"com.retroarch","core":"sameboy"}})
    games=[dict(id=f"g{i}",uri=f"content://test/{i}",title=f"Game {i}",system=s)
           for i,s in enumerate(["3DS","GB","GB","GB","Switch"])]
    send("profile",profile)
    send("roms",games)
    sheet=grid.locator("#sheet")
    choose=lambda label:sheet.get_by_text(label,exact=True).click()
    pad("start")
    choose("Emulator defaults")
    pad("a")
    if native:
        report=dict(installed=["com.retroarch"],automatic={"GB":"com.retroarch"})
        reply=lambda:send("launcherAudit",dict(token=grid.evaluate("ticket"),**report))
        old=grid.evaluate("ticket")
        pad("b")
        reply()
        expect(sheet.locator("h2")).to_have_text("Default launchers")
        pad("a")
        send("launcherAudit",dict(token=old,**report))
        expect(sheet).to_contain_text("Finding available")
        reply()
        expect(sheet).to_contain_text("5 games · 3 to fix")
        choose("Game Boy · 3")
        reply()
        expect(sheet).to_contain_text("App not detected")
        expect(sheet).to_contain_text("sameboy")
        pad("down","a")
        send("candidates",dict(system="GB",packages=["com.retroarch"]))
        choose("Use system default")
        assert "g1" not in grid.evaluate("saved.titlePlayers")
        pad("b")
        reply()
        expect(sheet).to_contain_text("2 use the default")
        send("roms",games[:1])
        reply()
        expect(sheet).to_contain_text("1 game · 1 to fix")
        pad("a")
        reply()
        expect(sheet).to_contain_text("Choose a core")
        pad("a")
        send("candidates",dict(system="3DS",packages=[]))
        expect(sheet.locator("h2")).to_have_text("Nintendo 3DS defaults")
    else:
        expect(sheet).to_contain_text("Preview only")
        expect(sheet).not_to_contain_text("App not detected")
        choose("Nintendo 3DS · 1")
        expect(sheet).to_contain_text("Choose a core")
        send("roms",[])
        expect(sheet).to_contain_text("Scan a ROM folder")
        pad("b")
        expect(sheet.locator("h2")).to_have_text("Default launchers")
    assert not errors,errors
    page.close()
    print("PASS launcher readiness", "simulated Android" if native else "paired preview")


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get("CHROME"))
    exercise(browser,sys.argv[1],True)
    exercise(browser,sys.argv[2],False)
    browser.close()
