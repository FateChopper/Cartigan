"""Measure the actual folder caption exchange, including duplicate pending artwork."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for w,h in [(980,1240),(320,568)]:
        page=browser.new_page(offline=True,viewport={'width':w,'height':h})
        page.add_init_script("""if(self===top)localStorage.setItem('thorbit-r3',
            JSON.stringify({boot:'Off',tourDone:true,music:false}))""")
        page.goto(Path(sys.argv[1]).resolve().as_uri())
        frame=page.frame(name='cartigan-stage')
        frame.wait_for_selector('.folio')
        frame.evaluate("""async()=>{
          const plaque=document.querySelector('.plaque'),count=document.querySelector('#subtitle');
          const check=(ok,why)=>{if(!ok)throw new Error(why);};
          const tracks=()=>plaque.getAnimations({subtree:true});
          const data=i=>({folder:true,title:'A long folder name for testing '+i,folderCount:99999,
            hubKey:'set:'+i,index:i,total:6,spin:true});
          const sample=(direction)=>{
            const a=tracks();
            check(a.length===2,'Expected two tracks, saw '+a.length);
            let x,y;
            for(const ms of [0,70,155,235]){
              for(const track of a){track.pause();track.currentTime=ms;}
              const r=plaque.getBoundingClientRect(),s=count.getBoundingClientRect();
              check(r.left>=0&&s.right<=innerWidth+.1&&r.bottom<=innerHeight+.1,'Caption clipped');
              check(getComputedStyle(plaque).opacity==='1'&&getComputedStyle(count).opacity==='1','Faded');
              if(y!==undefined)check(r.y===y,'Baseline shifted');
              if(x!==undefined)check((x-r.x)*direction>=0,'Wrong direction');
              if(ms===0)check((r.left+r.width/2-innerWidth/2)*direction>0,'No offset');
              if(ms===235)check(Math.abs(r.left+r.width/2-innerWidth/2)<1,'Failed to settle');
              x=r.x;y=r.y;
            }
          };
          showHero({...data(0),spin:false});
          showHero(data(1));sample(1);
          const first=tracks()[0];
          showHero({...data(1),battery:78});
          check(tracks()[0]===first,'Status restarted header');
          showHero({...data(1),folderCount:77});
          check(!tracks().length,'Count-only change moved header');
          showHero(data(0));sample(-1);
          showHero(data(5));sample(-1);
          showHero(data(0));sample(1);
          pauseHero(true);check(!tracks().length,'Pause');pauseHero(false);
          showHero({...data(1),labels:false});check(!tracks().length,'Hidden');
          showHero({...data(2),transition:'Off'});check(!tracks().length,'Disabled');
          const old=HTMLImageElement.prototype.decode;
          try{
            let release;
            HTMLImageElement.prototype.decode=()=>new Promise(resolve=>release=resolve);
            const request={...data(3),arts:['data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==']};
            showHero(request);showHero(request);
            release();
            for(let i=0;i<8;i++)await Promise.resolve();
            sample(1);
          }finally{HTMLImageElement.prototype.decode=old;}
        }""")
        page.emulate_media(reduced_motion='reduce')
        assert frame.evaluate("""()=>{
          showHero({folder:true,hubKey:'other',title:'Other',index:4,folderCount:1});
          return document.querySelector('.plaque').getAnimations({subtree:true}).length===0;
        }""")
        page.close()
    browser.close()
    print('PASS forward, reverse, wrap, repeat during decode, visibility, baseline and reduced motion')
