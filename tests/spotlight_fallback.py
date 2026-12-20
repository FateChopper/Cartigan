"""Run the standalone companion with fake covers. Optional capture folder in argv[1]."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os
import sys

source = Path(__file__).resolve().parents[1]/'tools/playmat.html'
out = Path(sys.argv[1]) if len(sys.argv)>1 else None
if out:
    out.mkdir(parents=True,exist_ok=True)
bad = 'data:image/png;base64,AAAA'
valid = 'data:image/svg+xml,%3Csvg%20xmlns="http://www.w3.org/2000/svg"%20width="88"%20height="100"%3E%3Crect%20width="88"%20height="100"%20fill="red"/%3E%3C/svg%3E'
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for name,w,h,art,poster,dark in [
        ('missing',424,369,'','',False),('broken-night',424,369,bad,'',True),
        ('thor',1240,1080,'','',False),('broken-poster',352,306,valid,bad,True),
        ('landscape',672,378,'','',False),('valid',424,369,valid,'',False)]:
        page=browser.new_page(offline=True,viewport=dict(width=w,height=h),reduced_motion='reduce')
        page.set_default_timeout(4000)
        errors=[]
        page.on('pageerror',lambda err:errors.append(str(err)))
        page.goto(source.as_uri())
        page.evaluate("""mock=>showPlaymat({...mock,startedAt:Date.now()-83*60000,
            tools:true,labels:true,spotlight:true,gallery:false,dim:false})""",
            dict(title='Horizon Coast',system='GameCube',art=art,poster=poster,dark=dark,
                 accent='#8172d6' if dark else '#158b82'))
        expect(page.locator('#live h1')).to_have_text('Horizon Coast')
        expect(page.locator('#live p')).to_have_text('GameCube')
        expect(page.locator('#elapsed-live')).to_have_text('1:23')
        expect(page.locator('#live')).to_be_visible()
        expect(page.locator('#cart')).to_be_visible()
        if name=='valid':
            expect(page.locator('#poster')).to_be_visible()
            expect(page.locator('#beacon')).to_be_hidden()
        else:
            expect(page.locator('#beacon')).to_be_visible()
            expect(page.locator('#poster')).to_be_hidden()
            assert page.locator('#beacon polygon').count()>=12
            assert page.evaluate("""()=>{
                const box=s=>document.querySelector(s).getBoundingClientRect();
                return box('#live footer').bottom<=box('#opener').top &&
                    box('#live header').bottom<=box('#live footer').top &&
                    box('#beacon').width===innerWidth;
            }"""), name
            if out: page.screenshot(path=out/(name+'.png'))
            page.locator('main').click()
            expect(page.locator('#beacon')).to_be_visible()
            expect(page.locator('#live')).to_be_hidden()
            expect(page.locator('#cart')).to_be_hidden()
            page.locator('#opener').click()
            page.locator('#artwork').click()
            expect(page.locator('#live')).to_be_visible()
        assert not errors,errors
        print('PASS',name,flush=True)
        page.close()
    browser.close()
