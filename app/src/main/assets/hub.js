window.Hub=(()=>{
  'use strict';
  function create({standby,saveMusic,quickMotion,consoleControls,field,searchLibrary,games,playTitle,quickFolders,musicRoom,requestTop,highlight,tv,paired,docked,profile,apps,menu,send,close,preferences,native,say,settings,service,lounge,library}){
    const installed=(...ids)=>apps().find(a=>ids.includes(a.id));
    const run=(command,value)=>{if(native)close();send(command,{value});};
    // The bell opens the secure native feed without copying its contents.
    // Android notification bodies never enter this document or the preview.
    const glyphs=[
      'M2 8Q12-.5 22 8M5.5 12Q12 6.4 18.5 12M8.7 15.8Q12 13 15.3 15.8M11.6 19.7a.4.4 0 1 1 .8 0a.4.4 0 1 1-.8 0',
      'M5 6l13 12-6 4V2l6 4L5 18',
      'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0M8 12h8',
      'M5 4h14q2 0 2 2v9q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM8 21h8',
      'M3 5q0-1 1-1h5l3 3h8q1 0 1 1v10q0 2-2 2H5q-2 0-2-2ZM4 10h16',
      'M3 6h7m5 0h6M3 17h3m6 0h9M10 6a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M6 17a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
      'M5 5h14q2 0 2 2v10q0 2-2 2H5q-2 0-2-2V7q0-2 2-2ZM10 9l5 3-5 3Z',
      'M5 18Q0 5 21 3Q22 20 8 19M3 22l12-12',
      'M9 17V5l11-2v12M9 9l11-2M9 17a3 3 0 1 1-6 0a3 3 0 1 1 6 0M20 15a3 3 0 1 1-6 0a3 3 0 1 1 6 0',
      'M7 8a5 5 0 1 0 10 0a5 5 0 1 0-10 0M3 21Q12 9 21 21',
      'M6 3h12v6a6 6 0 0 1-12 0zM6 6H2q0 6 5 6M18 6h4q0 6-5 6M12 15v6M7 21h10',
      'M9.6 2h4.8l.75 2.8 1.8 1 2.8-.6 2.4 4.1-2 2v1.4l2 2-2.4 4.1-2.8-.6-1.8 1-.75 2.8H9.6l-.75-2.8-1.8-1-2.8.6-2.4-4.1 2-2v-1.4l-2-2 2.4-4.1 2.8.6 1.8-1ZM8.5 12a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0-7 0'
    ];
    const sheet=()=>document.getElementById('sheet');
    const active=()=>sheet().querySelector('section.cq');
    const svg=path=>'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="'+path+'"/></svg>';
    const banks=['Connections','Console','Library'];
    const bell='M4 17h16l-2-3V9a6 6 0 0 0-12 0v5zm6 3q2 2 4 0M12 2V1';
    let lastCount=-1;
    function alertCount(value){
      const q=active();
      lastCount=q&&!tv()&&!docked()?Number(value):-1;
      const badge=q?.querySelector('.cq-bell small');
      if(!badge)return;
      badge.textContent=lastCount>=0?String(Math.min(99,lastCount))+(lastCount>99?'+':''):'';
      badge.hidden=lastCount<0;
      badge.parentElement.setAttribute('aria-label',lastCount>=0?'Notifications · '+lastCount+' active':'Notifications');
    }
    // Hardware values arrive asynchronously. Keep their labels visible even when
    // color and animation are disabled. Only true in-panel toggles are pressed.
    function status(button,label){
      const state=label==='On'?'on':label==='Off'?'off':
        (label==='Starting'||label==='Stopping')?'pending':'link';
      button.dataset.status=state;
      button.querySelector('small').textContent=label;
    }
    function states(data){
      const q=active();if(!q||!q.querySelectorAll)return;
      const [wifi,dnd]=String(data).split('|'),keys=q.querySelectorAll('.cq-controls button');
      for(const [n,state] of [[0,wifi],[2,dnd]]){
        if(!keys[n])continue;
        if(['On','Off','Starting','Stopping'].includes(state)){
          status(keys[n],state);
          keys[n].title=state+' · Open Android settings';
        }
      }
    }
    // This is a Quick page too. Its display stays attached until Open or Back.
    function jump(back,step){
      const library=quickFolders();
      if(!library?.items.length)return say('Finish arranging your folders first');
      let selected=library.key;
      function browse(by){
        const list=quickFolders()?.items;
        if(!list?.length)return back();
        const at=Math.max(0,list.findIndex(item=>item.key===selected));
        const index=(at+by+list.length)%list.length;
        selected=list[index].key;
        const rows=[-1,0,1].map(delta=>{
          const slot=(index+delta+list.length)%list.length;
          return [list[slot].label,()=>{if(active()===page)delta?browse(delta):open();},slot];
        });
        function open(){
          if(active()!==page)return;
          const target=quickFolders()?.items.findIndex(item=>item.key===selected);
          if(!(target>=0))return back();
          close();
          window.act('folder',target);
        }
        const page=menu('Jump to folder',rows.map(([label,action])=>[label,action]),back,1);
        page.classList.add('cq','cq-jump');
        if(quickMotion())page.classList.add('cq-motion');
        const keys=page.querySelectorAll('button');
        const heading=page.querySelector('h2');
        const count=document.createElement('small');
        count.textContent=(index+1)+' / '+list.length;
        heading.append(count);
        const template=document.createElement('template');
        rows.forEach(([label,_,slot],i)=>{
          template.innerHTML=window.folderPreviewTile(list[slot],slot);
          const sample=template.content.firstElementChild;
          const b=keys[i];
          b.style.setProperty('--tint',sample.style.getPropertyValue('--tint'));
          b.prepend(sample.querySelector('.ld-file'));
          b.setAttribute('aria-label',(i===1?'Open ':'Preview ')+label);
        });
        const hint=document.createElement('strong');
        hint.textContent='L2 / R2   Browse     ·     A   Open';
        page.append(hint);
        page.libraryChanged=()=>{if(active()===page)browse(0);};
        page.pad=key=>{
          if(key==='y')window.act('swap');
          else if(key==='x'){back();active()?.querySelector('.cq-bell')?.click();}
          else if(key==='select')open();
          else if(key==='up'||key==='down')highlight(document.activeElement===keys[3]?1:3);
          else if(['l','l2','left','r','r2','right'].includes(key)){
            Sound.play('browse');browse(key.startsWith('l')?-1:1);
          }else return false;
          return true;
        };
        highlight(1);
      }
      Sound.play('bank');
      browse(step);
    }

    let returnCue;
    function quick(i=0,state=active()?.quickState?.()){
      // Wait for the physical host. Never attach Quick to a pending display.
      if(native&&!requestTop(i,state))return;
      const parent=state?.parent;
      // Take a snapshot before menu() replaces this page. Only the selection
      // and the caller travel across the asynchronous display handoff.
      function returnHere(){
        const saved=section.quickState?.()||{card:i,parent};
        return ()=>quick(saved.card,saved);
      }
      const openSettings=()=>parent?parent():settings(undefined,returnHere());
      const p=profile(),wayfinder=installed('app.wayfinder','com.thorwayfinder.app');
      const tile=kind=>()=>native?run('systemTile',kind):say('System shortcut available on the Thor');
      const blocked=tv()||docked();
      const alerts=()=>{
        if(blocked)return say('View private notifications on the handheld.');
        if(native){send('inbox');return;}
        const go=n=>quick(n,{parent,lastCard});
        menu('Notifications',[
          ['Screen layout',()=>go(3),paired()?(p.swapped?'Folders above':'Folders below'):'Single display'],
          ['Soundtrack',()=>go(4),p.music?'On':'Off'],
          ['Power saver',()=>go(5),p.eco?'On':'Off']
        ],returnHere(),0,'Preview · Device alerts appear only on the Thor after you grant access.');
        sheet().children[0].classList.add('cq-inbox');
      };
      // Keep the current button and its focus. Rebuilding Quick here used
      // to rebuild the SVG, restart the entrance and query system services.
      function toggle(n,key){
        p[key]=!p[key];
        if(key==='music')saveMusic();
        else preferences();
        const button=buttons[n];
        status(button,p[key]?'On':'Off');
        button.setAttribute('aria-pressed',String(p[key]));
        section.classList.toggle('cq-motion',quickMotion());
        show(n);
        updateHint(button);
      }
      const controls=[
        ['Wi-Fi',tile('wifi'),'Settings'],
        ['Bluetooth',tile('bluetooth'),'Settings'],
        ['Do Not Disturb',tile('dnd'),'Settings'],
        ['Single screen',()=>lower(returnHere()),p.panel?'Off':'On'],
        ['Soundtrack',n=>toggle(n,'music'),p.music?'On':'Off'],
        ['Power saver',n=>toggle(n,'eco'),p.eco?'On':'Off'],
        native?['System controls',()=>consoleControls(returnHere()),'Sleep & audio']:['System controls',()=>run('settings'),'Audio & light'],
        ['Settings',openSettings,'Cartigan'],
        ['Media lounge',()=>media(1,returnHere()),'Gallery'],
        ['Player lounge',()=>lounge(returnHere()),'Friends'],
        ['Achievements',()=>service('ra'),'Progress'],
        wayfinder?['Wayfinder',()=>launch(wayfinder),'Open']:['Game library',()=>library(returnHere()),'Manage']
      ];
      const actions=[
        ['Notifications',alerts,' '],
        ['Swap screens',()=>window.act('swap'),'Y']
      ];
      const previous=active();
      returnCue?.cancel();
      returnCue=null;
      // Back releases the upper panel synchronously. The returning selection
      // gets a short light pulse without forcing a style read on exit.
      function dismiss(){
        if(active()!==section)return;
        if(parent)return parent();
        close();
        if(!quickMotion())return;
        const tile=document.querySelector('#home .ld-folder.chosen,#home .ld-slot.chosen');
        if(!tile?.animate)return;
        returnCue=tile.animate([{opacity:.84},{opacity:1}],{duration:140,easing:'ease-out'});
        returnCue.onfinish=()=>{returnCue=null;};
      }
      // Focus only after the fixed grid is complete, never the intermediate list.
      menu('Quick panel',controls.concat(actions),dismiss,i,'',{},true);
      const section=sheet().children[0];
      section.dismissQuick=dismiss;
      section.classList.add('cq','console-quick');
      if(quickMotion())section.classList.add('cq-motion');
      const buttons=Array.from(section.querySelectorAll('button'));
      if(!buttons.length)return;
      if(previous||state?.lastCard)section.classList.add('cq-update');
      const group=(cls,label)=>{
        const el=document.createElement('div');
        el.className=cls;el.setAttribute('role','group');el.setAttribute('aria-label',label);
        section.append(el);return el;
      };
      const head=group('cq-head','Quick panel'),heading=section.querySelector('h2');
      const badge=buttons[12],swap=buttons[13],exit=buttons[14];
      badge.className='cq-bell';
      badge.insertAdjacentHTML('afterbegin',svg(bell));
      badge.querySelector('small').setAttribute('aria-live','polite');
      const folders=document.createElement('button');
      folders.className='cq-folder-key';
      folders.title='Select · Jump to folder';
      folders.setAttribute('aria-label','Jump to folder');
      folders.innerHTML=svg(glyphs[4])+'<span>Folders</span>';
      const recent=document.createElement('button');
      recent.className='cq-recent-key';
      recent.title='R3 · Recent games';
      recent.setAttribute('aria-label','Recent games');
      recent.innerHTML=svg('M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2')+'<span>Recent</span>';
      recent.onclick=()=>{
        if(active()!==section)return;
        if(!quickFolders())return say('Finish arranging your folders first');
        Sound.play('bank');
        QuickPlay({field,menu,highlight,games,profile,active,back:returnHere(),
          play:game=>{close();playTitle(game);}});
        if(quickMotion())active()?.classList.add('cq-motion');
      };
      const find=document.createElement('button');
      find.className='cq-search-key';
      find.title='L3 · Search library';
      find.setAttribute('aria-label','Search library');
      find.innerHTML=svg('M20 20l-5-5M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0')+'<span>Search</span>';
      find.onclick=()=>{
        if(active()!==section)return;
        Sound.play('open');
        searchLibrary(returnHere());
      };
      head.append(heading,find,recent,folders,badge);
      folders.onclick=()=>{if(active()===section)jump(returnHere(),0);};
      const shortcuts=[find,recent,folders,badge];
      section.pad=key=>{
        fitQuick();
        const focused=document.activeElement;
        const slot=shortcuts.indexOf(focused);
        const at=railKeys.indexOf(focused);
        // Auxiliary buttons are outside menu()'s list. Never let a lost DOM
        // focus activate the last list row (which may open Android settings).
        if(key==='a'||key==='start'){
          if(focused===currentKey)focused.click();
          else currentKey?.focus({preventScroll:true});
          return true;
        }
        if(!wide.matches&&at>=0&&['up','down','left','right'].includes(key)){
          Sound.play('move');
          const page=pages.indexOf(focused);
          if(key==='down')show(lastCard[page]);
          else if(key==='up')show(12);
          else pages[(page+(key==='left'?2:1))%3].focus({preventScroll:true});
          return true;
        }
        if(wide.matches&&at>=0&&['up','down','left','right'].includes(key)){
          Sound.play('move');
          if(key==='right'){
            const page=pages.indexOf(focused);
            show(page<0?section.card:lastCard[page]);
          }
          else if(key!=='left'){
            const next=(at+(key==='up'?-1:1)+railKeys.length)%railKeys.length;
            railKeys[next].focus({preventScroll:true});
          }
          return true;
        }
        if(wide.matches&&key==='left'&&focused===buttons[section.card]){
          Sound.play('move');
          pages[currentBank].focus({preventScroll:true});
          return true;
        }
        if(slot>=0&&['left','right','up','down'].includes(key)){
          Sound.play('move');
          if(key==='down'||key==='up')show(key==='down'?section.card:14);
          else{
            const target=shortcuts[(slot+(key==='left'?3:1))%4];
            if(target===badge)show(12);
            else target.focus({preventScroll:true});
          }
          return true;
        }
        if(key==='l3'){
          find.click();return true;
        }
        if(key==='r3'){
          recent.click();return true;
        }
        const step=key==='l2'?-1:key==='r2'?1:0;
        if(!step&&key!=='select')return false;
        jump(returnHere(),step);
        return true;
      };
      badge.title='X · Notifications';
      if(!previous)lastCount=-1;
      alertCount(lastCount);
      const wide=matchMedia('(min-width:560px) and (min-height:310px) and (min-aspect-ratio:6/5)');
      const rail=group('cq-rail','Cartigan shortcuts');
      function direct(label,path,action){
        const button=document.createElement('button');
        button.innerHTML=svg(path);
        button.append(label);
        button.onclick=()=>{
          if(active()!==section)return;
          Sound.play('open');
          action();
        };
        rail.append(button);
        return button;
      }
      const homeKey=direct('Home','M3 10 12 3l9 7v10h-6v-7H9v7H3Z',()=>{
        close();
        window.act('home');
      });
      const strip=group('cq-banks','Quick control pages');
      rail.append(strip);
      const guide=document.createElement('div');
      guide.className='cq-guide';
      guide.setAttribute('aria-hidden','true');
      guide.innerHTML='<b>L</b><i></i><i></i><i></i><b>R</b>';
      strip.append(guide);
      // Returning from a shortcut should restore the user's row. The
      // shoulder buttons still step horizontally across matching rows.
      const lastCard=state?.lastCard?.slice()||banks.map((_,n)=>n*4);
      const pages=banks.map((name,n)=>{
        const key=document.createElement('button');
        key.textContent=name;
        key.insertAdjacentHTML('afterbegin',svg(glyphs[[0,3,4][n]]));
        key.title='L / R · Change page';
        key.onclick=()=>{Sound.play('bank');show(lastCard[n]);};
        strip.append(key);return key;
      });
      const settingsKey=direct('Settings',glyphs[11],openSettings);
      const sleepKey=direct('Sleep','M20 15A9 9 0 0 1 9 3a9 9 0 1 0 11 12Z',()=>standby(returnHere()));
      const railKeys=[homeKey,...pages,settingsKey,sleepKey];
      const grid=group('cq-controls','Quick controls');
      const marks=[0,1,2,3,8,7,5,11,6,9,10,4];
      for(let n=0;n<12;n++){
        const b=buttons[n];
        grid.append(b);
        const mark=document.createElement('i');
        mark.setAttribute('aria-hidden','true');
        mark.innerHTML=svg(glyphs[marks[n]]);
        status(b,controls[n][2]);
        if(n===4||n===5)b.setAttribute('aria-pressed',String(controls[n][2]==='On'));
        b.prepend(mark);
      }
      const foot=group('cq-foot','Controller shortcuts');
      const hint=document.createElement('strong');
      hint.className='cq-position';
      hint.innerHTML='<b>A</b><span></span><small></small>';
      const verb=hint.querySelector('span');
      hint.querySelector('small').textContent=tv()?'TV mode':!paired()?'Single display':p.swapped?'Grid returns above':'Grid returns below';
      function updateHint(target){
        const n=buttons.indexOf(target);
        let label='Open';
        if(n===4||n===5)label=target.getAttribute('aria-pressed')==='true'?'Turn off':'Turn on';
        else if(n>=0&&n<3)label=native?'Settings':'Info';
        else if(pages.includes(target))label='Select';
        else if(target===find)label='Search';
        else if(target===folders)label='Browse';
        else if(target===swap)label='Swap';
        else if(target===exit)label='Back';
        else if(target===homeKey)label='Go home';
        verb.textContent=label;
      }
      swap.setAttribute('aria-disabled',String(tv()));
      swap.setAttribute('aria-label','Swap screens');
      swap.querySelector('span').innerHTML='Swap<em> screens</em>';
      foot.append(hint,swap,exit);
      section.card=state?.card??(i<12?i:(previous?.card??0));
      // Keyboard Tab and touch can focus auxiliary actions outside menu().
      // Ensure only the actual target, never an old list row, looks selected.
      let currentKey;
      const focusKeys=[...buttons,find,recent,folders,...railKeys];
      section.quickState=()=>({parent,card:section.card,lastCard:lastCard.slice(),key:focusKeys.indexOf(currentKey)});
      section.addEventListener('focusin',event=>{
        const target=event.target;
        if(target.tagName!=='BUTTON'||currentKey===target)return;
        currentKey?.classList.remove('current');
        currentKey=target;
        target.classList.add('current');
        updateHint(target);
        const n=buttons.indexOf(target);
        if(n>=0&&n<12){
          section.card=n;
          lastCard[Math.floor(n/4)]=n;
        }
      });
      let currentBank=-1,pageCue;
      function show(index){
        if(index<12)section.card=index;
        const bank=Math.floor(section.card/4);
        if(currentBank!==bank){
          const previousBank=currentBank;
          currentBank=bank;
          pages.forEach((el,n)=>{
            el.setAttribute('aria-pressed',String(n===bank));
            guide.children[n+1].classList.toggle('lit',n===bank);
          });
          for(let n=0;n<12;n++)buttons[n].hidden=Math.floor(n/4)!==bank;
          pageCue?.cancel();
          if(previousBank!==-1&&quickMotion()&&grid.animate){
            const direction=(bank-previousBank+3)%3===1?1:-1;
            const dx=direction*Math.min(9,window.innerWidth*.009);
            pageCue=grid.animate([{transform:'translate3d('+dx+'px,0,0)',opacity:.84},
              {transform:'translate3d(0,0,0)',opacity:1}],{duration:135,easing:'cubic-bezier(.2,.76,.22,1)'});
          }
        }
        highlight(index,true,false);
      }
      // Home, Settings and Sleep disappear in compact mode. The active tab
      // remains visible and pressing A on it only selects the remembered row.
      function visibleKey(key){
        return !wide.matches&&railKeys.includes(key)&&!pages.includes(key)?pages[currentBank]:key;
      }
      function fitQuick(){
        const target=visibleKey(currentKey);
        if(target!==currentKey)target.focus({preventScroll:true});
      }
      if(wide.addEventListener){
        wide.addEventListener('change',fitQuick);
        section.onExit=()=>wide.removeEventListener('change',fitQuick);
      }else{
        wide.addListener?.(fitQuick);
        section.onExit=()=>wide.removeListener?.(fitQuick);
      }
      section.showKey=show;
      const target=focusKeys[state?.key]||buttons[i];
      const row=buttons.indexOf(target);
      const index=row<0?section.card:row;
      show(tv()&&index===13?14:index);
      if(target&&row<0)visibleKey(target).focus({preventScroll:true});
      if(native)send('tileStates');
    }
    function navigate(key,index){
      const mediaKey=sheet().children[0]?.mediaKey;
      if(mediaKey)return mediaKey(key,index);
      const q=active();
      if(!q?.showKey)return false;
      const card=q.card;
      let to=index;
      switch(key){
        case 'y':window.act('swap');return true;
        case 'x':q.querySelector('.cq-bell').click();return true;
        case 'l':case 'r':to=(card+(key==='l'?8:4))%12;break;
        case 'up':to=index===12?14:index<12?(index%4?index-1:12):card;break;
        case 'down':to=index===12?card:index<12?(index%4<3?index+1:tv()?14:13):12;break;
        case 'left':case 'right':
          to=index<12?(card+(key==='left'?8:4))%12:index===12||tv()?card:index===13?14:13;break;
        default:return false;
      }
      Sound.play(to<12&&Math.floor(to/4)!==Math.floor(card/4)?'bank':'move');q.showKey(to);return true;
    }
    function setup(){
      menu('Device setup',[
        ['Choose default Home app',()=>run('homeSettings'),'Device settings'],
        ['Notification access',()=>run('inbox'),'Optional'],
        ['System controls',()=>run('settings'),'Device setup'],
        ['Select game folder',()=>run('roms'),'File picker'],
        ['Select profile folder',()=>run('profile'),'File picker']
      ],()=>settings(7),0,'Android handles permissions and file selection. You can keep the current Home app while testing.');
    }
    function launch(app){
      close();send('launch',{id:app.id,uri:app.id,system:'Android',dual:true});
    }
    function lower(back){
      const p=profile();
      menu('Single screen',[
        [p.panel?'Use one screen':'Use both screens',()=>{p.panel=!p.panel;preferences();lower(back);}],
        ['Open an app below',()=>pick('lower',()=>lower(back)),'Compatible devices'],
        ['Restore dual screens now',()=>{p.panel=true;preferences();close();}]
      ],back,0,'Single screen releases Cartigan’s secondary window. It does not power off the panel. Android and AYN firmware decide app placement.');
    }
    function pick(command,parent){
      if(!apps().length)return say('No installed apps detected');
      menu('Choose an app',apps().map(a=>[a.title,()=>run(command,a.id),a.id]),parent);
    }
    function local(kind,index,parent){
      if(native)return run('media',kind);
      close();
      window.receive('pause','');
      Duo.open(kind,()=>{window.receive('resume','');media(index,parent);});
    }
    // Illustrated icons are static. Titles from installed apps stay text nodes.
    const icons=[
      '<g transform="rotate(-10 40 40)"><rect x="10" y="12" width="57" height="52" rx="7" fill="#65b2e6"/></g><g transform="rotate(7 40 40)"><rect x="13" y="13" width="58" height="54" rx="6" fill="#fff"/><rect x="18" y="18" width="48" height="40" rx="3" fill="#68c6ff"/><circle cx="52" cy="28" r="6" fill="#ffe081"/><path d="M18 48l16-20 23 30H18" fill="#4181ce"/><path d="M26 38l8-10 8 10-4-1-4 3-4-3" fill="white"/><path d="M26 58l27-20 13 9v11" fill="#5cd4ab"/></g>',
      '<path d="M19 22h10l4-7h17l5 7h7q9 0 9 9v24q0 8-9 8H18q-9 0-9-8V31q0-9 10-9" fill="#ed6389"/><path d="M9 31q0-9 10-9h10l4-7h17l5 7h7q9 0 9 9v4H9" fill="#fff"/><circle cx="40" cy="42" r="20" fill="#f9c1ca"/><circle cx="40" cy="42" r="16" fill="white"/><circle cx="40" cy="42" r="12" fill="#364c81"/><circle cx="42" cy="45" r="6" fill="#587ab8"/><circle cx="36" cy="38" r="4" fill="#adf2ff"/><rect x="15" y="26" width="9" height="4" rx="2" fill="#ffd052"/>',
      '<path d="M13 47v-9a27 27 0 0 1 54 0v9" fill="none" stroke="#d57036" stroke-width="9"/><path d="M13 43v-7a27 27 0 0 1 54 0v7" fill="none" stroke="#fff" stroke-width="7"/><g fill="#ee8135"><rect x="7" y="36" width="19" height="27" rx="8"/><rect x="54" y="36" width="19" height="27" rx="8"/></g><g fill="white"><rect x="18" y="33" width="11" height="34" rx="5"/><rect x="51" y="33" width="11" height="34" rx="5"/></g><path d="M46 30v18a6 5 0 1 1-4-5V28l9-2v5z" fill="#b45a2e"/>',
      '<rect x="11" y="25" width="58" height="42" rx="7" fill="#7656ba"/><path d="M35 38l16 9-16 10z" fill="#fff"/><g transform="rotate(-12 11 26)"><rect x="11" y="14" width="58" height="13" rx="3" fill="#463f80"/><path d="M14 14h9l-6 13h-5v-5zm16 0h9l-6 13h-9zm16 0h9l-6 13h-9zm16 0h6v6l-3 7h-9z" fill="white"/></g>',
      '<rect x="7" y="14" width="66" height="45" rx="8" fill="#fff"/><rect x="12" y="19" width="56" height="35" rx="4" fill="#326680"/><path d="M34 27l16 10-16 9z" fill="#fff"/><path d="M25 66h30" stroke="#326680" stroke-width="6" stroke-linecap="round"/>'
    ];
    function cards(target,buttons,players=false){
      buttons.forEach((key,i)=>{
        target.append(key);
        key.dataset.art=String(players?4:i);
        key.insertAdjacentHTML('afterbegin','<svg aria-hidden="true" viewBox="0 0 80 80">'+icons[players?4:i]+'</svg>');
      });
    }
    function loungePanel(title,rows,parent,focus){
      menu(title,rows,parent,focus);
      const section=sheet().children[0],keys=Array.from(section.querySelectorAll('button'));
      if(!keys.length)return;
      section.classList.add('ml');
      const group=cls=>{
        const node=document.createElement('div');
        node.className='ml-'+cls;section.append(node);return node;
      };
      const head=group('head'),shelf=group('shelf');
      head.append(section.querySelector('h2'),keys.at(-1));
      const finish=(rows,step)=>{
        section.mediaKey=(key,index)=>{
          if(step&&(key==='l'||key==='r')){
            Sound.play('bank');step(key==='l'?-1:1);return true;
          }
          if(!['up','down','left','right'].includes(key))return false;
          // Reflect a live rotation or screen swap without retaining stale columns.
          const lines=rows.slice();
          if(getComputedStyle(shelf).display==='grid'){
            const items=lines.pop();
            for(let i=0;i<items.length;i+=2)lines.push(items.slice(i,i+2));
          }
          const row=lines.findIndex(line=>line.includes(index)),line=lines[row],col=line.indexOf(index);
          let next;
          if(key==='up'||key==='down'){
            const target=lines[(row+(key==='up'?-1:1)+lines.length)%lines.length];
            next=target[Math.floor((col+.5)*target.length/line.length)];
          }else next=line[(col+(key==='left'?-1:1)+line.length)%line.length];
          Sound.play('move');highlight(next);return true;
        };
        highlight(focus);section.scrollTop=0;
      };
      return {section,keys,group,head,shelf,finish};
    }
    function remotePlayers(parent){
      const bluejay=installed('com.tsutsen.platformplayer','com.tsutsen.platformplayer.playstore','com.tsutsen.platformplayer.d');
      const square=installed('dev.lelonio.square');
      const nuvio=installed('com.nuvio.app','com.nuviodebug.com')||apps().find(a=>/^nuvio\b/i.test(a.title));
      const rows=[
        ['YouTube',()=>run('stream','com.google.android.youtube')],
        ['Nuvio',()=>run('stream',nuvio?.id||'com.nuvio.app')],
        ['Other player',()=>pick('stream',()=>remotePlayers(parent))],
        ...[bluejay,square].filter(Boolean).map(a=>[a.title,()=>launch(a)])
      ];
      const panel=loungePanel('Media apps',rows,()=>media(7,parent),0);
      if(!panel)return;
      panel.section.classList.add('ml-apps');
      cards(panel.shelf,panel.keys.slice(0,-1),true);
      panel.finish([[rows.length],rows.map((_,i)=>i)]);
    }
    function media(focus=1,parent=close){
      const tracks=Sound.tracks.slice(1);
      const step=delta=>{
        const p=profile(),at=tracks.indexOf(Sound.nowPlaying());
        p.track=tracks[(at+delta+tracks.length)%tracks.length];
        preferences();paint();
      };
      const toggle=()=>{
        const p=profile();
        if(!p.musicVolume)return say('Raise music volume in Sound & haptics');
        p.music=!p.music;preferences();paint();
      };
      const rows=[
        ['Previous track',()=>step(-1)],['Play music',toggle],['Next track',()=>step(1)],
        ['Gallery',i=>local('gallery',i,parent)],['Photos',i=>local('photos',i,parent)],
        ['Music',i=>local('music',i,parent)],['Videos',i=>local('video',i,parent)]
      ];
      if(native)rows.push(['Media apps',()=>remotePlayers(parent)]);
      const room=rows.length;
      rows.push(['Music room',()=>musicRoom(()=>media(room,parent))]);
      const panel=loungePanel('Media lounge',rows,parent,focus);
      if(!panel)return;
      const {section,keys,group,head,shelf,finish}=panel;
      Sound.configure({track:profile().track});
      if(native)head.insertBefore(keys[7],keys.at(-1));
      const deck=group('deck');
      deck.innerHTML='<div class="ml-album" aria-hidden="true"><i></i></div>'+
        '<div class="ml-title" aria-live="polite"><div>Cartigan originals <b></b></div><strong></strong></div><div class="ml-transport"></div>';
      deck.querySelector('.ml-title>div').firstChild.replaceWith(keys[room]);
      keys[room].insertAdjacentHTML('afterbegin','<i aria-hidden="true">X</i>');
      const transport=deck.querySelector('.ml-transport');
      transport.append(...keys.slice(0,3));
      for(const [i,letter] of [[0,'L'],[2,'R']]){
        keys[i].setAttribute('aria-label',keys[i].textContent);
        keys[i].innerHTML='<b>'+letter+'</b>'+svg(i?'M5 5l11 7-11 7zM19 5v14':'M19 5L8 12l11 7zM5 5v14');
      }
      cards(shelf,keys.slice(3,7));
      function paint(){
        const p=profile(),track=Sound.nowPlaying(),at=tracks.indexOf(track);
        const on=!!(p.music&&p.musicVolume);
        section.classList.toggle('ml-playing',on);
        section.classList.toggle('ml-still',!!p.eco||!p.animated||!p.motion);
        window.paintSleeve(deck.querySelector('.ml-album'),{track,index:at});
        deck.querySelector('strong').textContent=track;
        deck.querySelector('.ml-title b').textContent=String(at+1).padStart(2,'0')+' / '+tracks.length;
        keys[1].setAttribute('aria-label',on?'Stop music':'Play music');
        keys[1].innerHTML=svg(on?'M6 6h12v12H6z':'M6 4l13 8-13 8z')+(on?'Stop':'Play');
      }
      paint();
      finish([native?[7,9]:[8],[room],[0,1,2],[3,4,5,6]],step);
      const move=section.mediaKey;
      section.mediaKey=(key,index)=>{
        if(key==='x'){keys[room].click();return true;}
        return move(key,index);
      };
    }
    return {quick,media,setup,navigate,states,alertCount};
  }
  return {create};
})();
