/* Launcher preferences are independent of per-title display policy. */
window.Routes = (() => {
  'use strict';
  const azahar='org.azahar_emu.azahar';
  const retro=['com.retroarch.aarch64','com.retroarch','com.retroarch.ra32'];
  const names=new Map([
    [azahar,'Azahar'],['io.github.lime3ds.android','Azahar / Lime3DS'],
    ['io.github.rfandango.azahar','Azahar variant'],['io.github.azaharplus.android','Azahar Plus'],
    [retro[0],'RetroArch 64'],[retro[1],'RetroArch'],[retro[2],'RetroArch 32']
  ]);
  // The package IDs mirror Emulators.java. Presets describe a possible route,
  // while Android's candidate query is the only installation signal.
  const presets=new Map([
    ['Peanuts Native',['dev.nxnative.android.peanuts','dev.nxnative.android','dev.nxnative.android.play','dev.nxnative.android.peanuts.plus']],
    ['Switch',['dev.eden.eden_emulator','org.yuzu.yuzu_emu','org.yuzu.yuzu_emu.ea']],
    ['3DS',[azahar,'io.github.rfandango.azahar','io.github.lime3ds.android','io.github.azaharplus.android','org.citra.citra_emu']],
    ['NDS',['me.magnum.melondualds','me.magnum.melondualds.playstore','me.magnum.melonds','com.dsemu.drastic']],
    ['GameCube',['org.dolphinemu.dolphinemu','org.dolphinemu.handheld','org.dolphinemu.mmjr','org.dolphinemu.mmjr3']],
    ['Wii U',['info.cemu.cemu']],
    ['PS1',['com.nanodata.armsx','com.nanodata.armsx1','com.github.stenzek.duckstation']],
    ['PS2',['come.nanodata.armsx2','come.nanodata.armsx2.debug','xyz.aethersx2.android']],
    ['PS3',['com.armsx3','com.armsx3.play']],
    ['PSP',['org.ppsspp.ppsspp','org.ppsspp.ppssppgold']],
    ['Dreamcast',['com.flycast.emulator','io.recompiled.redream']],
    ['NAOMI',['com.flycast.emulator']],
    ['N64',['org.mupen64plusae.v3.fzurita','org.mupen64plusae.v3.fzurita.pro']],
    ['Saturn',['org.devmiyax.yabasanshioro2.pro','org.devmiyax.yabasanshioro2']]
  ]);
  presets.set('Wii',presets.get('GameCube'));
  const labels={
    'Peanuts Native':['Peanuts Native','Peanuts Native test','Peanuts Native Play','Peanuts Plus'],
    Switch:['Eden','Yuzu','Yuzu Early Access'],
    '3DS':['Azahar','Azahar variant','Azahar / Lime3DS','Azahar Plus','Citra'],
    NDS:['melonDS Dual','melonDS Dual Play','melonDS','DraStic'],
    GameCube:['Dolphin','Dolphin Handheld','Dolphin MMJR','Dolphin MMJR3'],
    'Wii U':['Cemu'],PS1:['ARMSX','ARMSX1','DuckStation'],
    PS2:['ARMSX2','ARMSX2 Debug','AetherSX2'],PS3:['ARMSX3','ARMSX3 Play'],
    PSP:['PPSSPP','PPSSPP Gold'],Dreamcast:['Flycast','Redream'],
    N64:['M64Plus FZ','M64Plus FZ Pro'],Saturn:['Yaba Sanshiro Pro','Yaba Sanshiro']
  };
  for(const [system,values] of Object.entries(labels))
    values.forEach((name,index)=>names.set(presets.get(system)[index],name));

  const cores=new Map([
    ["NDS", ["melondsds", "melonds", "desmume"]],
    ["GameCube", ["dolphin"]],
    ["Wii", ["dolphin"]],
    ["Wii U", ["cemu"]],
    ["PS1", ["pcsx_rearmed", "mednafen_psx_hw", "swanstation"]],
    ["PS2", ["armsx2"]],
    ["PSP", ["ppsspp"]],
    ["Dreamcast", ["flycast"]],
    ["NAOMI", ["flycast"]],
    ["NES", ["fceumm", "nestopia"]],
    ["SNES", ["snes9x", "bsnes", "snes9x2010"]],
    ["N64", ["mupen64plus_next", "parallel_n64"]],
    ["GB", ["gambatte", "sameboy", "mgba"]],
    ["GBC", ["gambatte", "sameboy", "mgba"]],
    ["GBA", ["mgba", "vba_next", "gpsp"]],
    ["Genesis", ["genesis_plus_gx", "picodrive"]],
    ["Master System", ["genesis_plus_gx", "gearsystem", "picodrive"]],
    ["Game Gear", ["genesis_plus_gx", "gearsystem"]],
    ["Sega CD", ["genesis_plus_gx", "picodrive"]],
    ["Saturn", ["mednafen_saturn", "yabause", "kronos"]],
    ["Arcade", ["fbneo", "mame2003_plus", "mame"]],
    ["PC Engine", ["mednafen_pce_fast"]],
    ["Atari 2600", ["stella", "stella2014"]],
    ["Atari 7800", ["prosystem"]],
    ["Lynx", ["handy"]],
    ["WonderSwan", ["mednafen_wswan"]],
    ["Virtual Boy", ["mednafen_vb"]],
    ["Neo Geo Pocket", ["mednafen_ngp"]],
    ["Sega 32X", ["picodrive"]],
    ["SG-1000", ["gearsystem"]],
    ["PC Engine CD", ["mednafen_pce_fast"]],
    ["SuperGrafx", ["mednafen_supergrafx"]],
    ["PC-FX", ["mednafen_pcfx"]],
    ["3DO", ["opera"]],
    ["CD-i", ["same_cdi"]],
    ["Atari 5200", ["a5200"]],
    ["Atari Jaguar", ["virtualjaguar"]],
    ["Atari ST", ["hatari"]],
    ["Atari 800", ["atari800"]],
    ["Amiga", ["puae"]],
    ["C64", ["vice_x64"]],
    ["MSX", ["bluemsx"]],
    ["ZX Spectrum", ["fuse"]],
    ["Amstrad CPC", ["cap32"]],
    ["ColecoVision", ["gearcoleco"]],
    ["Intellivision", ["freeintv"]],
    ["Vectrex", ["vecx"]],
    ["Odyssey 2", ["o2em"]],
    ["Pokémon Mini", ["pokemini"]],
    ["Game & Watch", ["gw"]],
    ["DOS", ["dosbox_pure"]],
    ["ScummVM", ["scummvm"]],
    ["Doom", ["prboom"]],
    ["Sharp X68000", ["px68k"]],
    ["PC-88", ["quasi88"]]
  ]);
  const platforms=new Map([['GB','Game Boy'],['GBC','Game Boy Color'],['GBA','Game Boy Advance'],['3DS','Nintendo 3DS'],['NDS','Nintendo DS'],['Peanuts Native','Peanuts Native'],['Switch','Switch'],['PS3','PS3']]);
  const platform=id=>platforms.get(id)||id;
  const packagePattern=/^[A-Za-z][\w]*(?:\.[A-Za-z][\w]*)+(?:\/\.?[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*)*)?$/;
  const corePattern=/^[A-Za-z0-9_]+$/;
  const string=value=>typeof value==='string'?value.trim():'';
  const version=pkg=>pkg.split('/')[0];
  const peanutFamily=id=>id==='dev.nxnative.android'||id.startsWith('dev.nxnative.android.');
  // Empty means an untagged Switch game can be paired manually. Null rejects
  // other formats, ambiguous IDs, DLC and updates. Never infer from a folder.
  function switchId(game){
    const file=string(game?.path).split('/').pop();
    if(game?.system==='Switch'){
      if(!/[.](?:nsp|xci)$/i.test(file))return null;
    // Only use .nutshell payloads parsed via Import Frontend folder.
    }else if(game?.system!=='Peanuts Native'||!/^content:\/\//.test(game.uri)||!/[.]nup$/i.test(file)){
      return null;
    }
    const ids=file.match(/\[[A-Fa-f0-9]{16}\]/g);
    if(!ids)return game.system==='Switch'?'':null;
    if(ids.length!==1)return null;
    const id=ids[0].slice(1,-1).toUpperCase();
    return /^01[A-F0-9]{11}000$/.test(id)?id:null;
  }
  const wrongFormat=(system,pkg)=>system!=='Peanuts Native'&&peanutFamily(version(pkg));
  const routeHint='Peanuts Native needs .nup or .nutshell. Choose another launcher.';
  function create({profile,roms,apps,native,menu,field,save,say,request,audit}){
    const override=t=>t.id && Object.prototype.hasOwnProperty.call(profile().titlePlayers,t.id)
      ?profile().titlePlayers[t.id]:null;
    function resolve(t){
      const base=profile().players[t.system];
      const choice=override(t)||base;
      return {pkg:string(choice?.pkg),core:string(choice?.core),
        dual:typeof base?.dual==='boolean'?base.dual:(
          ['3DS','NDS','Peanuts Native'].includes(t.system) ||
          (t.system==='Android' && peanutFamily(t.id||'')))};
    }
    function appName(pkg){
      const key=version(pkg);
      return apps().find(app=>app.id===key)?.title||names.get(key)||key||'Automatic';
    }
    function label(t){
      const {pkg,core}=resolve(t);
      const isRetro=retro.includes(version(pkg));
      const selected=core||(isRetro?cores.get(t.system)?.[0]:'');
      const suffix=selected&&(isRetro||!pkg)?' · '+selected:'';
      return (t.id&&!override(t)?'Default · ':'')+appName(pkg)+suffix;
    }
    // One local package snapshot for the whole library. A detected launcher
    // is a candidate only. Private core files and emulator setup stay unknown.
    let auditNumber=0;
    function investigate(title,exit,retry,report,loading='Finding available apps…'){
      const owner=profile(),token=String(++auditNumber);
      const waiting=menu(title,[],exit,0,loading);
      const complete=data=>{
        if(waiting.isConnected&&owner===profile())report(data);
      };
      const timer=setTimeout(()=>complete(null),5000);
      waiting.onExit=()=>clearTimeout(timer);
      waiting.libraryChanged=retry;
      waiting.auditReady=data=>{if(data?.token===token)complete(data);};
      audit(token);
    }
    function inventory(snapshot){
      const visible=Array.isArray(snapshot?.installed)?new Set(snapshot.installed):null;
      const auto=visible?snapshot.automatic||{}:{};
      const labels=new Map(apps().map(app=>[app.id,app.title]));
      function inspect(system,{pkg,core}){
        const id=version(pkg)||string(auto[system]);
        const isRetro=retro.includes(id);
        const selectedCore=isRetro?(core||cores.get(system)?.[0]||'')
          .replace(/_libretro(?:_android)?(?:\.so)?$/i,''):'';
        let issue='';
        if(pkg&&(!packagePattern.test(pkg)||id==='dev.thor.cartigantest'||id==='dev.thor.cartiganpreview316'||id==='dev.thor.home'))issue='Invalid package';
        else if(wrongFormat(system,id))issue='Incompatible launcher';
        else if(isRetro&&!corePattern.test(selectedCore))issue='Choose a core';
        else if(visible&&!id)issue='No auto match';
        else if(visible&&!visible.has(id))issue='App not detected';
        const name=(pkg?'':'Auto · ')+(labels.get(id)||names.get(id)||id||'Device selection');
        return {id,issue,isRetro,name:name+(selectedCore?' · '+selectedCore:'')};
      }
      return {visible,inspect};
    }
    function readiness(back,selected='',offset=0,focus=0){
      const retry=()=>readiness(back,selected,offset,focus);
      const exit=()=>selected?readiness(back,'',0,selected):back();
      if(!native||!roms().length)return report(null);
      investigate('Launcher check',exit,retry,report);

      function report(snapshot){
        const {visible,inspect}=inventory(snapshot);
        const bySystem=new Map();
        let total=0;
        for(const game of roms()){
          if(!game.system||game.system==='Android')continue;
          if(!bySystem.has(game.system)){
            const system=game.system;
            bySystem.set(system,{system,base:inspect(system,resolve({system})),count:0,issues:0,overrides:[]});
          }
          const group=bySystem.get(game.system);
          let route=group.base;
          if(override(game)){
            route=inspect(game.system,resolve(game));
            group.overrides.push({game,route});
          }
          if(route.issue)group.issues++;
          total++;
          group.count++;
        }
        const systems=Array.from(bySystem.values()).sort((a,b)=>b.issues-a.issues||
          platform(a.system).localeCompare(platform(b.system)));
        const issues=systems.reduce((sum,g)=>sum+g.issues,0);
        const note=!native?'Preview only. Installed apps and cores are unknown.':
          visible?'App detection only. Check core installation and file support in the emulator.':
          'App detection unavailable. Showing saved choices only.';
        const here=bySystem.get(selected);
        const summary=total?total+(total===1?' game':' games')+' · '+issues+' to fix. '+note:
          'Scan a ROM folder to check its launchers.';
        const rows=systems.map(({system,count,issues,overrides,base})=>[
          platform(system)+' · '+count,()=>readiness(back,system),
          issues?issues+' to fix':overrides.length?overrides.length+(overrides.length===1?' override':' overrides'):base.name
        ]);
        if(native&&total)rows.push(['Check again',()=>readiness(back),'Refresh apps']);
        if(!here){
          const i=typeof focus==='string'?systems.findIndex(g=>g.system===focus):0;
          const page=menu('Launcher check',rows,back,Math.max(0,i),summary);
          page.libraryChanged=()=>readiness(back);
          return;
        }

        const {system,base,overrides,count}=here;
        const size=10;
        const first=Math.min(offset,Math.floor(Math.max(0,overrides.length-1)/size)*size);
        const defaults=count-overrides.length;
        const line=defaults+(defaults===1?' uses':' use')+' the default · '+
          overrides.length+(overrides.length===1?' override. ':' overrides. ')+note;
        const options=[['Edit system default',()=>open({system},retry),
          (base.issue?base.issue+' · ':'')+base.name]];
        overrides.sort((a,b)=>Number(!!b.route.issue)-Number(!!a.route.issue));
        for(const {game,route} of overrides.slice(first,first+size)){
          options.push([game.title,i=>{
            const live=roms().find(t=>t.id===game.id&&t.system===system);
            if(!live)return retry();
            open(live,()=>readiness(back,system,first,i));
          },route.issue||route.name]);
        }
        if(first)options.push(['Previous games',()=>readiness(back,system,first-size)]);
        if(first+size<overrides.length)options.push(['More games',()=>readiness(back,system,first+size)]);
        const page=menu(platform(system)+' launchers',options,exit,
          Math.min(Number(focus)||0,options.length-1),line);
        page.libraryChanged=retry;
      }
    }

    // Use the same package snapshot as Launcher check but assess the unsaved
    // selection, even if the user has not scanned this console's games yet.
    function checkChoice(system,draft,exit){
      const refresh=()=>checkChoice(system,draft,exit);
      if(native)investigate('Check choice',exit,refresh,report,'Checking installed apps…');
      else report(null);
      function report(snapshot){
        const {visible,inspect}=inventory(snapshot);
        const {id,name,issue,isRetro}=inspect(system,draft);
        const status=issue||(!native?'Preview only':visible?'App detected':'Detection unavailable');
        let uses=0,overrides=0;
        for(const game of roms()){
          if(game.system!==system)continue;
          if(override(game))overrides++;
          else uses++;
        }
        const scope=uses+(uses===1?' uses':' use')+' this choice · '+
          overrides+(overrides===1?' override':' overrides');
        const tip=issue==='No auto match'?'Choose a player or install one and check again.':
          issue==='App not detected'?'Check the package and the active Android profile.':
          issue==='Invalid package'?'Choose another launcher.':
          issue==='Incompatible launcher'?routeHint:
          isRetro?'Install the selected core in RetroArch. Private cores cannot be verified.':
          !visible?'App detection needs a reply from Android.':
          'Activity and file support are unverified.';
        const lines=[status+' · '+name,draft.pkg||id,draft.once?'One launch only':scope,tip];
        const rows=[['Keep editing',exit,'Unsaved']];
        if(native)rows.push(['Check again',refresh,'Refresh apps']);
        const page=menu(platform(system)+' choice',rows,exit,0,lines.filter(Boolean).join('\n'));
        page.libraryChanged=refresh;
      }
    }
    function all(back,index=0,boot=false){
      const counts=new Map();
      for(const {system} of roms())counts.set(system,(counts.get(system)||0)+1);
      const systems=[...new Set([...platforms.keys(),...cores.keys(),...counts.keys(),...Object.keys(profile().players)])]
        .filter(s=>s&&s!=='Android').sort((a,b)=>Number(counts.has(b))-Number(counts.has(a))||
          Number(!!profile().players[b])-Number(!!profile().players[a])||platform(a).localeCompare(platform(b)));
      const rows=systems.map(system=>[
        platform(system)+(counts.has(system)?' · '+counts.get(system):''),
        ()=>open({system},()=>all(back,system,boot),boot),label({system})
      ]);
      if(!boot)rows.unshift(['Launcher check',()=>readiness(()=>all(back)),roms().length+(roms().length===1?' game':' games')]);
      const start=typeof index==='string'?Math.max(0,systems.indexOf(index)+(boot?0:1)):index;
      if(boot)return menu('Boot emulator',rows,back,start,
        'Select a console, then choose its emulator. Individual game choices take priority.');
      menu('Default launchers',rows,back,start,
        'Choose a system to set its launcher and RetroArch core. Use Y on a game to override it.');
    }
    function open(t,back,boot=false,once=null){
      // A trial shares the boot editor, but its choice lives only in this menu.
      const draft=boot?{...resolve(t),once}:null;
      if(!native)return editor(t,back,[],0,draft);
      function discover(){
        menu(platform(t.system),[],back,0,'Looking for installed emulators…');
        request(t.system,result=>{
          // Older Android builds return a bare array.
          const packages=Array.isArray(result)?result:result?.packages;
          if(!Array.isArray(packages)){
            return menu(platform(t.system),[
              ['Check again',discover],
              ['Choose manually',()=>editor(t,back,[],0,draft)]
            ],back,0,'Android could not check installed players. You can still enter a package.');
          }
          editor(t,back,packages.filter(pkg=>typeof pkg==='string'&&packagePattern.test(pkg)),0,draft);
        });
      }
      discover();
    }
    // Keep the filter inside this menu. Only the selected Android package
    // can become part of the launch settings.
    function stillInstalled(pick,available){
      return !pick||apps().some(app=>app.id===pick.id&&app.title===pick.title&&available(app));
    }
    function appPicker(available,exit,select,action){
      const fold=text=>text.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().replace(/ς/g,'σ');
      function browse(query='',offset=0){
        const terms=fold(query).split(/\s+/).filter(Boolean);
        const hits=apps().filter(app=>{
          if(!available(app))return false;
          const text=fold(app.title+' '+app.id);
          return terms.every(word=>text.includes(word));
        });
        const size=12;
        const first=Math.min(offset,Math.max(0,Math.floor((hits.length-1)/size)*size));
        const again=()=>browse(query,first);
        const find=()=>field('Search installed apps',query,text=>browse(text.trim()),again,
          'Search by app name or Android package. You can combine words.');
        const rows=[['Search installed apps',find,query||'Name or ID']];
        if(query)rows.push(['Clear search',()=>browse(),'All apps']);
        for(const app of hits.slice(first,first+size)){
          rows.push([app.title||app.id,()=>{
            if(!page.isConnected)return;
            if(!stillInstalled(app,available)){
              return menu('App list changed',[['Refresh apps',again]],exit,0,'Choose the emulator again.');
            }
            select({id:app.id,title:app.title});
          },app.id]);
        }
        if(first)rows.push(['Previous apps',()=>browse(query,first-size)]);
        if(first+size<hits.length)rows.push(['More apps',()=>browse(query,first+size)]);
        const range=hits.length?(first+1)+'–'+Math.min(first+size,hits.length)+' of '+hits.length:'No matches';
        const page=menu('Other installed app',rows,exit,0,range+' · '+action+
          ' Choose an emulator that accepts Android file links.');
      }
      browse();
    }
    function editor(t,back,installed,index=0,draft=null){
      const {system}=t;
      const title=!!t.id;
      const owner=profile();
      const current=draft||resolve(t);
      // Keep the source identity in this draft only. A preset, typed package
      // or automatic selection replaces it even if the package string matches.
      const checkPick=pick=>{
        if(stillInstalled(pick,available))return true;
        say('App list changed. Choose the emulator again.');
        return false;
      };
      const update=(patch,i=0,pick=null)=>{
        if(owner!==profile()||!checkPick(pick))return;
        if(patch?.pkg&&wrongFormat(system,patch.pkg))return say(routeHint);
        if(draft)return editor(t,back,installed,0,{...draft,...patch,pick});
        if(title&&!roms().some(game=>game.id===t.id&&game.uri===t.uri&&game.system===system)){
          back();
          return say('Library changed. Check the game again.');
        }
        const p=profile();
        if(!title)p.players[system]={...current,...patch};
        else if(!patch)delete p.titlePlayers[t.id];
        else p.titlePlayers[t.id]={pkg:current.pkg,core:current.core,...patch};
        save();
        editor(t,back,installed,i);
      };
      const rows=[];
      if(draft){
        const selected=appName(draft.pkg)+(draft.core?' · '+draft.core:'');
        rows.push([draft.once?'Launch once':'Apply',()=>{
          if(draft.once&&!page.isConnected)return;
          if(owner!==profile()||!checkPick(draft.pick))return;
          const id=version(draft.pkg);
          if(wrongFormat(system,id))return say(routeHint);
          if(draft.pkg&&(!packagePattern.test(draft.pkg)||id==='dev.thor.home'||id==='dev.thor.cartigantest'||id==='dev.thor.cartiganpreview316'))
            return say('Choose a valid emulator package');
          if(retro.includes(id)&&!corePattern.test(draft.core||cores.get(system)?.[0]||''))
            return say('Choose a RetroArch core first');
          if(draft.once)return draft.once({pkg:draft.pkg,core:draft.core},()=>checkPick(draft.pick));
          // Only change this system. Never erase per-title or display overrides.
          profile().players[system]={...resolve(t),pkg:draft.pkg,core:draft.core};
          save();
          back();
        },selected]);
        rows.push(['Check choice',i=>checkChoice(system,draft,()=>editor(t,back,installed,i,draft)),draft.once?'Before launch':'Before saving']);
      }
      if(title)rows.push(['Use system default',()=>update(draft?resolve({system}):null),label({system})]);
      rows.push(['Automatic selection',i=>update({pkg:'',core:''},i),current.pkg?'Device lookup':'Selected']);
      const returnTo=i=>()=>editor(t,back,installed,i,draft);
      const selectedCore=retro.includes(version(current.pkg))?(current.core||cores.get(system)?.[0]):'';
      const pickCore=(pkg,i,pick=null)=>{
        const choose=core=>update({pkg,core},i,pick);
        const presets=cores.get(system)||[];
        const choices=presets.map(core=>[core,()=>choose(core),selectedCore===core?'Selected':'']);
        choices.push(['Other core',()=>field('Core name',current.core,value=>{
          value=value.trim().replace(/_libretro(?:_android)?(?:\.so)?$/i,'');
          if(!corePattern.test(value))return say('Use letters, numbers and underscores only');
          choose(value);
        },()=>pickCore(pkg,i,pick),'Enter a core name such as gambatte or its libretro filename.'),selectedCore&&!presets.includes(selectedCore)?selectedCore:'Enter name']);
        if(presets.length)choices.push(['Use platform core',()=>choose(''),presets[0]]);
        const selected=choices.findIndex(row=>row[0]===selectedCore);
        menu('RetroArch core',choices,returnTo(i),selected<0&&selectedCore?presets.length:Math.max(0,selected),
          'Choose a core for '+appName(pkg)+'. Install the core in RetroArch first.');
      };
      const coreRow=['RetroArch core',i=>{
        if(retro.includes(version(current.pkg)))pickCore(current.pkg,i,draft?.pick);
        else pickCore(installed.find(x=>retro.includes(x))||retro[0],i);
      },selectedCore||'Choose'];
      if(cores.has(system))rows.push(coreRow);
      const packages=new Set(installed);
      if(draft||system==='Switch'||system==='Peanuts Native'){
        for(const pkg of presets.get(system)||[])packages.add(pkg);
      }else if(system==='3DS')packages.add(azahar);
      if(cores.has(system)&&!installed.some(pkg=>retro.includes(pkg)))packages.add(retro[0]);
      for(const pkg of packages){
        if(wrongFormat(system,pkg))continue;
        const present=installed.includes(pkg);
        const isRetro=retro.includes(pkg);
        const found=present?'Installed':native?'Not detected':'Preset';
        const state=current.pkg===pkg?'Selected · '+found:found;
        rows.push([appName(pkg),i=>isRetro?pickCore(pkg,i):update({pkg,core:''},i),
          isRetro?state+' · Choose core':state]);
      }
      const available=app=>app.system==='Android'&&app.id===app.uri&&!app.id.includes('/')&&
        packagePattern.test(app.id)&&!wrongFormat(system,app.id)&&
        !['dev.thor.home','dev.thor.cartigantest','dev.thor.cartiganpreview316'].includes(app.id);
      if(native&&apps().some(available)){
        const action=draft?'Review your choice before continuing.':
          title?'Saves for this game.':'Sets the '+platform(system)+' default.';
        rows.push(['Other installed app',i=>appPicker(available,returnTo(i),pick=>{
          const pkg=pick.id;
          if(retro.includes(pkg))pickCore(pkg,i,pick);
          else update({pkg,core:''},i,pick);
        },action),'Search or browse']);
      }
      rows.push(['Custom package or activity',i=>field('Android package',current.pkg,value=>{
        if(!packagePattern.test(value)||['dev.thor.home','dev.thor.cartigantest','dev.thor.cartiganpreview316'].includes(version(value)))return say('Enter a package such as com.example.player or com.example.player/.Main');
        // A typed RetroArch package needs the same core selection as a detected app.
        if(retro.includes(version(value)))return pickCore(value,i);
        update({pkg:value,core:''},i);
      },returnTo(i),'Use a package ID or package/.Activity. The app needs to accept Android file links.'),current.pkg||'Enter ID']);
      if(!cores.has(system)&&system!=='Peanuts Native')rows.push(coreRow);
      if(!title&&!draft)rows.push(['Release lower screen',i=>update({dual:!current.dual},i),current.dual?'Yes':'No']);
      const scope=title?'Only this game':'All '+platform(system)+' games without overrides';
      const note=native?'Presets marked “Not detected” need installation.':'Preview only. Emulator detection runs on Android.';
      let page;
      if(draft){
        if(draft.once){
          const route=draft.pkg||'Automatic selection';
          const note=native?'Your saved choices stay the same.':'Preview only. No app will open.';
          page=menu('Try another emulator',rows,back,index,
            t.title+' · '+platform(system)+'\n'+route+'\n'+note);
          return page;
        }
        const info=native?'Only detected apps are marked installed.':'Preview only. Presets do not confirm installation.';
        return menu('Boot emulator · '+platform(system),rows,back,index,
          'Choose a launcher, then Apply. B cancels. '+info+' Automatic tries matching apps in order.');
      }
      menu(title?t.title:platform(system)+' defaults',rows,back,index,scope+' · '+label(t)+'\n'+note);
    }
    function launchIssue(t,trial){
      return t.system!=='Android'&&wrongFormat(t.system,(trial||resolve(t)).pkg)?routeHint:'';
    }
    return {resolve,label,launchIssue,all,trial:(t,back,run)=>open(t,back,true,run),bootList:back=>all(back,0,true),
      boot:(system,back)=>open({system},back,true),system:(system,back)=>open({system},back),title:open};
  }
  function artworkSystems(){
    return new Set(['Android',...platforms.keys(),...presets.keys(),...cores.keys()]);
  }
  return {create,artworkSystems,platform,peanutFamily,switchId,peanuts:()=>presets.get('Peanuts Native').slice()};
})();
