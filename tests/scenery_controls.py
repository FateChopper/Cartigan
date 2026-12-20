"""Drive physical-screen choices, wallpaper clocks, instant theme edits and live effects."""
import os, sys, time
from pathlib import Path
from playwright.sync_api import sync_playwright,expect

matrix="""async()=>{
  const sky=document.getElementById('tb-sky');
  const src=URL.createObjectURL(new Blob(['<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80"></svg>'],{type:'image/svg+xml'}));
  const cases=Themes.names.map(t=>[t,'Auto']).concat(Themes.wallpapers.filter(w=>w!=='Auto').map(w=>['Mint Waves',w]));
  try{
    for(const [theme,w] of cases){
      const apply=(wallPace,density)=>Themes.apply(theme,'',w,true,w==='Custom'?src:'',24,false,
        {wallPace,upperIcons:density,lowerIcons:density});
      apply('Normal','All');
      if(w==='Custom')await sky.querySelector('img').decode();
      const root=sky.firstElementChild;
      const icons=sky.querySelectorAll('.live-icon').length;
      for(const [tempo,density,factor,count] of [['Slow','Half',.5,Math.ceil(icons/2)],['Lively','None',1.5,0],['Normal','All',1,icons]]){
        apply(tempo,density);
        if(root!==sky.firstElementChild)throw Error('Replaced artwork');
        const active=[...sky.querySelectorAll('.live-icon')].filter(x=>getComputedStyle(x).display!=='none');
        if(['pocket','moonlit'].includes(sky.dataset.landscape) && count){
          const lower=document.documentElement.dataset.screen==='lower';
          if(icons!==(lower?6:10))throw Error('Pocket Glass icon budget');
          for(const id of ['pg-cart','pg-console']){
            const art=sky.querySelector('.live-icon use[href="#'+id+'"]');
            if(!art||!active.includes(art.closest('.live-icon')))throw Error('Missing '+id);
            const a=art.closest('.live-icon').getAnimations()[0];
            const rect=sky.getBoundingClientRect();
            const positions=[];
            for(let t=0;t<12000;t+=500){
              a.currentTime=t;
              const box=art.getBoundingClientRect();
              if(box.left<rect.left-1||box.right>rect.right+1||box.width<rect.width*.04)throw Error('Clipped '+id);
              positions.push(box.top+box.height/2);
            }
            if(Math.max(...positions)-Math.min(...positions)<rect.height*.05)throw Error('Still '+id);
          }
        }
        const tracks=sky.getAnimations({subtree:true});
        if(active.length!==count||!tracks.length||tracks.some(a=>a.playbackRate!==factor)){
          throw Error([theme,w,tempo,density,count,active.length,tracks.map(a=>a.playbackRate)].join('/'));
        }
      }
    }
  }finally{
    URL.revokeObjectURL(src);
    Themes.apply('Mint Waves','','Auto',true);
  }
  return cases.length;
}"""

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page=browser.new_page(offline=True,viewport=dict(width=920,height=1080),reduced_motion='no-preference')
    page.set_default_timeout(5500)
    issues=[]
    page.on('pageerror',lambda e:issues.append(str(e)))
    page.add_init_script("""if(window===top)localStorage.setItem('thorbit-r3',
      JSON.stringify({boot:'Off',music:false,tourDone:true,animated:true}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    home=page.frame(name='cartigan-preview')
    stage=page.frame(name='cartigan-stage')
    def choose(label):
        home.locator('#sheet button').get_by_text(label,exact=True).first.click()
    def change(**kw):
        home.evaluate("p=>receive('profile',JSON.stringify(p))",dict(boot='Off',tourDone=True,music=False,**kw))
    def until(frame,script,arg=None):
        deadline=time.monotonic()+6
        while not frame.evaluate(script,arg):
            if time.monotonic()>=deadline:
                raise AssertionError([frame.name,script,arg,frame.evaluate("Themes.playback()")])
            time.sleep(.04)
    def inspect(frame,role,rate,density):
        until(frame,"""([role,rate,density])=>{
          const sky=document.getElementById('tb-sky');
          const tracks=sky.getAnimations({subtree:true});
          const icons=sky.querySelectorAll('.live-icon').length;
          const count=sky.querySelectorAll('.live-icon:not([data-quiet])').length;
          return document.documentElement.dataset.screen===role && tracks.length>0 &&
            tracks.every(a=>a.playbackRate===rate) &&
            count===(density==='All'?icons:density==='Half'?Math.ceil(icons/2):0);
        }""",arg=[role,rate,density])
        assert frame.evaluate("""[...document.getAnimations()].filter(a=>!a.effect.target?.closest('#tb-sky'))
          .every(a=>a.playbackRate===1)""")
    def saved():
        return home.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")
    for frame in [home,stage]:
        frame.locator('#tb-sky svg').first.wait_for()
        print('PASS',frame.name,frame.evaluate(matrix),'wallpapers across 3 speed and icon settings')
    change()
    home.evaluate("receive('input','start')")
    for label in ['Appearance','Wallpaper playback','Scenery speed','Slow','Upper icons','Half','Lower icons','None']:
        choose(label)
    inspect(home,'lower',.5,'None')
    inspect(stage,'upper',.5,'Half')
    assert (saved()['wallPace'],saved()['upperIcons'],saved()['lowerIcons'])==('Slow','Half','None')
    page.reload()
    home=page.frame(name='cartigan-preview')
    stage=page.frame(name='cartigan-stage')
    # Explicit profile reload avoids depending on browser-specific file storage behavior.
    change(wallPace='Slow',lowerIcons='None',upperIcons='Half',swapped=True)
    inspect(home,'upper',.5,'Half')
    inspect(stage,'lower',.5,'None')
    home.evaluate("receive('input','start')")
    for label in ['Change theme','Scenery speed','Lively','Lower icons','All']:
        choose(label)
    inspect(home,'upper',1.5,'Half')
    inspect(stage,'lower',1.5,'All')
    home.evaluate("receive('input','b')")
    assert (saved()['wallPace'],saved()['upperIcons'],saved()['lowerIcons'])==('Lively','Half','All')
    inspect(home,'upper',1.5,'Half')
    inspect(stage,'lower',1.5,'All')
    change(wallPace='invalid',lowerIcons='???',upperIcons='None',homeShapes='Off')
    inspect(home,'lower',1,'None')
    inspect(stage,'upper',1,'None')
    change(wallPace='Lively',wallCompat=True,lowerIcons='Half',upperIcons='None')
    inspect(home,'lower',1.5,'Half')
    inspect(stage,'upper',1.5,'None')
    for frame in [home,stage]:
        until(frame,"Themes.playback()==='Compatibility'")
        assert frame.evaluate("""Array.from(document.querySelectorAll('.live-icon[data-quiet]')).every(x=>!x.style.transform)""")
    def idle():
        for frame in [home,stage]:
            until(frame,"""Themes.playback()==='Paused'&&
              !document.getElementById('tb-sky').getAnimations({subtree:true}).length""")
    page.emulate_media(reduced_motion='reduce')
    idle()
    page.emulate_media(reduced_motion='no-preference')
    inspect(home,'lower',1.5,'Half')
    change(wallPace='Lively',eco=True,wallCompat=True)
    idle()
    assert not issues,issues
    browser.close()
print('PASS physical-panel swap, persistent theme controls, validation, compatibility, system motion and Eco')
