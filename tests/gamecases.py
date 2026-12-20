"""Exercise both game and Android app cartridges through the WebView bridge."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright

origin = "https://appassets.androidplatform.net"
icon = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><circle cx="128" cy="128" r="110" fill="#096"/></svg>'

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROME"))
    page = browser.new_page(viewport={"width":620,"height":540}, reduced_motion="no-preference")
    page.set_default_timeout(3500)
    errors = []
    page.on("pageerror",lambda error: errors.append(str(error)))
    page.add_init_script("""window.Thor={
      send(cmd,body){if(cmd==='scene')window.scene=JSON.parse(body)},buzz(){}
    }""")
    def serve(route):
        url = route.request.url
        if url == origin+"/ui":
            return route.fulfill(body=Path(sys.argv[1]).read_bytes(),content_type="text/html")
        if url.startswith(origin+"/cover/org.test.music?"):
            return route.fulfill(body=icon,content_type="image/svg+xml")
        route.abort()

    page.route("**/*",serve)
    page.goto(origin+"/ui")
    # These preference changes all edit the same, already loaded library.
    def send(key,data):
        page.evaluate("([k,v])=>receive(k,JSON.stringify(v),1)",[key,data])

    def item(key,name,system,cover=False):
        return dict(id=key,uri=key,title=name,system=system,hasArt=cover)

    def light():
        return page.locator(".ld-slot.chosen .ld-label").evaluate("e=>getComputedStyle(e,'::after').animationName")

    def still():
        page.locator(".dealing").wait_for(state="detached")
        return light()=="none" and page.locator(".ld-slot.chosen .ld-cart").evaluate(
            "e=>getComputedStyle(e).animationName==='none'")

    prefs = dict(boot="Off",tourDone=True,music=False,eco=False,motion=True,animated=True,front=["all","android"])
    send("profile",prefs)
    send("dual",True)
    send("roms",[item("ice","Ice River","Switch"),item("rain","Rain Dance","3DS")])
    send("apps",[item("org.test.music","Blue Bells","Android",True),item("org.test.snow","Snow & Ice","Android",True)])
    page.locator('.ld-folder[data-id="android"]').click()
    first = page.locator('.ld-grid .ld-slot[data-id="org.test.music"]')
    first.wait_for()
    page.wait_for_function("document.querySelector('.ld-slot.chosen .ld-cover img')?.naturalWidth>0")
    assert first.locator('.ld-cart[data-platform="Android"] [data-pocket=android]').count()==1
    assert first.locator('img').evaluate("e=>getComputedStyle(e).objectFit")=="contain"
    assert first.get_attribute("aria-label")=="Blue Bells"
    missing = page.locator('.ld-slot[data-id="org.test.snow"]')
    missing.locator(".ld-cover img").wait_for(state="detached")
    assert missing.locator(".ld-cover strong").inner_text()=="SI"
    # No other animation can own the handoff during a folder flight.
    page.locator(".dealing").wait_for(state="detached")
    assert light()=="case-light"
    first.evaluate("""tile=>{
        const shell=tile.querySelector('.ld-cart'), title=tile.querySelector('.ld-caption');
        const box=tile.getBoundingClientRect(), baseline=title.getBoundingClientRect().y;
        const check=(ok,msg)=>{if(!ok)throw Error(msg)};
        const cycle=shell.getAnimations().find(a=>a.animationName==='case-drift');
        check(cycle,'Idle motion missing');
        const {delay,duration}=cycle.effect.getTiming();
        check(delay>0 && duration>=6000,'Unexpected timing');
        cycle.pause();
        const poses=[];
        for (const phase of [0,.25,.5,.75,1]){
            cycle.currentTime=delay+duration*phase;
            const pose=new DOMMatrixReadOnly(getComputedStyle(shell).transform);
            check(pose.m33>.94,'Unreadable print');
            const face=shell.getBoundingClientRect();
            check(face.bottom<baseline && face.top>box.top,'Face out of bounds');
            check(tile.getBoundingClientRect().y===box.y && title.getBoundingClientRect().y===baseline,
                'Title or target moved');
            poses.push(pose);
        }
        check(poses[0].m31*poses[2].m31<0 && poses[1].m42<poses[3].m42,'Missing roll or lift');
        check(poses[0].toString()===poses[4].toString(),'Loop discontinuity');
    }""")
    assert missing.locator(".ld-cart").evaluate("e=>getComputedStyle(e).animationName")=="none"
    assert missing.locator(".ld-label").evaluate("e=>getComputedStyle(e,'::after').animationName")=="none"
    page.evaluate("receive('input','right')")
    assert first.locator(".ld-cart").evaluate("e=>getComputedStyle(e).animationName")=="none"
    assert missing.locator(".ld-cart").evaluate("e=>getComputedStyle(e).animationName")=="case-select, case-drift"
    for attr in ("data-dock-active","inert"):
        page.locator('#home').evaluate("(e,a)=>e.setAttribute(a,'')",attr)
        assert still(),attr
        page.locator('#home').evaluate("(e,a)=>e.removeAttribute(a)",attr)
        assert light()=="case-light"
    page.evaluate("pauseHome(true)")
    assert still()
    page.evaluate("pauseHome(false)")
    page.emulate_media(reduced_motion="reduce")
    assert still()
    page.emulate_media(reduced_motion="no-preference")
    page.locator(".drawer-rail").click()
    page.locator('.ld-folder[data-id="all"]').click()
    page.locator('.ld-cart[data-platform="Switch"]').wait_for()
    assert page.locator(".ld-grid .ld-cover strong").all_text_contents()==["IR","RD"]
    assert page.locator(".ld-grid .ld-caption span").all_text_contents()==["Ice River","Rain Dance"]
    assert page.locator(".ld-grid .ld-label svg").evaluate_all("els=>els.map(e=>e.dataset.pocket)")==["switch","three"]
    for change in ({"eco":True},{"animated":False},{"motion":False},
                   {"displayReading":{"hand":{"ring":1}}},{"displayReading":{"hand":{"still":1}}}):
        send("profile",{**prefs,**change})
        if not page.locator(".ld-grid .ld-slot").count():
            page.locator('.ld-folder[data-id="all"]').click()
        if change.get("animated") is False:
            page.locator(".dealing").wait_for(state="detached")
            assert light()=="case-light"
            assert page.locator(".ld-slot.chosen .ld-cart").evaluate(
                "e=>getComputedStyle(e).animationName.includes('case-drift')")
        else:
            assert still(), change
    assert not errors, errors
    browser.close()
    print("PASS Android icon, failed cover, console labels, selected lift, stable title, glint and motion preferences")
