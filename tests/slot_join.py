"""Check both edges of the slot and a simulated Android bridge with stale messages."""
from pathlib import Path
import os, sys
from playwright.sync_api import sync_playwright, expect

index=(Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html').as_uri()
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    errors=[]
    page=browser.new_page(offline=True, viewport=dict(width=864,height=1080))
    page.set_default_timeout(6500)
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem("thorbit-r3",
        JSON.stringify({theme:'Mint Waves',boot:'Off',tourDone:true,music:false,sfx:false}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid=page.frame(name='cartigan-preview')
    stage=page.frame(name='cartigan-stage')
    stage.wait_for_selector('.folio')
    grid.evaluate("receive('input','a')")
    stage.wait_for_selector('.ld-model .ld-cover img')
    for swapped in [False,True]:
        if swapped:
            page.locator('#swap').click()
            stage.wait_for_selector('[data-screen=lower]')
        grid.locator('#toast').wait_for(state='hidden')
        page.evaluate("""()=>{
            const rect=()=>Array.from(document.querySelector('#grid').contentDocument.querySelectorAll('.ld-slot'),
                x=>[x.dataset.id,x.offsetTop,x.offsetLeft,x.offsetWidth,x.offsetHeight]);
            window.positions=rect;
            window.before=rect();
            const grid=document.querySelector('#grid').contentWindow;
            grid.receive('input','a');
        }""")
        # Read one real frame, before the 2.6s fail-safe can expire.
        page.wait_for_function("""()=>{
            const grid=document.querySelector('#grid').contentDocument;
            const lip=grid.querySelector('.slot-receiver .slot-lip');
            return lip&&Number(getComputedStyle(lip).opacity)>.99;
        }""")
        readings=page.evaluate("""()=>{
            if(JSON.stringify(before)!==JSON.stringify(positions()))throw Error('Grid moved');
            return ['#stage','#grid'].map(id=>{
                const host=document.querySelector(id),doc=host.contentDocument;
                const lip=doc.querySelector('.slot-lip'),box=lip.getBoundingClientRect();
                const frame=host.getBoundingClientRect();
                return [frame.left+box.left,box.width,box.top,box.bottom-host.clientHeight,
                  doc.querySelectorAll('.slot-lip').length,getComputedStyle(lip).pointerEvents];
            });
        }""")
        a,b=readings
        assert abs(a[0]-b[0])<2 and abs(a[1]-b[1])<2,readings
        for upper,values in ((not swapped,a),(swapped,b)):
            assert (values[3]>0 if upper else values[2]<0) and values[4:]==[1,'none'],values
        expect(grid.locator('#toast')).to_contain_text('Preview only')
        expect(grid.locator('.slot-receiver')).to_have_count(0)
    page.close()

    page=browser.new_page(offline=True,viewport=dict(width=624,height=544))
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.calls=[];
      window.Thor={send(method,data){
          const p=JSON.parse(data);calls.push(method);
          if(method==='scene'&&p.insertion)window.slot=p.insertion;
      },buzz(){}};
      window.count=()=>document.querySelectorAll('.slot-receiver').length;
      window.sendSlot=(id,width=288,at=Date.now())=>receive('stageSlot',JSON.stringify([id,width,at]));
    """)
    page.goto(index)
    page.evaluate("""()=>{
      receive('profile',JSON.stringify({boot:'Off',tourDone:true,music:false,sfx:false}));
      receive('dual','true');
      receive('roms',JSON.stringify([{id:'One',uri:'sample',title:'One',system:'GBA'}]));
      receive('input','a');receive('input','a');
    }""")
    page.wait_for_function('window.slot')
    assert page.evaluate("""()=>{
      sendSlot('stale');sendSlot(slot,99999);sendSlot(slot,240,Date.now()-1200);
      if(count())return false;
      sendSlot(slot);sendSlot(slot);
      return count()===1&&!calls.includes('launch');
    }""")
    page.emulate_media(reduced_motion='reduce')
    expect(page.locator('.slot-receiver')).to_have_count(0)
    assert page.evaluate("""()=>{
      sendSlot(slot);
      receive('pause','');
      return !count()&&!calls.includes('launch');
    }""")
    page.emulate_media(reduced_motion='no-preference')
    assert page.evaluate("""()=>{
      sendSlot(slot);receive('stageSeated',slot);
      return !count()&&!calls.includes('launch');
    }""")
    assert not errors,errors
    browser.close()
    print('PASS shared slot on both physical edges, geometry, stale and late signals, pause and motion opt-out')
