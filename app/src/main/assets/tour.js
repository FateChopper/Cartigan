// The tour uses the launcher's normal focus stack, so A, B and touch stay consistent.
window.Tour=(()=>{
  'use strict';
  let refresh=()=>{};
  function start({menu,paired,tv,swapScreens,homeActive,watchHome,highlight,move,sheet,p,native,send,roms,fill,routes,finish,preferences}){
    function done(){
      refresh=()=>{};
      finish();
    }
    function step(number,title,copy,rows,back,focus=0){
      refresh=()=>{};
      menu(title,rows,()=>back(),focus,copy);
      const section=sheet.children[0];
      section.classList.add('tour');if(number===1)section.classList.add('welcome');
      section.dataset.step=String(number);
      const header=document.createElement('div');
      header.className='tour-card';
      const logo=document.createElement('img');
      logo.src='brand.webp';
      logo.alt='';
      const part=document.createElement('small');
      const chapter=['Setup','Theme','Library','Launch'][number-1];
      part.textContent=chapter+'  ·  '+number+' of 4';
      sheet.setAttribute('aria-label',title+', step '+number+' of 4');
      const track=document.createElement('div');
      track.className='tour-steps';
      track.setAttribute('aria-hidden','true');
      for(let i=1;i<=4;i++){
        const dot=document.createElement('i');
        dot.className=i<=number?'complete':'';
        if(i===number)dot.classList.add('here');
        track.append(dot);
      }
      header.append(logo,part,track);
      section.prepend(header);
      if(number===1)section.children[section.children.length-1].children[0].textContent='Skip setup';
      section.scrollTop=0;
      const active=section.querySelector('button.current');
      if(active?.getBoundingClientRect && active.getBoundingClientRect().bottom>section.getBoundingClientRect().bottom)
        active.scrollIntoView({block:'nearest'});
      return section;
    }
    function welcome(previous){
      // Use the same per-display layout settings as Home. Replaying setup
      // must not overwrite a custom grid or switch music on by itself.
      const dual=paired(), layout=()=>tv()?'tvCarousel':'handCarousel';
      const choices=[
        ['Music',()=>{p.music=!p.music;preferences();sync();},()=>p.music?'On':'Off'],
        ['Folder view',()=>{const key=layout();p.layout[key]=!p.layout[key];preferences();sync();},
          ()=>p.layout[layout()]?'Carousel':'Grid']
      ];
      if(dual)choices.push(['Library screen',swapScreens,()=>p.swapped?'Upper':'Lower']);
      const start=choices.length, skip=start+1, labels=choices.map(c=>c[0]).concat('Get started','Skip setup');
      const current=labels.indexOf(previous);
      const page=step(1,'Welcome to Cartigan',
        'Pick your defaults, then add your games.',
        [...choices.map(([name,action,value])=>[name,i=>{highlight(i);action();},value()]),['Get started',()=>style(),'A']],
        done,current<0?start:current);
      const buttons=[...page.querySelectorAll('button')];
      let column=0;
      function sync(){
        if(sheet.hidden||sheet.children[0]!==page)return;
        if(dual!==paired())return welcome(labels[buttons.indexOf(page.querySelector('button.current'))]);
        choices.forEach(([,,value],i)=>{
          const button=buttons[i];
          if(!button)return;
          button.querySelector('small').textContent=value();
          if(i===0)button.setAttribute('aria-pressed',String(p.music));
        });
      }
      page.syncSetup=sync;
      const group=document.createElement('div');
      group.className='setup-choices';
      group.setAttribute('role','group');
      group.setAttribute('aria-label','Home preferences');
      for(const button of buttons.slice(0,start))group.append(button);
      if(buttons[start])buttons[start].before(group);
      sync();
      page.pad=(key,i)=>{
        let to;
        if(i<start)column=i;
        if(key==='up')to=i===skip?start:i===start?column:skip;
        if(key==='down')to=i===skip?column:i===start?skip:start;
        if(key==='left'||key==='right'){
          to=i<start?(i+(key==='left'?-1:1)+start)%start:i===skip?start:skip;
        }
        if(to===undefined)return false;
        move();highlight(to);return true;
      };
      const scene=document.createElement('div');
      scene.className='arrival';
      scene.setAttribute('aria-hidden','true');
      scene.innerHTML=`<svg viewBox="0 0 500 140" preserveAspectRatio="xMidYMid slice">
        <defs>
          <linearGradient id="dawn" x2="0" y2="1">
            <stop stop-color="#69d9e9"/><stop offset=".78" stop-color="#fff5d4"/>
          </linearGradient>
          <linearGradient id="water" x2="0" y2="1">
            <stop stop-color="#43cad1"/><stop offset="1" stop-color="#0a9eaf"/>
          </linearGradient>
        </defs>
        <rect width="500" height="140" fill="url(#dawn)"/>
        <circle fill="#fffce6" cx="361" cy="54" r="31"/>
        <path fill="#fff" opacity=".86" d="M52 43q0-9 12-9q7-16 26-8q5-1 9 6q13-2 14 11zM383 38q1-5 11-6q13-18 24 0q14-2 16 6z"/>
        <path fill="#7acaad" d="M0 85Q38 74 69 65T158 73Q205 60 253 69Q316 78 357 70T500 62V105H0"/>
        <path fill="#358e80" d="M0 59Q31 47 75 77T160 88L210 90H0M355 91Q426 70 450 52Q468 39 500 44V95Z"/>
        <path d="M0 86Q94 82 230 86T500 85V141H0" fill="url(#water)"/>
        <path d="M18 98h81m-49 5h33m252-11h50m-42 6h33m-29 7h39m-41 6h19m-227 10h31m79 9h62" stroke="#fff8d6" stroke-width="2.7" stroke-linecap="round" opacity=".84"/>
        <path d="M0 108Q58 94 104 117Q156 131 222 140H0M500 84Q466 86 421 113T302 140H500" fill="#08766e"/>
        <path fill="#0b5557" d="M0 117Q38 103 73 122T144 140H0M500 114Q463 103 438 118L389 140H500"/>
        <path d="M139 38q4-2 8 2q2-5 7-5m16 10q3-2 6 2q2-4 5-4" stroke="#266670" fill="none" stroke-width="1.8" stroke-linecap="round"/>
      </svg>`;
      // Pin the logo to the visible band while the landscape fills its width.
      const badge=document.createElement('img');
      badge.src=page.querySelector('.tour-card img').src;
      badge.alt='';
      scene.append(badge);
      page.querySelector('h2').before(scene);
      const hints=document.createElement('div');
      hints.className='first-keys';
      const keys=native
        ?[['D-pad','Move'],['A','Select'],['B','Skip']]
        :[['↕','Move'],['A / Enter','Select'],['B / Esc','Skip']];
      for(const [key,verb] of keys){
        const label=document.createElement('span'),cap=document.createElement('kbd');
        cap.textContent=key;label.append(cap,verb);hints.append(label);
      }
      page.querySelector('p').after(hints);
      page.scrollTop=0;
      // Moving a focused node into its grid clears DOM focus on some WebViews.
      if(buttons.length)highlight(current<0?start:current);
    }
    const looks=[...new Set(['Mint Waves','Night Glass','Sakura Local','Lantern Line','Cloud Harbor','Dusk Harbor',
      'Pearl Mint','Frutiger Aero','Cloud Parade','Moon Aquarium','Matcha',...Themes.names])];
    const pages=Math.ceil(looks.length/3);
    const startingLook={theme:p.theme,wallpaper:p.wallpaper,accent:p.accent};
    const findTheme=()=>Math.max(0,Math.floor(looks.indexOf(p.theme)/3));
    let shelf=findTheme();
    function revertLook(){
      if(Object.keys(startingLook).some(k=>p[k]!==startingLook[k])){
        Object.assign(p,startingLook);preferences();
      }
      shelf=findTheme();welcome();
    }
    function style(focus=0){
      const onView=looks.slice(3*shelf,3*shelf+3);
      function turn(by,column=1){
        shelf=(shelf+by+pages)%pages;
        const count=Math.min(3,looks.length-shelf*3);
        style(column===-1?count:Math.min(count,column));
      }
      const choose=name=>index=>{
        p.theme=name;
        p.wallpaper='Auto';
        p.accent='';
        preferences();
        style(index);
      };
      const page=step(2,'Find your look',
        native?'L / R to browse. A to try a theme. B to undo.':'Q / E to browse. Enter to try a theme. Esc to undo.',
        [['Continue',()=>library(),p.theme],...onView.map(name=>
          [name,choose(name),name===p.theme?'Selected':'Apply']),
          ['More themes',()=>turn(1),(shelf+1)+' / '+pages]],revertLook,focus);
      const controls=[...page.querySelectorAll('button')];
      const gallery=document.createElement('div'),foot=document.createElement('div');
      gallery.className='look-grid';foot.className='tour-foot';
      gallery.setAttribute('role','group');
      gallery.setAttribute('aria-label','Themes, page '+(shelf+1)+' of '+pages);
      page.append(gallery,foot);
      onView.forEach((name,i)=>{
        const b=controls[i+1];
        b.style.setProperty('--scene',Themes.swatch(name));
        b.setAttribute('aria-pressed',String(name===p.theme));
        b.querySelector('small').textContent=name===p.theme?'✓':'';
        b.querySelector('small').setAttribute('aria-hidden','true');
        gallery.append(b);
      });
      foot.append(...controls.slice(-2));
      const end=onView.length,more=end+1,last=end+2;
      page.pad=(key,i)=>{
        const card=i>0&&i<=end;
        if(key==='l'||key==='r'||(i===0&&(key==='left'||key==='right'))){
          move();turn(key==='l'||key==='left'?-1:1,card?i:1);return true;
        }
        if((key==='left'&&i===1)||(key==='right'&&i===end)){
          move();key==='left'?turn(-1,-1):turn(1);return true;
        }
        let to;
        if(key==='down')to=i===0?1:card?(i===3?last:more):0;
        if(key==='up')to=i===0?more:card?0:i===more?1:end;
        if((key==='left'||key==='right')&&card)to=1+(i-1+end+(key==='right'?1:-1))%end;
        if((key==='left'||key==='right')&&i>=more)to=i===more?last:more;
        if(to===undefined)return false;
        move();highlight(to);return true;
      };
      page.scrollTop=0;
      controls[focus].focus({preventScroll:true});
      controls[focus].scrollIntoView({block:'nearest'});
    }
    let pickerRequested=false, emptyScan=false;
    const uncovered=game=>!game.hasArt&&!game.art&&!p.covers[game.id];
    function folderExample(copy,noGames){
      const card=document.createElement('div');
      card.className='folder-example';
      card.innerHTML=`<svg viewBox="0 0 52 47" aria-hidden="true">
        <path fill="#127985" d="M3 37V10Q3 5 8 5h12l5 5h18q5 0 5 5v22Z"/>
        <path fill="#b2f4e8" d="M9 28V8l23-5 5 25Z"/>
        <path fill="#fff4bd" d="M14 28l3-21 23 3-2 18Z"/>
        <path fill="#18b6ad" d="M1 21q0-4 4-4h42q4 0 4 4l-3 17q-1 5-6 5H10q-6 0-6-5Z"/>
        <path stroke="#effffe" stroke-width="3" stroke-linecap="round" d="M21 30h10"/>
      </svg><div><b>Games › 3DS › Race.3ds</b><small>Keep each system in its own folder.</small></div>`;
      if(noGames){
        card.querySelector('b').textContent='No games found';
        card.querySelector('small').textContent='Check the folder and file types.';
        card.setAttribute('role','status');
      }
      copy.after(card);
      return card;
    }
    function library(focus){
      const games=roms();
      const hasGames=games.length>0;
      const missing=native?games.filter(uncovered).length:0;
      const actions=[];
      if(native){
        actions.push(['Choose game folder',()=>{
          pickerRequested=true;
          send('roms');
        },hasGames?'Change':emptyScan?'Retry':'Scan']);
        // Artwork may arrive between drawing this row and pressing A.
        if(missing)actions.push(['Find missing covers',()=>fill(roms().filter(uncovered)),'Online']);
      }
      const next=hasGames?'Continue':'Set up later';
      actions.push([next,()=>players(),hasGames?'A':'Skip']);
      const labels=actions.map(row=>row[0]).concat('Back');
      const selected=labels.indexOf(focus);
      let hint='Allow access to scan your games folder.';
      if(!native)hint='Try the sample games. On your Thor, choose a folder like this.';
      else if(hasGames)hint=missing?'You can add covers now or later.':'Your library is ready to use.';
      else if(emptyScan)hint='Try another folder or add games later.';
      const initial=hasGames?actions.length-1:0;
      const section=step(3,'Bring your games',hint,actions,
        ()=>{shelf=findTheme();style();},selected>=0?selected:initial);
      const copy=section.querySelector('p');
      const info=native&&hasGames?copy:folderExample(copy,emptyScan&&!hasGames);
      let updateArt;
      if(hasGames){
        if(native)section.classList.add('has-games');
        const systems=new Set(games.map(g=>g.system)).size;
        const status=document.createElement('div');
        status.className='scan-status';
        status.setAttribute('role','status');
        const counts=document.createElement('span'),art=document.createElement('span');
        counts.textContent=games.length+' title'+(games.length===1?'':'s')+' · '+
          systems+' system'+(systems===1?'':'s');
        status.append(counts,art);
        updateArt=n=>{
          art.textContent=!native?'Sample library':n?n+' missing cover'+(n===1?'':'s'):'All covers ready';
          status.style.setProperty('--filled',(games.length-n)*100/games.length+'%');
        };
        updateArt(missing);
        info.after(status);
      }
      // Keep focus and any in-flight touches during background cover batches.
      // Only replace the page when a new scan arrives or an action disappears.
      refresh=reason=>{
        if(sheet.hidden||sheet.children[0]!==section){refresh=()=>{};return;}
        const active=section.querySelector('button.current span')?.textContent;
        if(reason==='scan'){
          emptyScan=pickerRequested&&!roms().length;
          pickerRequested=false;
          return library(roms().length&&active!=='Back'?'Continue':active);
        }
        if(!missing)return;
        const remaining=games.filter(uncovered).length;
        if(remaining)updateArt(remaining);
        else library(active==='Find missing covers'?'Continue':active);
      };
    }
    function players(focus=0){
      const homeHint=()=>roms().length?
        'Pick an emulator now or at launch. Home access is optional.':
        'Add games later in Settings → Games → Game library.';
      const section=step(4,'Ready to play',
        native?homeHint():'Choose an emulator on your Thor. Press V to change the layout.',
        [['Open Home',done,'A'],...(native?[['Set as default Home',()=>send(homeActive()?'homeSettings':'home'),'Optional']]:[]),
          ['Emulator defaults',n=>routes.all(()=>players(n)),'Per system']],
        ()=>library(roms().length?'Continue':'Set up later'),focus);
      if(native){
        const homeButton=section.querySelectorAll('button')[1];
        const updateHome=()=>{
          const held=homeActive();
          homeButton.querySelector('span').textContent=held?'Android Home settings':'Set as default Home';
          homeButton.querySelector('small').textContent=held?'Active':'Optional';
        };
        updateHome();watchHome(updateHome);
      }
      const summary=document.createElement('div');
      summary.className='ready-summary';
      const emblem=document.createElement('i');
      emblem.style.backgroundImage=Themes.swatch(p.theme);
      const preview=document.createElement('div'),name=document.createElement('strong');
      name.textContent=p.theme;
      const choices=document.createElement('span');
      preview.append(name,choices);
      section.syncSetup=()=>{
        const layout=p.layout[tv()?'tvCarousel':'handCarousel']?'Carousel':'Grid';
        const screen=tv()?'TV':paired()?(p.swapped?'Upper':'Lower'):'';
        choices.textContent=[layout,screen,p.music?'Music on':'Music off'].filter(Boolean).join(' · ');
      };
      section.syncSetup();
      const total=document.createElement('small');
      total.setAttribute('role','status');
      const updateCount=()=>{
        const count=roms().length;
        total.textContent=count?count+(native?' game':' sample game')+(count===1?'':'s'):'Add games later';
        if(native)section.querySelector('p').textContent=homeHint();
      };
      updateCount();
      refresh=reason=>{
        if(sheet.hidden||sheet.children[0]!==section){refresh=()=>{};return;}
        if(reason==='scan')updateCount();
      };
      summary.append(emblem,preview,total);
      section.querySelector('h2').after(summary);
      const label=section.querySelector('button.current');
      if(label)label.scrollIntoView({block:'nearest'});
    }
    welcome();
  }
  return {start,refresh:reason=>refresh(reason)};
})();
