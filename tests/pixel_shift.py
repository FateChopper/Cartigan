"""Verify lower-only physical-pixel offsets, 40 simulated minutes and first-touch wake."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

scene=Path(__file__).resolve().parents[1]/'tools/playmat.html'
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for dpr,face in [(1,'Cartridge'),(2,'Spotlight'),(2.5,'Gallery')]:
        page=browser.new_page(offline=True,has_touch=True,device_scale_factor=dpr,viewport=dict(width=424,height=369),
                              reduced_motion='reduce')
        errors=[]
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.clock.install()
        page.goto(scene.as_uri())
        page.evaluate("""face=>showPlaymat({tools:true,dim:true,delay:5,level:15,labels:true,startedAt:Date.now(),
            title:'System test',system:'3DS',spotlight:face==='Spotlight',gallery:face==='Gallery',
            art:'data:image/svg+xml,%3Csvg xmlns="http://www.w3.org/2000/svg" width="80" height="60"%3E%3Crect width="80" height="60" fill="red"/%3E%3C/svg%3E'})""",face)
        origin=page.evaluate("""()=>{
          window.position=()=>{
            const p=document.querySelector('#picture').getBoundingClientRect();
            const v=document.querySelector('#veil').getBoundingClientRect();
            if(v.x||v.y||v.width!==innerWidth||v.height!==innerHeight)throw Error('Moved dimming veil');
            return [Math.round(p.x*devicePixelRatio),Math.round(p.y*devicePixelRatio)];
          };
          return position();
        }""")
        assert origin==[0,0]
        page.clock.fast_forward(5100)
        veil=page.locator('#veil')
        expect(veil).to_have_class('dimmed')
        assert page.evaluate('position()')==[1,1]
        for n in range(2,122):
            page.clock.fast_forward(20001)
            expected=[a-abs((n+a)%(4*a)-2*a) for a in (6,5)]
            actual=page.evaluate('position()')
            assert actual==expected,(n,dpr,actual,expected)
        veil.tap(position={'x':1,'y':1})
        expect(veil).not_to_have_class('dimmed')
        assert page.evaluate('position()')==[0,0]
        expect(page.locator('#tools')).to_be_hidden()
        page.locator('#opener').tap()
        page.locator('#light').tap()
        page.clock.fast_forward(61000)
        assert page.evaluate('position()')==[0,0]
        expect(veil).not_to_have_class('dimmed')
        assert not errors,errors
        print('PASS',face,'DPR',dpr,'120 offsets, stationary veil, wake, recenter and Stay bright')
        page.close()
    browser.close()
