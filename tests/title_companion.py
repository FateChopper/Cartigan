"""Exercise saved style selection, independent app profiles, bridge payloads and the Dual preview."""
from pathlib import Path
import os,sys
from playwright.sync_api import sync_playwright,expect

index=Path(__file__).resolve().parents[1]/'app/src/main/assets/index.html'
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,viewport=dict(width=920,height=1080))
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_default_timeout(4000)
    page.add_init_script('''if (window===top) localStorage.setItem("thorbit-r3",
        JSON.stringify({boot:"Off",tourDone:true,music:false,sfx:false}))''')
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    grid=page.frame(name='cartigan-preview')
    grid.locator('.ld-folder.chosen').first.click()
    grid.locator('.ld-slot.chosen').first.wait_for()
    grid.evaluate("act('details')")
    def choose(label):
        grid.locator('#sheet').get_by_text(label,exact=True).first.click()
    choose('Companion style')
    choose('System defaults')
    choose('Idle level')
    assert grid.evaluate("playmatSettings('demo0').level")==3
    assert grid.evaluate("playmatSettings('demo1').level")==15
    choose('Cartridge')
    choose('Rotation speed')
    assert grid.evaluate("playmatSettings('demo0').spinRate")==50
    assert grid.evaluate("playmatSettings('demo1').spinRate")==100
    choose('Dim after')
    choose('Dim after')
    choose('Dim after')
    choose('Fade to black')
    choose('Fade to black')
    assert grid.evaluate("playmatSettings('demo0').face")=='Cartridge'
    assert grid.evaluate("playmatSettings('demo0').delay")==30
    assert grid.evaluate("playmatSettings('demo0').blackAfter")==1
    assert grid.evaluate("playmatSettings('demo1').face")=='Spotlight'
    grid.evaluate("receive('input','b')")
    choose('Gallery')
    choose('Artwork motion')
    saved=grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).companionTitles")
    assert grid.evaluate("playmatSettings('demo0').spinRate")==50
    assert saved=={'demo0':{'face':'Gallery','still':True}}, saved
    choose('Idle level')
    choose('Idle level')
    assert grid.evaluate("playmatSettings('demo0').level")==5
    choose('Dim after')
    choose('Dim after')
    choose('Fade to black')
    choose('Rotation speed')
    choose('Rotation speed')
    assert grid.evaluate("playmatSettings('demo0').spinRate")==75
    assert grid.evaluate("playmatSettings('demo0').delay")==15
    assert grid.evaluate("playmatSettings('demo0').blackAfter")==0
    assert grid.evaluate("playmatSettings('demo1').delay")==5
    assert grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).companionTitles.demo0.blackAfter")==0
    choose('Fade to black')
    assert grid.evaluate("playmatSettings('demo0').blackAfter")==1
    assert grid.evaluate("playmatSettings('demo1').blackAfter")==0
    grid.evaluate("receive('input','b');receive('input','b')")
    page.locator('#sim-game').click()
    mat=page.frame(name='cartigan-playmat')
    expect(mat.locator('#live h1')).to_have_text('Alpine Rush')
    expect(mat.locator('#turn')).not_to_have_attribute('data-moving','')
    assert grid.evaluate("playmatSettings('demo0').face")=='Gallery'
    assert grid.evaluate("playmatSettings('demo1').face")=='Spotlight'
    page.locator('#sim-game').click()
    grid.evaluate("act('details')")
    choose('Companion style')
    choose('Reset for this title')
    assert grid.evaluate("playmatSettings('demo0').level")==3
    assert grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).companionTitles")=={}
    assert grid.evaluate("playmatSettings('demo0').face")=='Cartridge'
    choose('Companion style')
    choose('System defaults')
    choose('Reset for this system')
    assert grid.evaluate("playmatSettings('demo0').level")==15
    assert grid.evaluate("playmatSettings('demo0').face")=='Spotlight'
    page.close()

    for system,dual,face,still,timing,expected in [
      ('GBA',False,'Gallery',True,{'level':5,'delay':30,'blackAfter':3,'spinRate':75},{'face':'Gallery','still':True,'level':5,'delay':30,'blackAfter':3,'spinRate':75}),
      ('Android',False,'Cartridge',False,{'blackAfter':0},{'face':'Cartridge','still':False,'blackAfter':0}),
      ('GBA',True,'Spotlight',True,{'delay':15,'level':8},None),
      ('GBA',False,'Unknown','true',{'blackAfter':'0','delay':6,'level':'3'},None),
      ('Android',False,'',False,{},dict(face='Gallery',still=True,blackAfter=5,level=8)),
      ('Android',True,'',False,{},None)]:
        page=browser.new_page(offline=True,viewport=dict(width=620,height=540))
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.set_default_timeout(5000)
        page.add_init_script("""window.Thor={send(method,payload){
            if(method==='mode')window.mode=JSON.parse(payload);
            if(method==='launch')window.request=JSON.parse(payload);
        },buzz(){}};""")
        page.goto(index.as_uri())
        page.evaluate("""([system,dual,face,still,timing])=>{
            const id='sample.one';
            receive('profile',JSON.stringify({boot:'Off',motion:false,tourDone:true,music:false,
                companionSystems:system==='Android'&&!face?
                  {Android:{face:'Gallery',still:true,blackAfter:5,level:8,delay:'15'}}:{},
                companionFace:'Unsupported',pins:[id],dual:{[id]:dual},companionTitles:{[id]:{face,still,...timing}}}));
            receive('dual','true');
            receive(system==='Android'?'apps':'roms',JSON.stringify([{id,title:'One',system,uri:id}]));
        }""",[system,dual,face,still,timing])
        page.locator('.ld-pins button').first.click()
        page.wait_for_function('window.request')
        assert page.evaluate('mode.spotlight&&!mode.companionGallery')
        req=page.evaluate('request')
        assert req['dual']==dual and req.get('companion')==expected,req
        page.close()
    assert not errors,errors
    browser.close()
    print('PASS companion editor, reset, independent titles, app and ROM launches, dual release, malformed preferences')

