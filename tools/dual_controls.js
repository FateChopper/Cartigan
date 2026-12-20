// No bridge, profile writes or device actions. Discard everything on close.
(()=>{
  const Sound={play(){},unlock(){}};
  __KEYBOARD__
  const dialog=document.querySelector('#console-demo');
  const body=document.querySelector('#demo-body');
  const back=document.querySelector('#demo-back');
  const open=document.querySelector('#sim-setup');
  const icons=[
    'M3 5h18v14H3zM7 9h.1M12 9h.1M17 9h.1M7 12h.1M12 12h.1M17 12h.1M9 15h6',
    'M3 8h3m6 0h9M3 16h9m6 0h3M12 8a3 3 0 1 1-6 0 3 3 0 0 1 6 0M18 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0',
    'M20 14A9 9 0 0 1 10 3a9.25 9.25 0 1 0 10 11ZM15 4h6l-6 6h6',
    'M3 10v4m4-8v12m5-15v18m5-14v10m4-7v4'
  ];
  const cards=['Keyboard','Buttons & volume','Sleep & standby','Audio DSP'];
  const labels=['Input and typing','AYN and media','Lock and timer','Output presets'];
  const outputs={speaker:'Thor speakers',wired:'Wired headphones',bluetooth:'Bluetooth',usb:'USB audio',hdmi:'TV / HDMI'};
  const mixes=['Bypass','Clarity','Warm','Late night','Bass focus','Game detail','Soft highs','Arcade'];
  let prefs,tick,leave;
  function reset(){
    clearInterval(tick);
    ThorKeys.reset();
    body.replaceChildren();
  }
  function view(title,parent){
    reset();
    leave=parent;
    document.querySelector('#demo-name').textContent=title;
    back.hidden=!parent;
    body.className='';
    body.scrollTop=0;
  }
  function element(tag,text,parent=body){
    const node=document.createElement(tag);
    node.textContent=text;
    parent.append(node);
    return node;
  }
  function row(label,value,action){
    const button=element('button','');
    element('span',label,button);
    element('small',value,button);
    button.onclick=action;
    return button;
  }
  function home(index=0){
    view('Console controls',prefs.inNative?()=>nativeHome(2):null);
    body.className='demo-cards';
    cards.forEach((label,n)=>{
      const key=row(label,labels[n],()=>detail(n));
      key.insertAdjacentHTML('afterbegin','<svg aria-hidden="true" viewBox="0 0 24 24"><path d="'+icons[n]+'"/></svg>');
      if(index===n)key.focus();
    });
    const startup=row('Display report','Native Home & WebView',()=>report());
    startup.className='demo-report';
    startup.insertAdjacentHTML('afterbegin','<svg aria-hidden="true" viewBox="0 0 24 24"><rect x="3" y="2" width="18" height="9" rx="2"/><rect x="4" y="14" width="16" height="8" rx="2"/></svg>');
    if(index===4)startup.focus();
  }
  const nextStart=()=>prefs.nativeHome?'Native Home':'Full library';
  function report(index=0){
    const close=()=>home(4);
    view('Display report',close);
    element('p','On Thor, open Settings → Displays & controls → Display report. The actual report includes WebView diagnostics. This preview cannot read Android.');
    element('strong','Next startup · '+nextStart()).className='demo-next';
    row('Close','No change',close);
    row(prefs.nativeHome?'Start with full library':'Start with Native Home','Preview only',()=>{
      prefs.nativeHome=!prefs.nativeHome;
      report(2);
    });
    row('Preview next startup',nextStart(),()=>{
      prefs.inNative=false;
      if(prefs.nativeHome)nativeHome();
      else fullLibrary(false);
    });
    element('p','Native Home opens apps, saved games and controls without loading the full WebView library. Close this preview to reset.');
    body.querySelectorAll('button')[index].focus();
  }
  function fullLibrary(once){
    const exit=once?()=>nativeHome(3):()=>report(2);
    view('Full library',exit);
    element('p',once?'Opening the full library once keeps your startup choice.':'The full library uses Android WebView to show folders, artwork and themes.');
    row('Return to setup','Next · '+nextStart(),exit).focus();
    row('Open full preview','End simulation',()=>dialog.close());
  }
  function samples(games,index=0){
    const exit=()=>nativeHome(games?1:0);
    view(games?'Browse games':'Open apps',exit);
    element('p',games?'Sample cartridges only. No SD card is read.':'Example apps only. Nothing on your device is opened.');
    const items=games?['Alpine Rush','Ember Vale','Orbital Drift']:['Clock','Files','Calculator'];
    items.forEach((title,i)=>row(title,games?'Demo game':'Demo app',()=>{
      const up=()=>samples(games,i);
      view(title,up);
      element('p',games?'On Thor, Cartigan checks the saved file before handing it to your player.':'On Thor, this opens an installed app.');
      row('Back to list','Preview only',up).focus();
    }));
    body.querySelectorAll('button')[index].focus();
  }
  function nativeHome(index=0){
    const exit=()=>{prefs.inNative=false;report(2);};
    view('Native Home',exit);
    body.className='demo-native';
    element('p','On Thor this startup skips WebView. '+(prefs.ayn?
      'With access enabled, AYN opens Console controls while Native Home is in front.':
      'Change startup in Console controls → Display report.'));
    row('Open apps','Examples',()=>samples(false));
    row('Browse games','Examples',()=>samples(true));
    row('Console controls',prefs.ayn?'AYN shortcut':'Setup',()=>{prefs.inNative=true;home();});
    row('Open full library once','Keep startup',()=>fullLibrary(true));
    row('Android Home settings','Help',()=>{
      const up=()=>nativeHome(4);
      view('Android Home settings',up);
      element('p','Android chooses the default Home app. Cartigan’s startup setting only changes which Cartigan screen opens.');
      row('Back to Native Home','Preview only',up).focus();
    });
    body.querySelectorAll('button')[index].focus();
  }
  function detail(n,selected=0){
    view(cards[n],()=>home(n));
    const note=element('p',[
      'On Android, enable Cartigan keyboard in Settings, then choose it in the picker.',
      'On the Thor, each option needs your permission in Android Accessibility.',
      'Sleep requires Android Accessibility. This timer only counts down in the preview.',
      'Try a mix for each output. On Android, audio processing works with compatible players.'
    ][n]);
    const button=(label,value,action)=>{
      const index=body.querySelectorAll('button').length;
      return row(label,value,()=>action(index));
    };
    function consent(label,hint,prompt,apply){
      button(label,hint,i=>{
        const cancel=()=>detail(n,i);
        view(label,cancel);
        element('p',prompt);
        row('Cancel','',cancel).focus();
        row(label==='Lock now'?'Lock now':'Continue','Simulation only',()=>apply(i));
      });
    }
    function choice(key,on,off,hint,prompt){
      if(prefs[key]){
        button(off,'On',i=>{
          prefs[key]=false;
          if(key==='sleep'){prefs.until=0;prefs.pause=false;}
          detail(n,i);
        });
      }else consent(on,hint,prompt,i=>{prefs[key]=true;detail(n,i);});
    }
    function info(label,hint,text){
      button(label,hint,()=>{
        note.textContent=text;
        body.scrollTop=0;
      });
    }
    if(n===0){
      info('Keyboard settings','Step 1','Enable Cartigan under Android’s on-screen keyboards. This preview cannot open system settings.');
      info('Switch keyboard','Step 2','Select Cartigan keyboard from the Android picker to use it in other apps.');
      button('Try typing','Sample field',i=>{
        const exit=()=>detail(n,i);
        view('Try typing',exit);
        ThorKeys.open(body,'Sample text','',exit,exit,'Sample only. Text clears when you leave.');
      });
      button('Lower screen',prefs.lower?'When paired':'Off',i=>{
        prefs.lower=!prefs.lower;
        detail(n,i);
      });
      info('Physical keyboard','Show keys','If keys stay hidden, turn on Show on-screen keyboard in Android’s physical keyboard settings.');
    }else if(n===1){
      choice('ayn','Use AYN shortcut','Restore AYN button','Quick or controls',
        'This would replace Android’s shortcut. In Cartigan, AYN opens Quick in the full library or Console controls on Native Home.');
      choice('volume','Use Cartigan volume','Restore Android volume','Rocker',
        'Use the media volume meter in other apps? Calls and the lock screen keep Android controls.');
    }else if(n===2){
      choice('sleep','Enable sleep controls','Disable sleep controls','Lock and timer',
        'Allow Cartigan to lock Android on request and show the last standby duration and battery change?');
      if(prefs.sleep){
        if(prefs.until>Date.now()){
          const display=button('Cancel sleep timer','',()=>{prefs.until=0;detail(n);}).querySelector('small');
          function update(){
            const s=Math.ceil((prefs.until-Date.now())/1000);
            if(s<=0){
              prefs.until=0;
              detail(n);
              body.querySelector('p').textContent='Timer finished. This preview keeps Android awake.';
            }else display.textContent=Math.floor(s/60)+':'+String(s%60).padStart(2,'0');
          }
          tick=setInterval(update,1000);
          update();
        }
        consent('Lock now','Turn screen off','In Android, use the power button to wake and unlock the Thor.',()=>{
          prefs.until=0;
          detail(n);
          body.querySelector('p').textContent='Preview complete. Android stays awake.';
        });
        choice('pause','Pause on screen off','Keep media playing','Media',
          'Send a media pause when the screen turns off? Waking the device won’t resume playback.');
        for(const min of [5,15,30,60,90,120]){
          consent('Sleep in '+min+' min',prefs.until>Date.now()?'Replace timer':'Set timer',
            'Lock Android in '+min+' minutes? Closing this preview cancels the simulated timer.',()=>{
              prefs.until=Date.now()+min*60000;
              detail(n,1);
            });
        }
      }
    }else{
      choice('audio','Enable EQ','Turn off EQ','Audio sessions',
        'Use Cartigan’s equalizer in compatible apps? This demonstration changes only the preset labels.');
      for(const [key,label] of Object.entries(outputs)){
        const value=prefs[key]||'Bypass';
        button(label,value,i=>{
          const options=key==='speaker'?['Thor speakers',...mixes.slice(1),'Bypass']:mixes;
          prefs[key]=options[(options.indexOf(value)+1)%options.length];
          detail(n,i);
        });
      }
    }
    if(n===1||n===2)info('Android accessibility','Setup',
      'On Android, enable Cartigan · AYN, volume & sleep. Each feature is controlled separately.');
    body.querySelectorAll('button')[selected].focus();
  }
  let origin;
  function showSetup(startup){
    if(dialog.open)return;
    origin=startup||open;
    prefs={lower:true,speaker:'Thor speakers'};
    dialog.showModal();
    if(startup)report();
    else home();
  }
  open.onclick=()=>showSetup(false);
  window.previewStartup=button=>showSetup(button);
  document.querySelector('#demo-exit').onclick=()=>dialog.close();
  back.onclick=()=>leave?.();
  dialog.oncancel=e=>{if(leave){e.preventDefault();leave();}};
  dialog.onclose=()=>{
    if(dialog.open)return;
    reset();prefs=null;leave=null;
    (origin?.isConnected?origin:open).focus({preventScroll:true});
    origin=null;
  };
  // Stop outer preview shortcuts before they reach the launcher.
  window.addEventListener('keydown',event=>{
    if(!dialog.open)return;
    event.stopImmediatePropagation();
    if(event.key==='Escape'){
      event.preventDefault();
      if(!event.repeat){
        if(leave)leave();
        else dialog.close();
      }
      return;
    }
    if(ThorKeys.physical(event))return;
    const step=body.classList.contains('demo-cards')?2:1;
    const delta={ArrowDown:step,ArrowUp:-step,ArrowLeft:-1,ArrowRight:1}[event.key];
    if(!delta)return;
    event.preventDefault();
    const list=[...body.querySelectorAll('button')];
    const index=list.indexOf(document.activeElement);
    let next=index<0?0:(index+delta+list.length)%list.length;
    if(step===2&&index>=0){
      if(event.key==='ArrowDown')next=[2,3,4,4,0][index];
      if(event.key==='ArrowUp')next=[4,4,0,1,2][index];
    }
    list[next].focus();
  },true);
})();
