"""Check the lower screen against real frame sizes, long labels and app icons."""
from pathlib import Path
import os
from urllib.parse import quote

from playwright.sync_api import sync_playwright, expect

source=Path(__file__).resolve().parents[1]/'tools/playmat.html'
white='data:image/svg+xml,'+quote('<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80"><rect width="80" height="80" fill="white"/></svg>')
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for title,system,art in [
        ('Chronicles of the Lighthouse Keepers','Cartigan Originals',''),
        ('Personal Music Library & Radio','Android',white),
        ('Distant worlds '*12,'GameCube',white)
    ]:
        page=browser.new_page(offline=True,viewport=dict(width=424,height=369),reduced_motion='reduce')
        page.set_default_timeout(3000)
        page.goto(source.as_uri())
        page.evaluate("""game=>showPlaymat({...game,tools:true,labels:true,spotlight:true,dim:false,
            accent:'#00ab92',startedAt:Date.now()})""",dict(title=title,system=system,art=art))
        app=system=='Android'
        expect(page.locator('#live strong')).to_have_text('Now running' if app else 'Now playing')
        expect(page.locator('#apps-mark' if app else '#device-mark')).to_be_visible()
        expect(page.locator('#poster' if art and not app else '#beacon')).to_be_visible()
        for width,height in [(1240,1080),(352,306),(672,378),(424,369)]:
            page.set_viewport_size(dict(width=width,height=height))
            page.evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))')
            assert page.evaluate("""short=>{
                const el=s=>document.querySelector(s),box=s=>el(s).getBoundingClientRect();
                const h=el('#live h1'),line=parseFloat(getComputedStyle(h).lineHeight);
                return box('#live strong').right<box('#live time').left &&
                    box('#cart').bottom<=box('#live h1').top &&
                    h.clientHeight<=2*line+1 && (!short || h.scrollHeight<=h.clientHeight+1) &&
                    box('#live p').bottom<=box('#opener').top &&
                    box('#live h1').right<=innerWidth;
            }""",len(title)<60),(system,width,height)
        if app:
            page.locator('main').click()
            expect(page.locator('#full')).to_be_visible()
            expect(page.locator('#live')).to_be_hidden()
            page.locator('main').click()
            expect(page.locator('#live')).to_be_visible()
        page.close()
    browser.close()
    print('PASS lower-screen title fit, app icon, original scene, and bright poster at four sizes')
