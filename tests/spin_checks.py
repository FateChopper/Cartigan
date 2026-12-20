"""Check default/migrated idle settings and motion in the lower preview and native mode payload."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright,expect

preview=Path(sys.argv[1]).resolve()
index=Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,has_touch=True,viewport=dict(width=920,height=1080))
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_default_timeout(4000)
    page.clock.install()
    page.goto(preview.as_uri())
    page.locator('#sim-game').click()
    mat=page.frame(name='cartigan-playmat')
    panel=page.locator('#playmat')
    turn=mat.locator('#turn')
    veil=mat.locator('#veil')
    expect(turn).to_have_attribute('data-moving','')
    expect(mat.locator('#live h1')).to_have_text('Alpine Rush')
    def shot(name):
        if len(sys.argv)>2: panel.screenshot(path=Path(sys.argv[2])/(name+'.png'))
    shot('spin-front')
    page.clock.run_for(2040)
    shot('spin-tilt')
    front = mat.locator('#front')
    expect(front).to_be_visible()
    assert front.evaluate("""node => {
        const matrix = new DOMMatrix(getComputedStyle(node).transform);
        return matrix.a >= .97 && matrix.e > 0;
    }""")
    expect(mat.locator('#live h1')).to_have_text('Alpine Rush')
    page.clock.run_for(1710)
    expect(mat.locator('#front')).to_be_visible()
    expect(veil).not_to_have_class('dimmed')
    page.clock.fast_forward(1300)
    expect(veil).to_have_class('dimmed')
    expect(turn).not_to_have_attribute('data-moving','')
    veil.tap()
    expect(veil).not_to_have_class('dimmed')
    expect(turn).to_have_attribute('data-moving','')
    expect(mat.locator('#live')).to_be_visible()
    mat.locator('main').tap()
    expect(mat.locator('#full')).to_be_visible()
    expect(turn).not_to_have_attribute('data-moving','')
    page.close()
    page=browser.new_page(offline=True,has_touch=True,viewport=dict(width=920,height=1080))
    page.set_default_timeout(5000)
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
      JSON.stringify({companionTitles:{demo0:{level:3}},blackAfter:1,idleDim:true,boot:'Off',music:false,tourDone:true}))""")
    page.clock.install()
    page.goto(preview.as_uri())
    page.locator('#sim-game').click()
    mat=page.frame(name='cartigan-playmat')
    veil=mat.locator('#veil')
    expect(mat.locator('#live h1')).to_have_text('Alpine Rush')
    page.clock.fast_forward(5200)
    expect(veil).to_have_class('dimmed')
    assert abs(mat.evaluate("Number(document.body.style.getPropertyValue('--shade'))")-.97)<1e-6
    for tick in range(3):
        expect(veil).not_to_have_attribute('data-black','')
        page.clock.fast_forward(20050)
    expect(veil).to_have_attribute('data-black','')
    page.clock.fast_forward(1000)
    expect(veil).to_have_css('opacity','1')
    veil.tap()
    expect(veil).not_to_have_attribute('data-black','')
    expect(veil).not_to_have_class('dimmed')
    expect(mat.locator('#live')).to_be_visible()
    page.close()
    print('PASS timed lower-screen blackout, dim-first behavior and wake-only touch')
    print('PASS cover, front-facing tilt, 5 s dim, wake-only touch and artwork')
    page=browser.new_page(offline=True)
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.add_init_script("""window.Thor={buzz(){},send(method,payload){
      if(method==='mode')window.mode=JSON.parse(payload);
    }}""")
    page.goto(index.as_uri())
    for settings,delay,spin in [({},5,True),({'idleDelay':45},5,True),({'idleDelay':30},30,True),
                                 ({'idleDelay':45,'companionSpin':False},45,False),
                                 ({'eco':True},5,False),({'motion':False},5,False)]:
        actual=page.evaluate("""p=>{
          receive('profile',JSON.stringify({boot:'Off',tourDone:true,music:false,...p}));
          return [mode.idleDelay,mode.companionMotion];
        }""",settings)
        assert actual==[delay,spin],(settings,actual)
    levels=(3,5,8,10,12,15,18,20)
    for value in (*levels,0,1,7,21,-1,3.5,None,"3"):
        result=page.evaluate("""n=>{
          receive('profile',JSON.stringify({idleLevel:n,boot:'Off',tourDone:true,music:false}));
          return mode.idleLevel;
        }""",value)
        assert result==(value if value in levels else 15)
    for value in (0,1,3,5,15,999,-1,2,"1"):
        result=page.evaluate("""n=>{
          receive('profile',JSON.stringify({blackAfter:n,boot:'Off',tourDone:true,music:false}));
          return mode.blackAfter;
        }""",value)
        assert result==(value if value in (1,3,5,15) else 0)
    page.emulate_media(reduced_motion='reduce')
    assert not page.evaluate("""()=>{
      receive('profile','{"boot":"Off","tourDone":true}');
      return mode.companionMotion;
    }""")
    assert not errors,errors
    print('PASS 7 native mode payloads, migration, saved delay, opt-out, power saving and reduced motion')
    browser.close()
