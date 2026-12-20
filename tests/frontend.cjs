// Node 18+. Stub only browser layout and native boundaries. Exercise the shipped scripts.
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const dir=__dirname+'/../app/src/main/assets/';
class Element {
  constructor(tag){this.tagName=tag.toUpperCase();this.children=[];this.hidden=true;}
  get firstElementChild(){return this.children[0];}
  append(...nodes){this.children.push(...nodes);}
  replaceChildren(){this.children=[];}
  querySelector(selector){return ['section.cq','.ld-bolt','.ld-power'].includes(selector)?null:this;}
  querySelectorAll(){return [];}
  setAttribute(){} prepend(el){this.children.unshift(el);} after(){} before(){} focus(){} select(){} scrollIntoView(){}
  click(){this.onclick();}
  classList={toggle(){},add(){}};
  dataset={};style={setProperty(){},getPropertyValue(){return '#abcdef'}};
}
async function run(native){
  let focusIn;
  const main=new Element('main'),sheet=new Element('div'),calls=[];
  const env={addEventListener(){},localStorage:{getItem(){return JSON.stringify({tourDone:true,favorites:['demo2','demo5'],recent:['demo3','demo7']})}},console,Element,performance,matchMedia:()=>({matches:true}),clearInterval(){},setInterval(){},clearTimeout(){},setTimeout(){},
    document:{querySelector(){return null},body:new Element('body'),documentElement:new Element('html'),addEventListener(type,fn){if(type==='focusin')focusIn=fn;},createElement:t=>new Element(t),createElementNS:(_,t)=>new Element(t),
      getElementById:id=>id==='home'?main:id==='sheet'?sheet:new Element('div')}};
  // Permissions Policy can block gamepads even when the API exists.
  let blockedReads=0;
  if(!native){
    env.addEventListener=()=>{};
    env.navigator={getGamepads(){
      blockedReads++;
      throw Object.assign(new Error('Gamepad access denied'),{name:'SecurityError'});
    }};
  }
  env.window=env;
  if(native)env.Thor={send:(method,json)=>{const v=JSON.parse(json);calls.push([method,v]);if(method==='quickSurface'&&v.open)env.receive('quickReady',v.ticket);},buzz(){}};
  vm.createContext(env);
  const markup=fs.readFileSync(process.argv[2]||dir+'index.html','utf8');
  for(const [,src,inline] of markup.matchAll(/<script(?: src="([^"]+)")?>([\s\S]*?)<\/script>/g)){
    vm.runInContext(src?fs.readFileSync(dir+src,'utf8'):inline,env,{filename:src||'preview'});
  }
  const choose=label=>{
    const b=sheet.children[0].children.find(x=>x.tagName==='BUTTON'&&x.children[0].textContent===label);
    assert(b,label+' not found');b.click();
  };
  const key=k=>env.receive('input',k),title=()=>sheet.children[0]?.children[0]?.textContent;
  await Promise.resolve();
  if(native){
    assert.equal(calls.at(-1)[0],'ready');
    env.receive('profile','{"boot":"Off","tourDone":true}',1);
    env.receive('roms',JSON.stringify([{id:'1',uri:'content://demo',title:'<unsafe>',system:'3DS',hasArt:true}]));
    key('a');assert(main.innerHTML.includes('&lt;unsafe&gt;'));assert(!main.innerHTML.includes('<unsafe>'));
    assert(main.innerHTML.includes('/cover/1'));
    // A turn request may arrive after the Details page that owns it has closed.
    env.receive('dual','true');
    const scene=()=>calls.filter(([method])=>method==='scene').at(-1)[1];
    key('y');
    const firstTicket=scene().inspectKey;
    assert(firstTicket&&scene().inspectId==='1');
    key('x');assert.equal(scene().rear,true);
    env.receive('stageTurn',firstTicket);assert.equal(scene().rear,false);
    choose('Turn cartridge');assert.equal(scene().rear,true);
    key('b');assert.equal(scene().inspectKey,undefined);
    key('y');assert.notEqual(scene().inspectKey,firstTicket);
    env.receive('stageTurn',firstTicket);assert.equal(scene().rear,false);
    key('b');env.receive('stageTurn',firstTicket);
    assert(!calls.some(([method])=>method==='launch'));
    env.receive('dual','false');
    key('a');await Promise.resolve();
    const launch=calls.find(x=>x[0]==='launch');assert(launch[1].dual);
    env.receive('launched','1');assert.equal(calls.at(-1)[0],'launch');
    env.receive('departed',launch[1].token);assert.deepEqual(calls.at(-1)[1].recent,['1']);
    env.receive('pause','');env.receive('resume','');
    env.receive('dock','true');assert(main.innerHTML.includes('ld-tv'));
    env.receive('dock','false');assert(!main.innerHTML.includes('ld-tv'));
    env.receive('apps',JSON.stringify([{id:'app',uri:'app',title:'Sample app',system:'Android'}]));
    key('l3');assert(main.innerHTML.includes('Sample app'));
    // Delay the native upper-display acknowledgement while the app drawer
    // is underneath. This renderer has no grid, so record Quick's pad calls.
    const bridge=env.Thor.send,create=env.document.createElement;
    const tickets=[],moves=[];
    env.Thor.send=(name,json)=>{
      if(name==='quickSurface'&&JSON.parse(json).open)tickets.push(JSON.parse(json).ticket);
      else bridge(name,json);
    };
    const launchesBefore=calls.filter(([name])=>name==='launch').length;
    const drawer=main.innerHTML;
    key('quick');key('right');key('a');key('start');env.act('open');
    await Promise.resolve();
    assert(sheet.hidden);
    assert.equal(main.innerHTML,drawer);
    assert.equal(calls.filter(([name])=>name==='launch').length,launchesBefore);
    key('b');
    assert.deepEqual(calls.at(-1),['quickSurface',{open:false,ticket:tickets[0]}]);
    key('quick');key('r');key('down');key('a');
    env.receive('quickReady',tickets[0]);
    assert(sheet.hidden,'A cancelled request cannot open Quick');
    env.document.createElement=tag=>{
      const element=create(tag);
      if(tag==='section')Object.assign(element,{showKey(){},pad(key){moves.push(key);return true;}});
      return element;
    };
    env.receive('quickReady',tickets[1]);
    env.receive('quickReady',tickets[1]);
    assert.equal(title(),'Quick panel');
    assert.deepEqual(moves,['r','down'],'Only the current ticket replays navigation, once');
    env.receive('quickDenied',tickets[1]);
    assert(sheet.hidden);
    env.document.createElement=create;
    env.Thor.send=bridge;
    console.log('Quick handoff, stale acknowledgements and app launch isolation passed.');
    key('a');await Promise.resolve();assert.equal(calls.at(-1)[1].system,'Android');env.receive('resume','');
    key('b');env.act('folder',0);key('y');key('down');key('a');assert.equal(calls.at(-1)[0],'candidates');
    env.receive('candidates','["example.azahar"]');key('down');key('a');
    assert.equal(calls.at(-1)[1].players['3DS'].pkg,'example.azahar');
    env.receive('artSaved','wallpaper');
    assert.equal(env.document.documentElement.dataset.wallpaper,'Custom');
    env.receive('profile',JSON.stringify({boot:'Off',tourDone:true,folders:{all:{screen:'Cover'}}}),1);
    key('a');key('a');await Promise.resolve();
    assert.equal(calls.at(-1)[1].dual,false);env.receive('resume','');
    env.receive('profile',JSON.stringify({boot:'Off',tourDone:true,folders:{all:{screen:'Cover'}},dual:{'1':true}}),1);
    key('a');key('a');await Promise.resolve();
    assert.equal(calls.at(-1)[1].dual,true);env.receive('resume','');
    // A game override can be reset without changing the platform mapping.
    key('y');choose('Launch this game with');
    env.receive('candidates',JSON.stringify({system:'3DS',packages:['org.azahar_emu.azahar']}));
    choose('Azahar');assert.equal(calls.at(-1)[1].titlePlayers['1'].pkg,'org.azahar_emu.azahar');
    choose('Use system default');assert.deepEqual(calls.at(-1)[1].titlePlayers,{});
    key('b');key('b');
    env.receive('playtime',JSON.stringify({id:'1',seconds:3600}));
    env.receive('playtime',JSON.stringify({id:'1',seconds:61}));
    assert.equal(calls.at(-1)[1].playtime['1'],3661);
    key('quick');choose('Player lounge');choose('Share my card');choose('Share code');
    const [share,payload]=calls.at(-1);
    assert.equal(share,'share');assert.deepEqual(Object.keys(payload),['value']);
    assert.match(payload.value,/^TB1-/);assert(!payload.value.includes('unsafe'));
    key('b');key('b');
    key('quick');choose('Notifications');assert.equal(calls.at(-1)[0],'inbox');
    assert.equal(title(),'Quick panel');choose('System controls');
    assert.equal(title(),'Console controls');choose('Sleep & standby');
    assert.equal(calls.at(-1)[1].value,'status');key('b');
    choose('Android settings');assert.equal(calls.at(-1)[0],'settings');
    key('quick');choose('Media lounge');choose('Music');
    assert.deepEqual(calls.at(-1),['media',{value:'music'}]);
    env.act('folder',3);choose('Gallery');
    assert.deepEqual(calls.at(-1),['media',{value:'gallery'}]);
    env.act('folder',3);choose('Photos');assert.deepEqual(calls.at(-1),['media',{value:'photos'}]);
    env.receive('roms',JSON.stringify(Array.from({length:501},(_,i)=>({id:'rom-'+i,uri:'content://test/'+i,title:'Test '+i,system:'GBA'}))));
    key('start');choose('Game library');choose('Scrape now');
    assert.equal(calls.at(-1)[1].games.length,501);
    key('b');key('b');
    // All titles can receive metadata. Paths stay in the launcher.
    env.receive('roms',JSON.stringify([
      {id:'rom-1',uri:'content://private/a',title:'Has cover',system:'3DS',hasArt:true},
      {id:'rom-2',uri:'content://private/b',title:'No cover',system:'3DS'}
    ]));
    key('start');choose('Game library');choose('Scrape now');
    assert.deepEqual(calls.at(-1),['fill',{games:[{id:'rom-1',title:'Has cover',hasMetadata:false,locked:false,'system':'3DS'},{id:'rom-2',title:'No cover',hasMetadata:false,locked:false,'system':'3DS'}]}]);
    key('b');choose('Welcome tour');choose('Skip setup');
    assert.equal(calls.at(-1)[1].tourDone,true);
    key('start');choose('Emulator defaults');choose('Game Boy Advance');
    env.receive('candidates','["com.retroarch.aarch64"]');
    choose('RetroArch 64');choose('gpsp');
    assert.equal(calls.at(-1)[1].players.GBA.core,'gpsp');
    assert.equal(calls.at(-1)[1].players.GBA.pkg,'com.retroarch.aarch64');
    // Launch a different title from Player lounge. The selected cartridge and
    // its screen routing must not depend on how the insertion is animated.
    env.setTimeout=(fn,ms)=>{if(ms===270)queueMicrotask(fn);};
    const games=['Alpha','Bravo'].map(id=>({id,title:id,uri:'content://'+id,system:'GBA'}));
    const chosen=()=>main.innerHTML.match(/aria-label="(Alpha|Bravo)" aria-pressed="true"/)?.[1];
    const launches=()=>calls.filter(([n])=>n==='launch').map(([,v])=>v);
    async function fromLounge(){
      const n=launches().length;
      key('start');choose('Player lounge');choose('Favorites');choose('Bravo');choose('Play');
      await new Promise(resolve=>setImmediate(resolve));
      assert.equal(launches().length,n+1);
      return launches().at(-1);
    }
    for(const mode of ['motion','off','eco','override']){
      const profile={boot:'Off',tourDone:true,favorites:['Bravo'],motion:mode!=='off',eco:mode==='eco',
        folders:{all:{screen:'Release'}},dual:mode==='override'?{Bravo:false}:{},
        titlePlayers:{Bravo:{pkg:'org.saved.player',core:'gpsp'}}};
      env.receive('profile',JSON.stringify(profile),1);
      env.receive('roms',JSON.stringify(games));
      key('a');assert.equal(chosen(),'Alpha');
      const first=await fromLounge();
      assert.equal(first.id,'Bravo');assert.equal(first.dual,mode!=='override',mode);
      assert.equal(first.pkg,'org.saved.player');assert.equal(first.core,'gpsp');
      assert(!('origin' in first));
      assert.equal(chosen(),'Bravo');
      env.receive('launchFailed',JSON.stringify(['stale','Ignored']));
      assert.equal(chosen(),'Bravo');
      env.receive('roms',JSON.stringify(games.slice().reverse()));
      env.receive('launchFailed',JSON.stringify([first.token,'No emulator']));
      assert.equal(chosen(),'Alpha','Restore selection by ID after a rescan');
      env.receive('roms',JSON.stringify(games));
      const retry=await fromLounge();
      env.receive('departed',retry.token);env.receive('pause','');env.receive('resume','');
      assert.equal(chosen(),'Bravo');
      const saved=calls.filter(([n])=>n==='save').at(-1)[1];
      assert.deepEqual(saved.recent,['Bravo']);assert.equal(saved.plays.Bravo,1);
      key('left');assert.equal(chosen(),'Alpha');
      key('quick');choose('Media lounge');choose('Gallery');
      env.receive('pause','');env.receive('resume','');assert.equal(chosen(),'Alpha');
      key('b');
      const folder=main.innerHTML;
      const fromHome=await fromLounge();
      env.receive('launchFailed',JSON.stringify([fromHome.token,'Timed out']));
      assert.equal(main.innerHTML,folder,'Failed launch restores the folder grid');
    }
    // Removing a collection must refresh Home immediately, leaving its game accessible.
    const collection='set:temporary';
    env.receive('profile',JSON.stringify({boot:'Off',tourDone:true,front:[collection],
      collections:{[collection]:{name:'Temporary',ids:['Alpha']}}}),1);
    assert(main.innerHTML.includes('data-id="set:temporary"'));
    key('y');choose('Remove collection');choose('Remove folder only');
    assert(sheet.hidden&&!main.innerHTML.includes('data-id="set:temporary"'));
    const profile=calls.filter(([name])=>name==='save').at(-1)[1];
    assert(!profile.collections[collection]&&!profile.front.includes(collection));
    key('a');assert.equal(chosen(),'Alpha');
    console.log('Player lounge routing, stale failures, rescan, retry, folder return and media selection passed');

    // Drive actual native events with a deterministic clock. An import must
    // not rebuild the entire catalog or write the profile for each image.
    const delayed=new Set(), saves=()=>calls.filter(([k])=>k==='save').map(([,data])=>data);
    env.setTimeout=(fn,ms)=>{if(ms===350)delayed.add(fn);return fn;};
    env.clearTimeout=fn=>delayed.delete(fn);
    const tick=()=>{for(const fn of [...delayed]){delayed.delete(fn);fn();}};
    const savedArt=id=>env.receive('artSaved',id);
    const profileJSON=JSON.stringify({boot:'Off',tourDone:true,music:false,metadata:{
      Alpha:{title:'Alpha',manual:true}
    }});
    const many=Array.from({length:1000},(_,i)=>({...games[0],id:'art'+i,title:'Art '+i}));
    const scan=items=>env.receive('roms',JSON.stringify(items));
    env.receive('profile',profileJSON);scan([...games,...many]);key('a');key('right');
    const original=env.Catalog.build;
    let builds=0;
    env.Catalog.build=(...args)=>{builds++;return original(...args);};
    const before=saves().length;
    savedArt('Alpha');
    const first=[...delayed][0];
    for(const t of many)savedArt(t.id);
    env.receive('metadata',JSON.stringify({id:'Alpha',title:'Overwrite'}));
    env.receive('metadata',JSON.stringify({id:'art0',title:'Updated'}));
    savedArt('missing');savedArt('Alpha');
    assert.equal(delayed.size,1);assert(delayed.has(first),'Do not postpone a busy import');
    assert.equal(builds,0);assert.equal(saves().length,before);
    tick();
    assert.equal(builds,1);assert.equal(saves().length,before+1);
    assert.equal(chosen(),'Bravo');assert(main.innerHTML.includes('/cover/Alpha?v='));
    const snapshot=saves().at(-1);
    assert.equal(Object.keys(snapshot.covers).length,1001);
    assert.equal(snapshot.metadata.Alpha.title,'Alpha');
    assert.equal(snapshot.metadata.art0.title,'Updated');

    // A held tile defers rendering, without deferring storage writes.
    const query=env.document.querySelector;
    env.document.querySelector=selector=>selector.includes(':active')?main:null;
    savedArt('Alpha');tick();
    assert.equal(builds,1);assert.equal(saves().length,before+2);
    assert(saves().at(-1).covers.Alpha>snapshot.covers.Alpha);
    const refreshedAlpha='/cover/Alpha?v='+saves().at(-1).covers.Alpha;
    assert(!main.innerHTML.includes(refreshedAlpha));
    env.document.querySelector=query;tick();
    assert.equal(builds,1);assert.equal(saves().length,before+2);
    assert(main.innerHTML.includes(refreshedAlpha));

    savedArt('Bravo');env.receive('pause','');
    assert.equal(builds,1);assert(saves().at(-1).covers.Bravo);
    assert.equal(delayed.size,0);
    env.receive('resume','');
    assert.equal(builds,1);assert(main.innerHTML.includes('/cover/Bravo?v='+saves().at(-1).covers.Bravo));
    savedArt('Alpha');scan(games);tick();
    assert.equal(builds,2);assert(!main.innerHTML.includes('/cover/Alpha?v='));
    savedArt('Bravo');
    const stale=[...delayed][0], prior=saves().length;
    env.receive('profile',profileJSON);stale();savedArt('Alpha');tick();
    assert.equal(saves().length,prior,'Never write an abandoned batch into another profile');
    assert.equal(delayed.size,0);
    console.log('Artwork bursts, manual metadata, active input, pause, rescan and profile isolation passed.');
    // Source order belongs to a profile. Native progress cannot dismiss an editor.
    env.receive('profile',JSON.stringify({boot:'Off',tourDone:true,scrapeSources:'ggg'}),9);
    scan(games);
    key('start');choose('Scrape');choose('Sources & keys');key('r');
    assert.equal(saves().at(-1).scrapeSources,'rgs');
    choose('Steam');
    assert.equal(saves().at(-1).scrapeSources,'srg');
    key('b');choose('Entire library');
    assert.equal(calls.at(-1)[1].sources,'srg');
    const progress=(state,n=0,session=9)=>env.receive('scrapeRun',
      ['17',state,n,2,n,'By title','2 matched'].join('\t'),session);
    progress('running');assert.equal(title(),'Scraping');
    choose('Pause');assert.deepEqual(calls.at(-1),['scrapeControl',{ticket:17,value:'pause'}]);
    progress('paused');choose('Resume');assert.equal(calls.at(-1)[1].value,'resume');
    progress('running',1);choose('Browse library');assert(sheet.hidden);
    key('start');choose('Scrape');assert.equal(title(),'Scraping');
    key('b');key('start');
    const same=sheet.children[0];
    progress('done',2);
    assert.equal(sheet.children[0],same);
    choose('Scrape');assert.equal(title(),'Scrape report');
    choose('Done');assert.equal(title(),'Scrape');
    env.receive('profile',profileJSON,10);
    scan(games);progress('running',1,9);
    key('start');choose('Scrape');choose('Entire library');
    assert.equal(calls.at(-1)[1].sources,undefined);
    console.log('Scrape order, pause, resume, non-modal progress, stale profiles and reports passed.');

    // A WebView may synchronously send focusin, or refuse DOM focus altogether.
    let reads=0,denyFocus=false;
    function dockElement(){
      const attrs=new Map();
      return Object.assign(new Element('button'),{
        setAttribute:(k,v)=>attrs.set(k,v),getAttribute:k=>attrs.get(k),
        hasAttribute:k=>attrs.has(k),removeAttribute:k=>attrs.delete(k)
      });
    }
    const row=dockElement(), buttons=['Alpha','Bravo','Charlie'].map((name,index)=>{
      const b=dockElement();
      b.dataset={act:'pin',index};
      b.setAttribute('aria-label','Launch '+name);
      b.closest=()=>b;
      b.getClientRects=()=>{reads++;return [{}];};
      b.focus=()=>{if(!denyFocus){env.document.activeElement=b;focusIn({target:b});}};
      b.blur=()=>{env.document.activeElement=null;};
      return b;
    });
    row.querySelectorAll=()=>buttons;
    main.removeAttribute=()=>{};
    env.document.querySelector=s=>s==='.ld-pins'?row:query(s);
    const titles=['Alpha','Bravo','Charlie'].map(id=>({id,title:id,system:'GBA',uri:'content://demo/'+id}));
    env.receive('profile',JSON.stringify({boot:'Off',tourDone:true,music:false,
      pins:titles.map(t=>t.id),layout:{handFoldersCols:2,handFoldersRows:1}}),11);
    env.receive('dual','true');
    env.receive('roms',JSON.stringify(titles));
    buttons[0].focus();
    assert(!row.hasAttribute('data-pin-title'),'Direct focus must not move a tap target');
    reads=0;
    key('right');
    assert.equal(reads,1,'Only one layout read despite synchronous focusin');
    assert.equal(row.getAttribute('data-pin-title'),'Bravo');
    assert.equal(buttons[1].getAttribute('data-dock-key'),'','Respect reduced motion');
    denyFocus=true;
    key('right');
    assert.equal(row.getAttribute('data-pin-title'),'Charlie');
    assert(!buttons[1].hasAttribute('data-dock-key'));
    assert(buttons[2].hasAttribute('data-dock-key'));
    key('b');
    assert(!row.hasAttribute('data-pin-title'));
    const directions=[];
    env.Motion.transition=(_,dir)=>directions.push(dir);
    key('left');key('right');
    assert.deepEqual(directions,['prev','next'],'Page wrap follows the pressed direction');
    console.log('Dock caption, focus re-entry, reduced motion, denied focus and page wrap passed.');
    return;
  }
  assert(blockedReads>0,'Browser startup exercised the blocked gamepad API');
  assert.match(main.innerHTML,/ld-folders/);
  assert.equal((main.innerHTML.match(/class="ld-folder /g)||[]).length,8);
  key('r');assert.match(main.innerHTML,/2 \/ 2/);key('l');
  key('a');assert.match(main.innerHTML,/ld-games/);key('right');
  assert.match(main.innerHTML,/aria-label="Ember Vale" aria-pressed="true"/);
  key('x');key('b');key('right');key('a');assert(main.innerHTML.includes('Ember Vale'));
  key('b');key('left');key('a');key('y');assert.equal(title(),'Ember Vale');key('b');
  key('r3');assert.match(main.innerHTML,/ld-shelf/);key('b');key('a');assert.match(main.innerHTML,/ld-shelf/);
  key('start');assert.equal(title(),'Settings');
  assert.deepEqual(sheet.firstElementChild.children.filter(el=>el.tagName==='H3').map(el=>el.textContent),['Home','Games','Device','Apps','System']);
  key('r');key('a');assert.equal(title(),'Game library');key('b');
  key('a');assert.equal(title(),'Game library');key('b');key('l');key('down');key('a');assert.equal(title(),'Appearance');
  key('a');choose('Sakura');assert.equal(env.document.documentElement.dataset.theme,'Sakura');
  key('b');key('b');assert(sheet.hidden);key('b');key('right');key('x');
  assert.match(main.innerHTML,/aria-label="Favorites, 3 titles" aria-pressed="true"/);
  key('y');assert.equal(title(),'Favorites');key('b');key('a');key('a');await Promise.resolve();
  key('b');key('r3');assert.equal(title(),'Grid layout');key('down');key('a');
  assert.match(main.innerHTML,/--cols:5/);key('b');
  key('y');choose('Move on grid');key('right');key('a');
  assert.match(main.innerHTML,/Move on grid|Favorites/);
  assert(/aria-label="All games, [^"]*"[\s\S]*aria-label="Favorites, /.test(main.innerHTML));
  key('y');choose('Move on grid');key('left');key('b');
  assert(/aria-label="All games, [^"]*"[\s\S]*aria-label="Favorites, /.test(main.innerHTML));
  key('start');choose('Controls');assert.equal(title(),'Controls');key('b');choose('Appearance');choose('Widgets');choose('Soundtrack');
  assert.match(main.innerHTML,/Petal Post/);
  key('b');choose('Motion studio');choose('Preview launch');await Promise.resolve();assert.equal(title(),'Motion studio');
  env.act('settings');choose('Grid layout');
  for(const height of [3,4,5,1,2]){
    choose('Folder rows');assert(main.innerHTML.includes('--rows:'+height));
  }
  choose('Folder view');assert.match(main.innerHTML,/ld-reel/);
  key('b');key('b');const carousel=main.innerHTML;key('right');
  assert.notEqual(main.innerHTML,carousel);
  assert.equal(env.Motion.boots.length,24);assert.equal(env.Themes.names.length,31);assert(env.Themes.names.includes('Pearl Mint'));
  assert.equal(env.Motion.launches.length,4);assert.equal(env.Sound.tracks.length,22);
}
(async()=>{await run(false);await run(true);console.log('Folder, shelf, theme, paging and Android bridge state tests passed')})().catch(e=>{console.error(e);process.exitCode=1});

// A full grid has one tray animation and thirty individual cartridge animations.
{
  const active=new Set(),media=new EventTarget(),doc=new EventTarget();
  class Tray {
    animate(){
      const anim={cancel(){assert(active.delete(anim),'cancelled twice');}};
      active.add(anim);return anim;
    }
    querySelectorAll(){return Array.from({length:30},()=>new Tray());}
  }
  doc.querySelector=()=>new Tray();
  const window={};
  vm.runInNewContext(fs.readFileSync(dir+'motion.js','utf8'),{window,document:doc,Element:Tray,matchMedia:()=>media});
  const motion=window.Motion;
  for(const stop of [motion.skip,()=>media.dispatchEvent(new Event('change')),()=>{
    doc.hidden=true;doc.dispatchEvent(new Event('visibilitychange'));
  }]){
    motion.transition('Ripple');
    assert.equal(active.size,31);
    stop();
    assert.equal(active.size,0);
  }
  motion.transition('Unfold');
  assert.equal(active.size,0,'background transitions disabled');
}
