// A profile owns its own row memory. Finding a setting never runs its action.
(() => {
  const memories = new WeakMap();
  const groups = {
    Home:['Appearance & layout','M3 10 12 3l9 7v11h-6v-7H9v7H3Z'],
    Games:['Library & launchers','M5 3h12l3 3v15H4V3ZM8 7h8v6H8ZM8 18v3m4-3v3m4-3v3'],
    Device:['Screens, sound & input','M3 3h18v7H3zM3 14h18v7H3zM7 17v1m10-1v1'],
    Apps:['Apps & services','M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z'],
    System:['Updates & help','M3 6h4m4 0h10M3 12h10m4 0h4M3 18h4m4 0h10M7 4h4v4H7zM13 10h4v4h-4zM7 16h4v4H7z']
  };
  const aliases = {
    'Android Home app':'launcher default',
    Appearance:'wallpaper photo scenery color colour screen saver screensaver animations',
    'Home style':'label caption floating shapes hints',
    'Grid layout':'tiles rows columns folders size 3x4 4x3 carousel',
    'Home ribbon':'dock browser shortcuts',
    'Smart shelves':'smart folders collections filters',
    'Change theme':'themes style palette',
    'Game library':'roms folders scan rescan sd card storage profile collection import files directory',
    Scrape:'scraper artwork images box art metadata covers',
    'Emulator defaults':'azahar eden retroarch flycast launcher switch',
    'Boot emulator':'launch per console switch',
    'Displays & controls':'ayn swap dual screen lighting led tv docked hdmi display refresh rate 120hz button mapping',
    'Sound & haptics':'volume rocker audio vibration equalizer dsp sound effects music soundtrack bgm',
    'Music room':'sleep timer favorites playlist shuffle songs',
    'Display studio':'motion text contrast accessibility',
    Keyboard:'input typing ime language lower screen keys keycaps',
    'Controller lab':'gamepad joysticks dpad d pad sticks test',
    'Connected services':'api keys steam grid db steamgriddb discord retro achievements retroachievements sign in',
    'Software updates':'download version github alpha updater',
    'Device setup':'permissions notifications access',
    'Welcome tour':'setup tutorial guide',
    Controls:'help dpad buttons'
  };
  const normalize = value => value.toLowerCase().replace(/×/g,'x').replace(/[^a-z0-9]+/g,' ').trim();
  window.SettingsFinder = ({rows,headings,field,menu,returnTo,select}) => {
    let group;
    const entries=rows.map(([name,,hint])=>{
      if(headings[name])group=headings[name];
      return {name,group,title:normalize(name),keywords:normalize([name,group,hint,aliases[name]].join(' '))};
    });
    const help='Try “volume”, “wallpaper” or “ROM folder”.';
    function match(query){
      const text=normalize(query);
      if(!text)return [];
      const words=text.split(' ');
      // Prefer a field by name before a category or a keyword in its description.
      const rank=item=>item.title===text?0:item.title.startsWith(text)?1:item.title.includes(text)?2:3;
      return entries.filter(item=>words.every(word=>item.keywords.includes(word)))
        .sort((a,b)=>rank(a)-rank(b));
    }
    function search(value=''){
      const board=field('Search settings',value,query=>{
        if(!query)return returnTo();
        const matches=match(query);
        const results=matches.map(({name,group})=>[name,()=>select(name),group]);
        results.push(['Edit search',()=>search(query),'Y']);
        const page=menu('Search results',results,returnTo,0,matches.length?
          'Select a match to show it in Settings.':'No matches. '+help);
        page.pad=key=>{
          if(key!=='y')return false;
          search(query);return true;
        };
      },returnTo,help);

      // Keep drafts on the keyboard's screen. Never send a search to Android
      // or the paired display, even when it resembles a service credential.
      const input=board.querySelector('input');
      const hint=board.querySelector('#tk-description');
      const meter=board.querySelector('output');
      board.classList.add('tk-search','settings-find');
      hint.setAttribute('aria-live','polite');
      board.onEdit=()=>{
        const query=input.value.trim();
        const matches=query?match(query):entries;
        const first=matches[0];
        const count=matches.length;
        const label=count===1?'1 match':count+' matches';
        meter.textContent=query?label:count+' settings';
        hint.textContent=!query?help:first?first.group+'  ›  '+first.name:'No matches. Try another word.';
      };
      board.onEdit();
    }
    search();
  };

  window.NavigationTabs = ({page,rows,buttons,highlight,openHub,find,profile,index,exit}) => {
    const headings=Array.from(page.querySelectorAll(':scope > h3'));
    if(!headings.length){highlight(index);return;}
    const starts=headings.map(h=>buttons.indexOf(h.nextElementSibling));
    const memory=memories.get(profile)||new Map();
    memories.set(profile,memory);
    const header=document.createElement('header');
    header.className='settings-header';
    const strip=document.createElement('nav');
    strip.setAttribute('aria-label','Settings groups');
    function keycap(key,label,handler){
      const b=document.createElement('button');
      b.textContent=label;
      b.dataset.key=key;
      b.setAttribute('aria-keyshortcuts',key);
      b.onclick=handler;
      return b;
    }
    const back=()=>{Sound.play('back');exit();};
    header.append(page.querySelector('h2'),keycap('Y','Find',find),
      keycap('X','Hub',openHub),keycap('B','Back',back),strip);
    page.prepend(header);
    page.classList.add('with-tabs');
    const tabs=headings.map((heading,group)=>{
      const name=heading.textContent;
      const [caption,path]=groups[name];
      const tab=document.createElement('button');
      heading.id='settings-group-'+group;
      heading.textContent=caption;
      tab.setAttribute('aria-controls',heading.id);
      tab.innerHTML='<svg aria-hidden="true" viewBox="0 0 24 24"><path d="'+path+'"/></svg>';
      tab.append(name);
      tab.onclick=()=>jump(group);
      strip.append(tab);
      return tab;
    });
    const end=group=>starts[group+1]??rows.length;
    let active=-1,frame=null,resetScroll=false;
    function show(group){
      if(group===active)return;
      tabs.forEach((tab,g)=>{
        if(active>=0&&g!==group&&g!==active)return;
        tab.setAttribute('aria-current',g===group?'location':'false');
        headings[g].hidden=g!==group;
        for(let i=starts[g];i<end(g);i++)buttons[i].hidden=g!==group;
      });
      active=group;
      buttons[rows.length].hidden=active!==tabs.length-1;
      resetScroll=true;
    }
    function go(row){
      const target=(row+buttons.length)%buttons.length;
      let group=starts.length-1;
      while(group>0&&starts[group]>target)group--;
      show(group);
      // A lower Presentation can accept controller input but deny DOM
      // focus. Keep the logical row even if there is no focusin event.
      if(target<rows.length)memory.set(group,rows[target][0]);
      if(header.contains(document.activeElement)){
        document.activeElement.blur();
        page.classList.remove('toolbar-focus');
      }
      highlight(target,true,false);
      scheduleReveal();
    }
    // Selection changes synchronously. Measure only the final row of an
    // input burst, and never steal focus from the header during resize.
    function scheduleReveal(){
      if(frame!==null)return;
      frame=window.requestAnimationFrame(()=>{
        frame=null;
        const b=page.querySelector('button.current');
        if(!b||b.hidden)return;
        const y=b.offsetTop,scroll=page.scrollTop;
        const bottom=y+b.offsetHeight+5-page.clientHeight;
        let next=scroll;
        if(resetScroll||b===buttons[starts[active]])next=Math.max(0,bottom);
        else if(scroll<bottom)next=bottom;
        else if(scroll>0)next=Math.max(0,Math.min(scroll,y-header.offsetHeight-5));
        resetScroll=false;
        if(scroll!==next)page.scrollTop=next;
      });
    }
    function jump(group){
      Sound.unlock();Sound.play('page');
      const saved=memory.get(group);
      const at=rows.findIndex(([name],i)=>i>=starts[group]&&i<end(group)&&name===saved);
      go(at<0?starts[group]:at);
    }
    page.pad=(key,i)=>{
      const focused=document.activeElement;
      const inHeader=header.contains(focused);
      if(key==='x'){openHub();return true;}
      if(key==='y'||key==='select'){find();return true;}
      if(inHeader&&(key==='a'||key==='start')){focused.click();return true;}
      if(['l','r','left','right'].includes(key)){
        const step=key==='l'||key==='left'?-1:1;
        const at=tabs.indexOf(focused);
        jump(((at<0?active:at)+step+tabs.length)%tabs.length);
        return true;
      }
      if(key==='up'||key==='down'){
        Sound.play('move');
        go(inHeader?i:i+(key==='up'?-1:1));
        return true;
      }
      return false;
    };
    page.addEventListener('focusin',event=>{
      page.classList.toggle('toolbar-focus',header.contains(event.target));
      const row=buttons.indexOf(event.target);
      if(row>=0&&row<rows.length)memory.set(active,rows[row][0]);
    });
    window.addEventListener('resize',scheduleReveal);
    page.onExit=()=>{
      window.removeEventListener('resize',scheduleReveal);
      if(frame!==null)window.cancelAnimationFrame(frame);
    };
    go(index);
  };
})();
