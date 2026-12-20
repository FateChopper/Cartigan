"""Exercise real CSS animation tracks and lifecycle across both packaged display surfaces."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright

matrix = """async () => {
  const layer=document.getElementById('tb-sky');
  const tracks=()=>layer.getAnimations({subtree:true});
  const cases=[
    ...Themes.names.map(theme=>[theme,'Auto']),
    ...Themes.wallpapers.filter(w=>w!=='Auto'&&w!=='Custom').map(w=>['Mint Waves',w])
  ];
  const check=(ok,label)=>{if(!ok)throw Error(label)};
  function moves(name){
    const loops=tracks().filter(a=>a.effect.getTiming().iterations===Infinity);
    check(loops.length>0&&loops.length<=20,name+' unbounded layer count '+loops.length);
    const sample=t=>loops.map(a=>{
      a.currentTime=t;
      const css=getComputedStyle(a.effect.target);
      return css.transform+'/'+css.opacity;
    }).join('|');
    check(sample(400)!==sample(3260),name+' no motion');
    const icons=[...layer.querySelectorAll('.live-icon')];
    check(icons.length>=4 && icons.length<=14,name+' icon budget');
    const matrices=t=>icons.map(icon=>{
      const [a]=icon.getAnimations();
      check(a&&a.effect.getTiming().iterations===Infinity,name+' icon not running');
      a.currentTime=t;
      return new DOMMatrixReadOnly(getComputedStyle(icon).transform);
    });
    const start=matrices(60000),end=matrices(61100);
    const deltas=start.map((m,i)=>[end[i].e-m.e,end[i].f-m.f,end[i].b-m.b]);
    check(deltas.every(([x,y,tilt])=>Math.hypot(x,y)>1 && Math.abs(tilt)>.0001),name+' frozen decoration');
    check(new Set(deltas.map(d=>d.map(n=>n.toFixed(1)).join('/'))).size>=3,name+' locked decoration timing');
    check(icons.every(icon=>icon.closest('#tb-sky') && !icon.closest('button')),name+' interactive control');
    Themes.pause(true);
    check(tracks().every(a=>a.playState==='paused'),name+' failed pause');
    Themes.pause(false);
    check(tracks().some(a=>a.playState==='running'),name+' failed resume');
  }
  for(const [theme,scene] of cases){
    Themes.apply(theme,'',scene,true);
    const svg=layer.firstElementChild;
    const name=theme+' / '+scene;
    check(svg?.tagName==='svg'&&!svg.outerHTML.includes('NaN'),name+' missing art');
    check(svg.viewBox.baseVal.width===(document.documentElement.dataset.screen==='lower'?1240:1920),name+' display');
    moves(name);
    Themes.apply(theme,'',scene,true);
    check(svg===layer.firstElementChild,name+' restarted');
    Themes.apply(theme,'',scene,false);
    check(!tracks().length,name+' off');
  }
  const url=URL.createObjectURL(new Blob(['<svg xmlns="http://www.w3.org/2000/svg" width="96" height="43"><rect width="96" height="43" fill="teal"/></svg>'],{type:'image/svg+xml'}));
  Themes.apply('Mint Waves','','Custom',true,url,24);
  const img=layer.querySelector('img');
  await img.decode();
  moves('Custom');
  check(img.src===url&&getComputedStyle(img).transform==='none'&&layer.style.getPropertyValue('--dim')==='0.24','photo crop/dim changed');
  Themes.apply('Mint Waves','','Custom',false,url,24);
  check(img===layer.querySelector('img')&&!tracks().length,'photo retained');
  URL.revokeObjectURL(url);
  Themes.apply('Mint Waves','','Auto',true);
  Object.defineProperty(document,'hidden',{configurable:true,value:true});
  document.dispatchEvent(new Event('visibilitychange'));
  check(layer.hidden&&!tracks().some(a=>a.playState==='running'),'motion while hidden');
  delete document.hidden;
  document.dispatchEvent(new Event('visibilitychange'));
  check(!layer.hidden&&tracks().length>0,'hidden resume');
  return cases.length+1;
}"""

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True,viewport=dict(width=880,height=1080),reduced_motion='no-preference')
    errors=[]
    page.on('pageerror',lambda error:errors.append(str(error)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
        JSON.stringify({boot:'Off',music:false,tourDone:true,animated:true,motion:true}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    home=page.frame(name='cartigan-preview')
    stage=page.frame(name='cartigan-stage')
    frames=(home,stage)
    for frame in frames:
        frame.wait_for_selector('#tb-sky svg')
        count=frame.evaluate(matrix)
        print('PASS',frame.name,count,'wallpaper choices, motion, reuse, still, custom photo and visibility')
    idle="!document.querySelector('#tb-sky').getAnimations({subtree:true}).some(a=>a.playState==='running')"
    for override in (dict(eco=True),dict(animated=False),dict(displayReading={'hand':{'still':1}})):
        home.evaluate("p=>receive('profile',JSON.stringify(p))",dict(boot='Off',music=False,tourDone=True,**override))
        for frame in frames:frame.wait_for_function(idle,timeout=4000)
    home.evaluate("receive('profile',JSON.stringify({music:false,tourDone:true,boot:'Off',swapped:true}))")
    for frame in frames:frame.wait_for_function('!('+idle+')',timeout=4000)
    page.emulate_media(reduced_motion='reduce')
    for frame in frames:frame.wait_for_function(idle,timeout=4000)
    assert not errors,errors
    browser.close()
print('PASS Eco, motion and scenery switches, display reading, screen swap and system reduced motion')
