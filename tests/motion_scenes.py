"""Check Cartigan's paired illustrated intros and idle animation cleanup.

Run with a bundled Dual HTML file as the sole argument.
"""
import os
from pathlib import Path
import sys

from playwright.sync_api import sync_playwright


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv("CHROME"))
    page = browser.new_page(viewport={"width": 850, "height": 1080})
    errors = []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    page.frame(name="cartigan-preview").evaluate("""localStorage.setItem("thorbit-r3",
      JSON.stringify({boot:"Off",tourDone:true,motion:true,animated:true,eco:false,
      music:false,wallpaper:"Cloud Harbor",swapped:false}))""")
    page.reload()
    grid = page.frame(name="cartigan-preview")
    stage = page.frame(name="cartigan-stage")
    stage.wait_for_selector("#tb-sky .tb-cloud")
    sky = 'document.querySelector("#tb-sky").getAnimations({subtree:true})'
    assert stage.evaluate(sky + '.some(a=>a.effect.getTiming().iterations===Infinity)')
    stage.evaluate("pauseHero(true)")
    assert stage.evaluate(sky + '.every(a=>a.playState==="paused")')
    stage.evaluate("pauseHero(false)")
    assert stage.evaluate(sky + '.every(a=>a.playState==="running")')
    stage.evaluate(sky + '.forEach(a=>a.currentTime=65000)')
    assert stage.evaluate(sky + '.some(a=>a.playState==="running" && a.currentTime>=65000)')
    for name in ["Cloudlift", "Prism", "Tidepool", "Daytrip", "Night train", "Twin light", "Sea glass", "First click"]:
        stage.evaluate("name=>{Motion.boot(name,Date.now()-820,'upper')}", name)
        assert stage.locator("[data-opening] .word").count() == 1
        if name in ("Daytrip", "Night train"):
            assert stage.locator("[data-opening] .express").count() == 1
            assert stage.locator("[data-opening] .ticket").count() == 0
        stage.evaluate("Motion.position('lower')")
        assert stage.locator("[data-opening] .word").count() == 0
        if name in ("Daytrip", "Night train"):
            assert stage.locator("[data-opening] .ticket").count() == 1
            assert stage.locator("[data-opening] .express").count() == 0
        assert stage.evaluate("""[...document.querySelector('[data-opening]')
            .getAnimations({subtree:true})].every(a=>a.currentTime>=820)""")
        stage.evaluate("Motion.skip()")
        assert stage.locator("[data-opening]").count() == 0
    for name in ["Flipbook", "Fan", "Postcard", "Glide"]:
        assert grid.evaluate("""name=>{
          Motion.transition(name,'open');
          const tray=document.querySelector('#home .ld-tray')||document.getElementById('home');
          const animations=tray.getAnimations();
          Motion.skip();
          return animations.length>0&&animations.every(a=>a.playState==='idle');
        }""", name)
    for wallpaper in ("Sakura Local", "Lantern Line"):
        stage.evaluate("name=>Themes.apply(name, '', name, true)", wallpaper)
        stage.wait_for_selector("#tb-sky .tb-train", state="attached")
        assert stage.evaluate(sky + ".some(a=>a.animationName==='station-arrival')")
        stage.evaluate("pauseHero(true)")
        assert stage.evaluate(sky + '.every(a=>a.playState==="paused")')
        stage.evaluate("pauseHero(false)")
    page.emulate_media(reduced_motion="reduce")
    assert stage.evaluate(sky + '.length') == 0
    for name in ["Cloudlift", "Prism", "Tidepool", "Daytrip", "Night train", "Twin light", "Sea glass", "First click"]:
        stage.evaluate("name=>{Motion.boot(name)}",name)
        assert stage.locator("[data-opening]").count() == 0
    page.emulate_media(reduced_motion="no-preference")
    grid.evaluate("""localStorage.setItem('thorbit-r3',JSON.stringify({
      boot:'Cloudlift',tourDone:true,animated:true,eco:true,wallpaper:'Cloud Harbor'
    }))""")
    page.reload()
    stage = page.frame(name="cartigan-stage")
    stage.wait_for_selector("#tb-sky .tb-cloud")
    assert stage.evaluate(sky + '.length') == 0
    assert page.frame(name="cartigan-preview").locator("[data-opening]").count() == 0
    assert not errors, errors
    print("Paired clocks, continuous ambience, transitions, reduced motion and Eco passed")
    browser.close()
