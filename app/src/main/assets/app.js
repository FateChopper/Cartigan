(() => {
'use strict';
const native=window.Thor, sheet=document.getElementById('sheet'), toast=document.getElementById('toast');
// Keep reduced rendering local to the WebView. Never store it in the profile.
const virtualRenderer=!!(native&&typeof native.reducedRendering==='function'&&native.reducedRendering());
let waitingForInput=virtualRenderer;
function activatePlayback(){
  if(!waitingForInput||!ready||paused)return;
  waitingForInput=false;
  applyScene();
  updateMusic(true);
}
if(virtualRenderer){
  document.documentElement.dataset.rendering='reduced';
  document.addEventListener('pointerdown',activatePlayback,true);
  document.addEventListener('keydown',activatePlayback,true);
}
const dimSeconds=[5,15,30,45,60,90,120,180];
const dimLevels=[3,5,8,10,12,15,18,20];
const fadeMinutes=[0,1,3,5,15];
const sceneryChoices={
  wallPace:['Slow','Normal','Lively'],
  upperIcons:['All','Half','None'],lowerIcons:['All','Half','None']
};
const defaults=()=>({
  scrapeSources:'grs',
  wallPace:'Normal',upperIcons:'All',lowerIcons:'All',
  cleanHome:true, homeHints:false, homeShapes:'Soft', homeCounts:true, folderCaption:'Name + count', folderFinish:'Classic', folderArt:'Fan', folderNames:'All',
  theme:'Mint Waves', keycapTheme:'Auto', accent:'', wallpaper:'Auto', animated:true, wallCompat:false, wallStamp:'', dim:35,
  boot:'Twin light', style:'Magnetic', transition:'Glide', shell:'Pearl',
  themedVolume:true, bambooPiano:false, music:true, sfx:true, haptics:true, track:'Auto', musicVolume:65, sfxVolume:75, vibration:60,
  musicStars:[], musicQueue:[], musicShelf:'all', eq:{}, cueStyles:{}, pulseLevels:{},
  hubTiles:[], hubExtras:[], ribbonSlots:[], ribbonOn:true, ribbonStyle:{},
  layout:{}, layoutSlots:{}, workshopSets:{}, shelfSpecs:{}, dual:{},
  folders:{}, front:[], collections:{}, order:[], signature:'', glance:'Off', gameGlance:'Same as Home', pins:[], rules:[],
  favorites:[], recent:[], later:[], plays:{}, playtime:{}, metadata:{}, covers:{},
  journalEntries:{}, journalFilter:'All titles', journalPrivate:false,
  players:{}, titlePlayers:{}, switchPairs:{}, peanutLinks:{}, peanutHome:true, avatar:{}, friends:[], widgets:['Clock','Battery','Date'],
  saverMinutes:0, idleDim:true, idleLevel:15, idleDelay:5, blackAfter:0, companionSpin:true, lights:false, lightLevel:40, lightSingle:false, lightRegion:'Accents',
  companionTitles:{}, companionSystems:{}, companionFace:'Spotlight', companionGallery:false, gameTools:true, labels:true, tourDone:false, eco:false, motion:true,
  displayReading:{}, tvInset:0, tvGuide:true, display:'auto', panel:true, swapped:false
});
const systems=['3DS','Switch','Dreamcast','NDS','PS2','GBA'];
const demo=['Alpine Rush','Ember Vale','Orbital Drift','Tropic Rally','Moonlit Harbor','Bloom Brigade','Circuit 84','Cloudbound','Bamboo Run','Deep Dive','Star Cabin','Desert Echo'];
let roms=native?[]:demo.map((title,i)=>({title,id:'demo'+i,system:systems[i%6],art:demoArt(i)}));
let apps=[],folders=[],items=[],folder=0,selected=0,battery=native?-1:86,docked=false,p=defaults(),ready=false;
let notice,focus=0,buttons=[],back,locked=false,paused=false,started=false,query='',pending=null,cardTimer;
let charging=false;
let pinned=[],dualAttached=false,profileSession=0;
const simulator=window.name==='cartigan-preview'&&window.parent!==window;
// During setup the route can lead into a launcher list, an editor or a keyboard.
let tourSession=false;
function swapScreens(){
  if(tv())return say('Screen swap is unavailable in TV layout. Switch to Handheld in Displays & controls.');
  p.swapped=!p.swapped;
  p.panel=true;
  const preserveEditor=!sheet.hidden&&(tourSession||ThorKeys.active);
  if(!preserveEditor)close();
  preferences();
  sheet.children[0]?.syncSetup?.();
  if(preserveEditor)return;
  say(p.swapped?'Folders above  ·  3D below':'3D above  ·  Folders below',dualAttached||simulator);
}
// Send only local appearance indices and built-in soundtrack metadata to the
// paired display. Never forward a friend card, nickname, URI or media file.
function loungePreview(){
  if(sheet.hidden||!paired()||docked||paused||insertion||opening)return null;
  const page=sheet.children[0];
  if(page?.classList?.contains?.('mr-room')||(page?.classList?.contains?.('ml')&&page.querySelector('.ml-deck'))){
    const track=Sound.nowPlaying(),index=Sound.tracks.indexOf(track)-1;
    if(index>=0)return {kind:'record',track,index,count:Sound.tracks.length-1,playing:!!(p.music&&p.musicVolume)};
  }
  if(page?.classList?.contains?.('player-sheet')&&['edit','home'].includes(page.dataset.page))
    return {kind:'passport',style:Social.style(p.avatar?.style),editing:page.dataset.page==='edit'};
  return null;
}
function heroData(){
  const g=group(),t=current(),examples=t?[t]:g.samples.slice(0,3);
  // Send only inserts visible in the selected style. Fallbacks carry two
  // letters and a hue, not the title list, source paths or link IDs.
  const limit=!home?1:p.folderArt==='Off'?0:p.folderArt==='Cover'?1:3;
  const media=home&&g.key==='media';
  const prints=home&&!media?examples.slice(0,limit).map(window.folderPrint):[];
  const artStrip=media?window.mediaInserts.slice(0,limit):examples.slice(0,limit).map(x=>x.art||'');
  return {saver:!!idleClock?.active,saverStill:stillClock(),watchClock:p.saverMinutes>0,opening,guideStep:tourSession&&!sheet.hidden?Number(sheet.children[0]?.dataset?.step)||0:0,index:home?folder:selected,total:home?groups.length:items.length,
    hubKey:home?g.key:"",companion:loungePreview(),swapped:panelOnTop||p.swapped,id:t?.id||g.samples[0]?.id||'',insertion,
    photoURL:native&&p.wallStamp?'https://appassets.androidplatform.net/cover/wallpaper?v='+encodeURIComponent(p.wallStamp):photo,
    glance:paired() ? searchGlance()||Widgets.glance(p,{groups,home,folder,selected,items,t}) : '',
    clean:p.cleanHome,shapes:p.homeShapes,battery,charging,widgets:p.widgets,folder:home,
    title:t?.title||g.label,
    system:g.key==='media'?'Gallery · Music · Video':t?.system||g.count+(g.count===1?' title':' titles'),
    folderCount:home&&g.key!=='media'?g.count:null,
    folderCaption:p.folderCaption,homeCounts:p.homeCounts,
    art:artStrip[0]||'',arts:artStrip,prints,color:window.folderTint(g.color,folder),
    shell:p.shell,theme:p.theme,wallpaper:p.wallpaper,dim:p.dim,
    scenery:liveScenery(),wallCompat:p.wallCompat,
    wallPace:p.wallPace,upperIcons:p.upperIcons,lowerIcons:p.lowerIcons,
    spin:allowModelMotion()&&!paused,transition:p.transition,launchMotion:canAnimateLaunch(),labels:p.labels,
    accent:document.documentElement.style.getPropertyValue('--accent').trim(),
    ...(!sheet.hidden&&!insertion&&!opening?sheet.children[0]?.pairedPreview:null)};
}
let opening=null,insertion='',seat=null,launchCount=0,handoff=null;
function restoreLaunch(origin){
  // A scan can reorder the list during a handoff. Recover by ID, never by tile number.
  if(origin&&origin.profile===p){
    home=origin.home;query=origin.query;rebuild(true,origin.key,origin.id);
  }else if(!paused)draw();
}
function recoverLaunch(message){
  const origin=handoff?.origin;
  handoff=null;
  insertion='';
  locked=false;
  restoreLaunch(origin);
  if(!paused){Sound.play('error');say(message);}
}
const paired=()=>!!(p.panel&&!tv()&&(dualAttached||simulator));
const screenRole=()=>paired()?(p.swapped?'upper':'lower'):'single';
function updateScreen(){
  const root=document.documentElement;
  if(root.dataset.screen!==screenRole()){
    root.dataset.screen=screenRole();
    applyScene();
  }
  if(opening)Motion.position?.(screenRole());
}
// Wallpaper and cartridge preferences share power and accessibility limits,
// but each remains usable when the other is switched off.
function allowModelMotion(){
  return p.motion&&!p.eco&&!virtualRenderer&&!display19Read().still;
}
function liveScenery(animated=p.animated){
  return !!animated&&!p.eco&&!virtualRenderer&&!display19Read().still;
}
function sceneryStatus(){
  if(!p.animated)return 'Off';
  if(p.eco)return 'Power saver';
  if(virtualRenderer)return 'Virtual display';
  if(display19Read().still)return 'Reduce motion';
  if(matchMedia('(prefers-reduced-motion:reduce)').matches)return 'System motion off';
  return Themes.playback();
}
function wallpaperPlayback(row){
  const tune=(key,label)=>[label,i=>choose(label,sceneryChoices[key],key,()=>wallpaperPlayback(i)),p[key]];
  const current=sceneryStatus();
  const set=(animated,compat)=>{
    p.animated=animated;
    p.wallCompat=compat;
    preferences();
    appearance(12);
  };
  const reason=current==='Power saver'?'Turn off Power saver in Quick to resume movement.':
    current==='Reduce motion'?'Reduce motion is on for this display.':
    current==='System motion off'?'Android is requesting reduced motion.':
    'If the icons stay still, try Compatibility. This leaves your folders and text in place.';
  menu('Wallpaper playback',[
    ['Automatic',()=>set(true,false),p.animated&&!p.wallCompat?'Selected':''],
    ['Compatibility',()=>set(true,true),p.animated&&p.wallCompat?'Selected':''],
    ['Still',()=>set(false,false),!p.animated?'Selected':''],
    tune('wallPace','Scenery speed'),
    tune('upperIcons','Upper icons'),
    tune('lowerIcons','Lower icons')
  ],()=>appearance(12),row??(!p.animated?2:p.wallCompat?1:0),current+'  ·  '+reason+
    (p.homeShapes==='Off'?' Floating shapes are off in Home style.':' Upper also applies to TV and single screens.'));
}
function applyScene(){
  const url=native&&p.wallStamp?'https://appassets.androidplatform.net/cover/wallpaper?v='+encodeURIComponent(p.wallStamp):photo;
  Themes.apply(p.theme,p.accent,waitingForInput?'Plain':p.wallpaper,liveScenery(),url,p.dim,p.wallCompat,p);
}
let moving=null,groups=[],home=true,photo='',returnKey='all';
const positions=new Map();
const group=()=>groups[folder],current=()=>home?null:items[selected];
const tv=()=>p.display==='tv'||(p.display==='auto'&&docked);
const view=()=>home?'folders':group()?.view||'grid';
const wrap=(n,len)=>len?(n%len+len)%len:0;
function say(msg,announceOnly=false){
  toast.classList.toggle("announce-only",announceOnly===true);
  clearTimeout(notice);toast.textContent=msg;toast.hidden=false;
  notice=setTimeout(()=>toast.hidden=true,3400);
}
function send(command,data={},origin=null){
  if(!native&&command==='share'){
    if(navigator.clipboard)navigator.clipboard.writeText(data.value).then(()=>say('Copied player code'),()=>say('Select the code to copy it'));
    else say('Select the code to copy it');
    return;
  }
  if(native&&(command==='launch'||command==='launchPeanut')){
    if(handoff||paused)return;
    const token='launch-'+Date.now()+'-'+(++launchCount);
    handoff={id:data.id,token,origin};
    locked=true;
    try{native.send(command,JSON.stringify({...data,token}),profileSession);}
    catch(e){recoverLaunch('Could not contact Android. Try again.');}
    return;
  }
  if(native)native.send(command,JSON.stringify(data),profileSession);
  else if(command==='roms'||command==='scan'){
    Preview.pick(list=>{
      if(!list.length)return say('No supported games found. Try a platform subfolder.');
      roms=list;query='';home=true;folder=0;groups=[];close();rebuild(true);say('Found '+roms.length+' titles');
    },say);
  }
  else say('Available in the Android build');
}
function save(){
  if(!ready)return;
  if(native)send('save',p);
  else {
    const banner=document.getElementById('save-alert');
    try{const raw=JSON.stringify(p);localStorage.setItem('thorbit-r3',raw);if(banner)banner.hidden=true;
      if(typeof document.baseURI==='string'&&document.baseURI.startsWith('file:')){
        try{sessionStorage.setItem('cartigan-reload:'+document.baseURI,raw);}catch{}
      }
    }
    catch{if(banner)banner.hidden=false;}
  }
}
const activeFolder=()=>home?null:group()?.key;
let musicSource;
function updateMusic(full=false){
  if(!ready)return;
  if(!sheet.hidden&&sheet.children[0]?.classList?.contains?.('fmusic')&&!full)return;
  const classes=sheet.hidden?null:sheet.children[0]?.classList;
  const inPlayer=classes?.contains?.('mr-room')||classes?.contains?.('ml');
  const track=folderTrack(p,inPlayer?null:activeFolder());
  if(full||musicSource!==track){
    musicSource=track;
    Sound.configure(full?{...p,track,music:p.music&&!waitingForInput}:{track});
  }
}
function apply(){
  setInset(p.tvInset);
  const d=document.documentElement.dataset;
  d.clean=p.cleanHome?'yes':'no';d.hints=p.homeHints?'yes':'no';d.counts=p.homeCounts?'yes':'no';
  Ribbon.sync(p);
  d.folderFinish=p.folderFinish;
  d.folderArt=p.folderArt;
  d.folderNames=p.folderNames;
  d.heading=p.folderCaption==='Art only'?'art':p.folderCaption==='Name only'?'name':'count';
  d.shapes=['Off','Full'].includes(p.homeShapes)?p.homeShapes:'Soft';
  document.documentElement.dataset.screen=screenRole();applyScene();
  if(ready)syncPlaybackAndDevice();
}
function syncPlaybackAndDevice(){
  syncKeyboard();
  updateMusic(true);
  if(native)syncLights();
  if(native)send('mode',{spotlight:!p.companionGallery&&p.companionFace==='Spotlight',
    nativeMotion:liveScenery(),wallPace:p.wallPace,upperIcons:p.upperIcons,
    companionMotion:p.companionSpin&&canAnimateLaunch(),
    companionGallery:p.companionGallery||p.companionFace==='Gallery',themedVolume:p.themedVolume,
    volumeMotion:canAnimateLaunch()&&transitionMode()!=='Off',volumeHaptic:p.haptics&&p.vibration>0,
    dark:document.documentElement.dataset.tone==='dark',idleDim:p.idleDim,idleLevel:p.idleLevel,idleDelay:p.idleDelay,blackAfter:p.blackAfter,gameTools:p.gameTools,value:p.display,swapped:p.swapped,panel:p.panel,labels:p.labels,accent:document.documentElement.style.getPropertyValue('--accent')});
}
function load(raw){
  leaveDock();
  Sound.sleep(0);
  p=defaults();priorScene=null;moving=null;home=true;query='';groups=[];folder=0;positions.clear();
  for(const key of Object.keys(p)){
    const value=raw?.[key];
    if(Array.isArray(p[key])){
      if(Array.isArray(value))p[key]=[...new Set(value.filter(x=>typeof x==='string'))];
    }else if(value!==null && typeof value===typeof p[key] && !Array.isArray(value))p[key]=value;
  }
  p.scrapeSources=cleanSources(p.scrapeSources);
  scrapeRun=scrapeTarget=null;
  scrapeBadge();
  // Imported profiles may carry values outside the menu's 0–100% range.
  for(const key of ['dim','musicVolume','sfxVolume','vibration']){
    p[key]=Math.min(100,Math.max(0,p[key]));
  }
  p.lightLevel=Math.max(5,Math.min(100,Math.round(p.lightLevel)));
  p.tvInset=Math.min(6,Math.max(0,Math.round(p.tvInset)));
  // Old profiles saved the previous 45 s factory value even when untouched.
  // Use the new default once. Keep explicit non-default delays and opt-outs.
  if(raw?.companionSpin===undefined&&p.idleDelay===45)p.idleDelay=5;
  const profiles=Object.create(null);
  for(const [key,style] of Object.entries(p.companionTitles)){
    const clean=titleStyle(style);
    if(key && clean)profiles[key]=clean;
  }
  p.companionTitles=profiles;
  const styles=Object.create(null);
  for(const [key,style] of Object.entries(p.companionSystems)){
    if(!validArtSystem(key))continue;
    const clean=titleStyle(style);
    if(clean)styles[key]=clean;
  }
  p.companionSystems=styles;
  if(!fadeMinutes.includes(p.blackAfter))p.blackAfter=0;
  if(!dimSeconds.includes(p.idleDelay))p.idleDelay=5;
  if(!dimLevels.includes(p.idleLevel))p.idleLevel=15;
  const pairs=Object.create(null);
  for(const [game,key] of Object.entries(p.switchPairs)){
    const id=peanutId(key);
    if(game&&/^01[A-F0-9]{11}000$/.test(id))pairs[game]=id;
  }
  p.switchPairs=pairs;
  const savedLinks=p.peanutLinks;
  p.peanutLinks={};
  for(const [key,item] of Object.entries(savedLinks)){
    const id=peanutId(key),link=peanutLink(item?.name,item?.pkg);
    if(id&&link)p.peanutLinks[id]=link;
  }
  p.pins=p.pins.slice(0,3);
  p.rules=p.rules.filter(v=>v.trim()&&v.length<=60);
  p.widgets=p.widgets.filter(x=>Widgets.names.includes(x));
  if(!Widgets.glances.includes(p.glance))p.glance='Off';
  if(!Widgets.glances.includes(p.gameGlance))p.gameGlance='Same as Home';
  if(['Play time','Launch count'].includes(p.glance)){
    if(p.gameGlance==='Same as Home')p.gameGlance=p.glance;
    p.glance='Off';
  }
  if(p.wallpaper==='Skygarden')p.wallpaper='Pearl Plaza';
  for(const [k,choices] of Object.entries({theme:Themes.names,keycapTheme:keycapThemes,wallpaper:Themes.wallpapers,track:Sound.tracks,
      ...sceneryChoices,lightRegion:lightRegions,
      companionFace:companionFaces,
      ...FolderDisplay.values,
      boot:Motion.boots,transition:Motion.transitions,style:Motion.launches,display:['auto','tv','handheld'],shell:['Pearl','Graphite','Candy','Glass']})){
    if(!choices.includes(p[k]))p[k]=defaults()[k];
  }
  if(p.wallpaper==='Custom'&&!(native?p.wallStamp:photo))p.wallpaper='Auto';
  if(!saverTimes.includes(p.saverMinutes))p.saverMinutes=0;
  apply();
  rebuild();
  // A fresh {} is a real profile. A rejected or unrenderable profile must
  // leave the previously selected keyboard, rocker and LED choices alone.
  ready=true;
  armClock();
  syncPlaybackAndDevice();
  if(!started){
    started=true;
    boot().then(()=>{// The paired browser demo opens on the playable grid. The device keeps first-run setup.
      const startTour = !simulator || window.parent.location.hash === '#setup';
      if(startTour&&!p.tourDone&&sheet.hidden)tour();});
  }
}
function tour(){
  tourSession=true;
  Tour.start({menu,paired,tv,swapScreens,homeActive:()=>homeState==='held',watchHome:fn=>{homeStatus=fn;},highlight,move:()=>Sound.play("move"),close,sheet,p,native,send,roms:()=>roms,
    fill:games=>{
      if(!ready||paused||locked||!games.length)return;
      scrapeBatch(games,true);
    },routes,preferences,
    finish:()=>{clearTimeout(notice);toast.hidden=true;p.tourDone=true;save();close();draw();}});
}
function fillLocal(){
  if(!native)return say('On Android, select images named after your games');
  if(!roms.length)return say('Choose a game folder first');
  // A late duplicate can invalidate an earlier match. Send every original
  // filename title, never a custom display title, ROM location or metadata.
  send('fillLocal',{games:roms.map(({id,fileTitle,title})=>({id,title:fileTitle||title}))});
}
// One fixed window per burst. A continuous import still makes visible
// progress. Avoid scanning the entire ROM list for each native event.
let romIndex=new Map(), coverEpoch=0, importBatch=null;
// Observe only normal, same-origin Home image requests. An unreadable file
// is still indexed. Keep manual covers protected and never re-scrape on error.
const failedCovers=new Set();
let coverNotice=0;
window.coverResult=(url,ok)=>{
  if(!native||!url||!url.startsWith(location.origin+'/cover/'))return;
  const match=/\/cover\/([^?]+)\?/.exec(url);
  if(!match)return;
  let id;
  try{id=decodeURIComponent(match[1]);}catch{return;}
  const game=romIndex.get(id);
  if(!game||game.art!==url)return;
  if(ok){
    if(!failedCovers.delete(game))return;
  }else{
    if(failedCovers.has(game))return;
    failedCovers.add(game);
  }
  // Coalesce a page of errors. Never rescan the catalog behind a closed menu.
  if(!coverNotice&&sheet.children[0]?.coverStatus)coverNotice=setTimeout(()=>{
    coverNotice=0;
    sheet.children[0]?.coverStatus?.();
  },80);
};
function scheduleImport(batch){
  if(batch.timer==null)batch.timer=setTimeout(()=>flushImport(batch),350);
}
function queueImport(cover){
  if(!importBatch)importBatch={covers:new Set()};
  if(cover)importBatch.covers.add(cover);
  else importBatch.metadata=true;
  importBatch.dirty=true;
  scheduleImport(importBatch);
}
function flushImport(batch,reason){
  if(!batch||batch!==importBatch)return;
  clearTimeout(batch.timer);
  batch.timer=null;
  if(batch.dirty){save();batch.dirty=false;}
  // A fresh list already triggers a full refresh. During backgrounding,
  // persist immediately but leave the visual work for the next visible frame.
  if(reason==='rescan'){importBatch=null;return;}
  if(reason==='hide'||paused||document.hidden)return;
  if(locked||handoff||opening||document.querySelector('#home :active,#home .folder-flight')){
    scheduleImport(batch);
    return;
  }
  importBatch=null;
  // The grid, folder samples and pins reference the same game objects.
  // Only a title change or artwork-dependent shelf can change membership
  // or ordering. Keep the full rebuild for both and on a replacement scan.
  if(native&&!batch.metadata&&!Catalog.shelfRules(p).some(([,rule])=>rule.art!=='any')){
    for(const game of batch.covers)refreshCoverURL(game);
    sheet.children[0]?.reindex?.();
    draw();
  }else rebuild();
  Tour.refresh();
  sheet.children[0]?.importsChanged?.(batch);
  const count=batch.covers.size;
  if(count)say(count===1?'Cover saved':count+' covers saved');
}
document.addEventListener('visibilitychange',()=>flushImport(importBatch));
window.addEventListener?.('pagehide',()=>flushImport(importBatch,'hide'));
window.addEventListener?.('pageshow',()=>flushImport(importBatch));
// The profile contains a three-letter order, never service credentials.
const sourceNames={g:'SteamGridDB',r:'RetroAchievements',s:'Steam'};
function cleanSources(order){
  return typeof order==='string'&&/^[grs]{3}$/.test(order)&&new Set(order).size===3?order:'grs';
}
function scrapeSources(parent,index=0){
  const owner=p,order=cleanSources(p.scrapeSources).split('');
  function move(from,to){
    if(owner!==p||from===to||to<0||to>=order.length)return;
    order.splice(to,0,order.splice(from,1)[0]);
    p.scrapeSources=order.join('');save();scrapeSources(parent,to);
  }
  const rows=order.map((key,i)=>[sourceNames[key],()=>move(i,0),i?'#'+(i+1):'First']);
  if(native)rows.push(['Service keys',()=>service('keys'),'Session']);
  rows.push(['Reset order',()=>{p.scrapeSources='grs';save();scrapeSources(parent);},'Default']);
  const page=menu('Source order',rows,parent,index,
    'A or tap to rank first. L/R to move. Title searches skip sources missing a key.');
  page.pad=(key,i)=>{
    if(i>=order.length||!['l','r'].includes(key))return false;
    move(i,i+(key==='l'?-1:1));return true;
  };
}

// Coalesced native progress is display-only. Never rebuild a different menu
// or move focus away from a draft when a job updates or finishes.
let scrapeRun=null,scrapeTarget=null;
function scrapeBadge(){
  const badge=document.getElementById('scrape-badge');
  if(!badge)return;
  const run=scrapeRun;
  badge.hidden=!run||!home||pinned.length>0||moving||tv();
  if(badge.hidden)return;
  badge.textContent=run.state==='done'?'Scrape report':
    (run.state==='running'?'Scrape ':'Paused ')+run.count+' / '+run.total;
  badge.onclick=()=>{
    if(sheet.hidden&&scrapeRun&&!locked&&!paused&&!handoff)showScrapeRun();
  };
}
function scrapeUpdate(raw){
  const [id,state,count,total,hits,method,report]=raw.split('\t');
  if(raw&&(!/^\d+$/.test(id)||!['running','paused','away','done'].includes(state)||
      ![count,total,hits].every(x=>/^\d+$/.test(x))||+hits>+count||+count>+total||!+total))return;
  const prior=scrapeRun,page=sheet.children[0];
  const requested=scrapeTarget&&page===scrapeTarget&&!ThorKeys.active&&!paused&&!sheet.hidden;
  scrapeTarget=null;
  scrapeRun=raw?{ticket:+id,state,count:+count,total:+total,hits:+hits,method,report}:null;
  scrapeBadge();
  if(page?.updateScrape){
    if(!scrapeRun)scrapeMenu();
    else if(prior?.state!==state)showScrapeRun(focus);
    else page.updateScrape();
  }else if(requested&&scrapeRun)showScrapeRun();
}
function showScrapeRun(index=0){
  const {ticket,state,method,report}=scrapeRun;
  if(state==='done'){
    const dismiss=()=>{scrapeRun=null;scrapeBadge();scrapeMenu();};
    const result=menu('Scrape report',[['Done',dismiss]],dismiss,0,
      method+'\n'+report+'\nQueued covers appear as they finish saving.');
    result.dataset.scrape='report';
    result.updateScrape=()=>{};
    return;
  }
  const control=value=>{
    if(ticket===scrapeRun?.ticket)send('scrapeControl',{value,ticket});
  };
  const pause=state==='paused';
  const page=menu('Scraping',[
    ['Browse library',close,'Continue'],
    [pause?'Resume':'Pause',()=>control(pause?'resume':'pause'),pause?'Continue':'Hold'],
    ['Stop search',()=>control('stop'),'Keep results']
  ],close,index,method+' · '+(pause?'Paused':state==='away'?'Waiting for Home':'Pauses during play'));
  const meter=document.createElement('div');
  meter.className='scrape-meter';
  const line=document.createElement('strong'),bar=document.createElement('i');
  meter.append(line,bar);
  page.querySelector('h2').after(meter);
  page.updateScrape=()=>{
    const run=scrapeRun;
    line.textContent=run.count+' / '+run.total+' · '+run.hits+' matched';
    bar.style.setProperty('--filled',run.count*100/run.total+'%');
  };
  page.updateScrape();
  highlight(index);
}
function fill(){scrapeBatch(roms);}
function scrapeBatch(selection,coversOnly=false){
  if(!native)return say('Online covers are available in the Android build');
  if(!selection.length)return say('Choose a game folder first');
  const games=selection.map(({id,title,fileTitle,system})=>({
    id,system,title:fileTitle||title,hasMetadata:!!p.metadata[id],locked:!!p.metadata[id]?.manual
  }));
  const request=coversOnly?{games,coversOnly:true}:{games};
  if(p.scrapeSources!=='grs')request.sources=p.scrapeSources;
  scrapeTarget=sheet.children[0];
  send('fill',request);
}

// Only the selected scope crosses the bridge. File addresses and search
// terms from the picker stay in the on-device library.
function scrapeMenu(index=0){
  if(scrapeRun)return showScrapeRun();
  const owner=p,source=roms;
  const exit=()=>settings('Scrape');
  const valid=()=>owner===p&&source===roms;
  // On resume Android refreshes the app list. A ROM picker is independent
  // of that list, so keep its page, focus and filter until a real rescan.
  const again=()=>{if(!valid())scrapeMenu(0);};
  const uncovered=game=>!(game.hasArt||p.covers[game.id]||game.art);
  const submit=(games,coversOnly=false)=>{
    if(!valid()||paused||locked||!ready)return;
    if(coversOnly&&!games.length)return say('No missing covers in this selection');
    scrapeBatch(games,coversOnly);
  };
  const total=source.length;
  const count=n=>n.toLocaleString()+(n===1?' game':' games');
  const systems=new Map();
  for(const game of source)systems.set(game.system,(systems.get(game.system)||0)+1);
  const gapsRow=['Missing covers',()=>submit(source.filter(uncovered),true),'…'];
  const systemRow=['By system',i=>systemsMenu(i),systems.size===1?'1 system':systems.size+' systems'];
  const gameRow=['One game',i=>pick('',i),'Search'];
  const reviewRow=['Library check',i=>checkLibrary(()=>scrapeMenu(i)),'Review'];
  const rows=total?[
    gapsRow,['Entire library',()=>submit(source),count(total)],
    systemRow,gameRow,
    ['Import local covers',fillLocal,'On device'],
    reviewRow
  ]:[
    ['Choose ROM folder',()=>send('roms'),'Connect'],
    ['Rescan library',()=>send('scan')]
  ];
  const sourceLabel=native?'Sources & keys':'Source order';
  rows.push([sourceLabel,i=>scrapeSources(()=>scrapeMenu(i)),'Priority']);
  const description=native?
    total?'Your ROMs and file paths stay on this device.':
      'Connect a ROM folder to find artwork and game details.':
    'Preview only. Online lookups and folder imports run on Android.';
  const page=menu('Scrape',rows,exit,index,description);
  page.libraryChanged=again;
  if(total){
    const meter=document.createElement('div');
    meter.className='scrape-meter';
    const line=document.createElement('strong'),bar=document.createElement('i');
    meter.append(line,bar);
    const gaps=buttons[rows.indexOf(gapsRow)].querySelector('small');
    const check=buttons[rows.indexOf(reviewRow)].querySelector('small');
    page.dataset.scrape='home';
    const icons={
      'Missing covers':'M14 4H5Q3 4 3 6V18Q3 20 5 20H19Q21 20 21 18V12 M3 16L9 10L14 15L17 12L21 16 M19 2V9M15.5 5.5H22.5',
      'Entire library':'M3 4H8V20H3Z M8 4H13V20H8Z M14 5L18 4L22 19L18 20Z M3 15H13',
      'By system':'M4 6Q5 4 8 5H16Q19 4 20 6L22 17Q22 21 19 19L15 15H9L5 19Q2 21 2 17Z M6 10H10M8 8V12 M15 11h.3 M18 9h.3',
      'One game':'M16 16L21 21M18 10.5A7.5 7.5 0 1 1 3 10.5A7.5 7.5 0 1 1 18 10.5Z',
      'Import local covers':'M3 18V6Q3 4 5 4H10L13 7H19Q21 7 21 9V18Q21 20 19 20H5Q3 20 3 18Z M12 10V17 M9 14L12 17L15 14',
      'Library check':'M20 10V18Q20 21 17 21H6Q3 21 3 18V6Q3 3 6 3H15 M8 11L12 15L21 4',
      [sourceLabel]:'M10 14A6 6 0 1 1 14 18L11 21H4V17Z M16 8h.2',
      'Back':'M9 5L3 11L9 17 M3 11H15Q21 11 21 17V19'
    };
    for(const button of buttons){
      const path=icons[button.querySelector('span').textContent];
      if(!path)continue;
      const ns='http://www.w3.org/2000/svg';
      const mark=document.createElementNS(ns,'svg'),stroke=document.createElementNS(ns,'path');
      mark.setAttribute('class','scrape-icon');
      mark.setAttribute('viewBox','0 0 24 24');
      mark.setAttribute('aria-hidden','true');
      stroke.setAttribute('d',path);
      mark.append(stroke);button.append(mark);
    }
    page.querySelector('h2').after(meter);
    // Use the same two-column grid for touch and the controller.
    page.pad=(key,i)=>{
      if(!['left','right','up','down'].includes(key))return false;
      const last=buttons.length-1;
      const row=Math.floor(i/2),col=i%2;
      const next=key==='left'||key==='right'?i^1:
        2*wrap(row+(key==='up'?-1:1),Math.floor(last/2)+1)+col;
      const to=Math.min(next,last);
      if(i!==to){Sound.play('move');highlight(to);}
      return true;
    };
    page.reindex=()=>{
      if(!valid())return;
      let found=0;
      for(const t of source)if(!uncovered(t))found++;
      const failed=failedCovers.size;
      gaps.textContent=found===total&&!failed?'Complete':count(total-found);
      check.textContent=failed?failed.toLocaleString()+' failed to load':'Review';
      line.textContent=found.toLocaleString()+' / '+total.toLocaleString()+
        (failed?' indexed':total===1?' cover':' covers');
      bar.style.setProperty('--filled',(found/total*100)+'%');
    };
    page.coverStatus=page.reindex;
    page.reindex();
    highlight(index);
  }

  function systemsMenu(returnIndex){
    const names=[...systems.keys()].sort((a,b)=>a.localeCompare(b,undefined,{numeric:true}));
    let coversOnly=false;
    const options=names.map(system=>[
      system,()=>submit(source.filter(t=>t.system===system&&(!coversOnly||uncovered(t))),coversOnly),
      count(systems.get(system))
    ]);
    function toggle(){
      coversOnly=!coversOnly;
      paint();
    }
    options.push(['Missing covers only',toggle,'Off']);
    const page=menu('Scrape by system',options,()=>scrapeMenu(returnIndex),0,
      'Press X to switch between all games and missing covers.');
    const summary=page.querySelector('p');
    const hints=Array.from(page.querySelectorAll('button small'));
    const switchRow=buttons[names.length];
    function paint(){
      if(!valid()||!page.isConnected)return;
      // Count all systems in one pass. Never trust old counts for a submission.
      const gaps=new Map(),failed=new Set();
      if(coversOnly)for(const t of source){
        if(uncovered(t))gaps.set(t.system,(gaps.get(t.system)||0)+1);
        if(failedCovers.has(t))failed.add(t.system);
      }
      names.forEach((system,i)=>{
        const missing=gaps.get(system)||0;
        hints[i].textContent=coversOnly?
          (missing||failed.has(system)?count(missing):'Complete'):count(systems.get(system));
      });
      summary.textContent=coversOnly?'Missing covers only. Press X for all games.':
        'All games. Press X to find missing covers only.';
      hints[names.length].textContent=coversOnly?'On':'Off';
      switchRow.setAttribute('aria-pressed',String(coversOnly));
    }
    page.pad=key=>{
      if(key!=='x')return false;
      Sound.play('move');toggle();return true;
    };
    page.coverStatus=page.reindex=()=>{if(coversOnly)paint();};
    page.libraryChanged=again;
    paint();
  }

  function pick(text,returnIndex){
    if(!valid())return again();
    const fold=value=>value.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase();
    const terms=fold(text).split(/\s+/).filter(Boolean);
    const hits=!terms.length?source:source.filter(t=>{
      const name=fold(t.title+' '+t.fileTitle+' '+t.system+' '+(t.path||''));
      return terms.every(term=>name.includes(term));
    });
    // A result belongs to this filter and library. Paging never repeats the
    // full normalization pass. Distinguish same-title copies on one system
    // locally before submitting the exact selected ID for automatic lookup.
    const copies=new Map();
    function identity(game){return game.system+'\0'+game.title.toLowerCase();}
    for(const game of hits){
      const key=identity(game);
      copies.set(key,(copies.get(key)||0)+1);
    }
    function review(game,back){
      if(!valid())return again();
      const file=typeof game.path==='string'&&!/^(?:\w+:|[\\/])|[\x00-\x1f\u202a-\u202e\u2066-\u2069]/.test(game.path)
        ?game.path:'';
      const desc=file||'File name unavailable. Rescan to check this copy.';
      const page=menu('Check game file',[
        ['Use this copy',()=>submit([game]),game.system]
      ],back,0,game.title+'\n'+desc);
      const summary=page.querySelector('p');
      Object.assign(summary.style,{whiteSpace:'pre-line',overflowWrap:'anywhere'});
      page.libraryChanged=again;
      // A narrow display may fit only part of the title and path. Read it
      // from the start and allow the D-pad to reach the rest before submitting.
      const confirm=page.querySelector('button');
      page.scrollTop=0;
      page.pad=(key,i)=>{
        if(i!==0)return false;
        const step=Math.max(32,Math.floor(page.clientHeight*.62));
        if(key==='up'&&page.scrollTop>0)page.scrollTop=Math.max(0,page.scrollTop-step);
        else if((key==='down'||key==='a')&&
                confirm.getBoundingClientRect().bottom>page.getBoundingClientRect().bottom+1)
          page.scrollTop+=step;
        else return false;
        return true;
      };
    }
    function show(first=0,index=0){
      if(!valid())return again();
      const span=10;
      const edit=()=>field('Find one game',text,query=>pick(query.trim(),returnIndex),()=>show(first),
        'Search by game, system or file. This search stays on your device.');
      const options=[['Find one game',edit,text||'X']];
      if(text)options.push(['Clear search',()=>pick('',returnIndex)]);
      for(const game of hits.slice(first,first+span)){
        const multiple=copies.get(identity(game))>1;
        const choose=i=>{
          // Measure at activation, after fonts or a display swap may have
          // changed the two-line limit. No per-row measurements while paging.
          const label=buttons[i]?.querySelector('span');
          const clipped=label&&label.scrollHeight>label.clientHeight+.3*parseFloat(getComputedStyle(label).lineHeight);
          if(multiple||clipped)return review(game,()=>show(first,i));
          submit([game]);
        };
        options.push([game.title,choose,game.system+(multiple?' · File':'')]);
      }
      if(first)options.push(['Previous games',()=>show(first-span),'L']);
      if(first+span<hits.length)options.push(['More games',()=>show(first+span),'R']);
      const range=hits.length?(first+1)+'–'+Math.min(first+span,hits.length)+' of '+hits.length:
        'No matches. Try another name or system.';
      const page=menu('Scrape one game',options,()=>scrapeMenu(returnIndex),index,range);
      page.classList.add('scrape-games');
      page.libraryChanged=again;
      page.pad=key=>{
        if(key==='x')edit();
        else if(key==='l'&&first)show(first-span);
        else if(key==='r'&&first+span<hits.length)show(first+span);
        else return false;
        return true;
      };
    }
    show();
  }
}
function lounge(parent=close){Social.open({p,menu,field,save,close:typeof parent==='function'?parent:close,say,roms,apps,send,native,play:t=>{close();launch(t);}});}
let displayRevision=0,refreshDisplay=null;
const layoutHint=()=>p.display==='auto'?'Auto · '+(tv()?'TV':'Handheld'):tv()?'TV':'Handheld';
function displayChanged(kind,connected){
  wakeClock();
  const wasTV=tv();
  if((kind==='dock'?docked:dualAttached)===connected)return;
  if(kind==='dock')docked=connected;
  else dualAttached=connected;
  displayRevision++;
  leaveDock();
  if(locked&&!opening){
    seat?.(false);
    insertion='';
    Motion.skip();
  }
  draw();
  if(calibration)back();
  else if(sheet.querySelector?.('section.cq')?.classList?.contains?.('cq'))hub.quick(focus);
  else if(wasTV!==tv()||(kind==='dock'&&sheet.children[0]?.classList?.contains?.('pj18')))refreshDisplay?.();
  sheet.children[0]?.syncSetup?.();
}
for(const width of [416,560]){
  matchMedia('(min-width:'+width+'px)').addEventListener?.('change',()=>{
    if(ready&&!paused&&!locked&&!tv())draw();
  });
}
function carousel(){return home&&!!p.layout[tv()?'tvCarousel':'handCarousel'];}
function refreshCoverURL(t){
  t.art=t.hasArt||p.covers[t.id]?'https://appassets.androidplatform.net/cover/'+encodeURIComponent(t.id)+'?v='+(Number(p.covers[t.id])||0)+'&scan='+coverEpoch:'';
}
function rebuild(reset=false,key=group()?.key,old=reset?null:current()?.id){
  if(native)for(const t of roms.concat(apps))refreshCoverURL(t);
  for(const t of roms){
    if(typeof t.fileTitle!=='string'||!t.fileTitle.trim())t.fileTitle=t.title;
    const title=p.metadata[t.id]?.title;
    t.title=typeof title==='string'&&title.trim()?title:t.fileTitle;
  }
  ({groups,pinned}=Catalog.build(p,roms,apps,query));
  sheet.children[0]?.reindex?.();
  folders=groups.map(g=>g.label);
  folder=Math.max(0,groups.findIndex(g=>g.key===key));
  selectTitle(old);
  draw();
}
// Selecting an existing folder must not rescan, refilter or sort the library.
function selectTitle(old){
  items=group().titles;
  const found=old?items.findIndex(t=>t.id===old):-1;
  selected=found>=0?found:Math.min(positions.get(group().key)||0,Math.max(0,items.length-1));
}
function draw(direction, focusOnly=false){
  PocketPull.stop();
  FolderFlight.cancel();
  display19Sync();
  document.documentElement.classList.toggle("tv-active",tv());
  if(!groups.length)return;
  if(!paused)updateMusic();
  const {cols,rows}=Catalog.layout(p,tv(),home);
  if(moving&&!groups.some(g=>g.key===moving.key))moving=null;
  updateScreen();const dual=paired();
  if(simulator&&window.parent?.showPanel)window.parent.showPanel(heroData(),dual,p.swapped,tv(),p.display);
  renderHome({
    dual,focusOnly,carousel:carousel(),spin:allowModelMotion(),
    ribbon:dual&&home&&!moving?()=>Ribbon.render(p):'',
    pinned,moving,extras:Widgets.values(p,{groups,folder,items}),items,selected,
    folders,folder,battery,charging,widgets:p.widgets,tv:tv(),tvGuide:p.tvGuide,groups,cols,rows,view:view(),shell:p.shell
  });
  restoreDock();
  if(scrapeRun)scrapeBadge();
  if(direction)Motion.transition(transitionMode(),direction);
  clearTimeout(cardTimer);
  if(native&&dual&&!paused&&!insertion)send('scene',heroData());
  if(native&&!paused&&!insertion)cardTimer=setTimeout(()=>{
    send('card',heroData());
  },110);
}
function transitionMode(){
  return virtualRenderer||p.eco||!p.motion?'Off':p.transition;
}
// Capture only visible cards. Library state changes immediately, including on Back.
function unfolds(){
  return transitionMode()==='Glide'&&canAnimateLaunch();
}
function folderMotion(index,closing=false){
  const glide=unfolds();
  const pose=glide&&FolderFlight.pose(index,closing);
  Motion.clear();
  return glide?FolderFlight.capture(index,closing,pose):null;
}
function revealFolder(snapshot,direction){
  if(!FolderFlight.play(snapshot))Motion.transition(transitionMode(),direction);
}
function isGridFolder(group){
  return !!group&&!['media','peanut-links'].includes(group.key);
}
function go(i,targetId){
  if(!groups.length)return;
  if(!home)positions.set(group().key,selected);
  const g=groups[wrap(i,groups.length)];
  if(g.key==='media')return hub.media();
  if(g.key==='peanut-links'){
    if(home){
      folder=groups.indexOf(g);
      selectTitle(null);
      draw();
    }
    return peanutShelf(null,false,true);
  }
  const flight=home?folderMotion(groups.indexOf(g)):null;
  home=false;
  if(query||targetId){
    if(g.key!=='search')query='';
    rebuild(true,g.key,targetId);
  }else{
    folder=groups.indexOf(g);
    selectTitle(null);
    draw();
  }
  revealFolder(flight,'open');
}
// Only a repeated Android HOME intent triggers this. Normal game returns
// resume the selected title without navigating or touching the Home role.
function homePressed(){
  if(topRequest&&!topRequest.attached)releaseTop();
  if(!ready||paused||locked||opening||insertion||Duo.active||!groups.length)return;
  if(tourSession&&!sheet.hidden)return;
  clearHold();
  leaveDock();
  clearTimeout(notice);toast.hidden=true;
  if(!sheet.hidden)close();
  if(moving)endMove(folder,false);
  if(!home||query)root();
}
function root(){
  if(!home)positions.set(group().key,selected);
  const k=group()?.key;
  const flight=!home&&!query?folderMotion(folder,true):null;
  home=true;
  if(query||k==='search'){
    query='';
    rebuild(true,k==='search'?returnKey:k);
  }else draw();
  revealFolder(flight,'back');
}
function navigate(key){
  const {cols,size}=Catalog.layout(p,tv(),home),shelf=view()==='shelf';
  const old=home?folder:selected,n=home?groups.length:items.length;
  const next=carousel()?wrap(old+({up:-1,down:1,left:-1,right:1,prev:-5,next:5}[key]),n):shelf&&!['prev','next'].includes(key)?wrap(old+({up:-5,down:5,left:-1,right:1,prev:-5,next:5}[key]),n):Catalog.step(old,n,key,cols,size);
  if(old===next)return;
  // Follow the input direction even across the last-to-first page boundary.
  const forward=['right','next','down'].includes(key);
  if(!moving&&display19Read().ends&&(
      display19Limit(key,old,n,shelf)||(forward?next<old:next>old)))return;
  // D-pad movement hands Enter back to the grid after a touch or Tab.
  const auxiliary=document.activeElement;
  if(auxiliary?.closest?.('#home .ld-tools,#home .folder-pages,#home .ld-pins,#home .drawer-rail,#home .page-strip'))auxiliary.blur();
  if(home){folder=next;items=group().titles;selected=0;}
  else selected=next;
  const changed=!shelf&&Math.floor(old/size)!==Math.floor(next/size);
  Sound.play(changed?'page':home?'browse':'move');draw(changed?(forward?'next':'prev'):null,!changed);
  if(!changed&&p.transition==='Glide'&&!moving&&canAnimateLaunch())Motion.focus();
}
let groupStarts=[],homeStatus=null;
let settingsParent=null,libraryParent=null;
function close(preserveTour=false){sheet.children[0]?.onExit?.();if(topRequest&&!topRequest.attached)releaseTop();if(preserveTour!==true){tourSession=false;settingsParent=null;libraryParent=null;}endCalibration();refreshDisplay=null;stopKeyTest();sheet.removeAttribute?.("aria-label");groupStarts=[];homeStatus=null;ThorKeys.reset();sheet.hidden=true;document.getElementById('home').inert=false;sheet.replaceChildren();buttons=[];pending=null;}
function highlight(i,reveal=true,scroll=true){
  const previous=buttons[focus];
  focus=wrap(i,buttons.length);
  const button=buttons[focus];
  if(previous&&previous!==button)previous.classList.toggle('current',false);
  button?.classList.toggle('current',true);
  // Native focus has already picked the row. Scrolling its heading here
  // can move the button away from a finger before the click is delivered.
  if(!button||!reveal)return;
  if(document.activeElement!==button)button.focus({preventScroll:true});
  if(!scroll)return;
  const heading=button.previousElementSibling;
  button.scrollIntoView({block:'nearest'});
  if(heading?.tagName==='H3'){
    if(!focus)sheet.children[0].scrollTop=0;
    else heading.scrollIntoView({block:'nearest'});
  }
}
function menu(title,rows,parent=close,index=0,description='',headings={},deferFocus=false){
  const updating=!sheet.hidden&&sheet.getAttribute?.('aria-label')===title;
  clearTimeout(notice);toast.hidden=true;
  leaveDock();close(true);back=parent;
  const section=document.createElement('section');
  if(updating)section.setAttribute('data-menu-update','');
  function el(tag,text,host=section){const n=document.createElement(tag);n.textContent=text;host.append(n);return n;}
  sheet.setAttribute?.("aria-label",title);
  el('h2',title);if(description)el('p',description);
  for(const [label,fn,hint] of rows.concat([['Back',parent,'B']])){
    if(Object.prototype.hasOwnProperty.call(headings,label)){
      groupStarts.push(buttons.length);
      el('h3',headings[label]);
    }
    const b=el('button','');el('span',label,b);Themes.decorate?.(b,label);if(hint)el('small',hint,b);
    const n=buttons.length;
    b.onclick=()=>{
      // Android may deliver a tap after a new panel has replaced this one.
      if(b.isConnected===false)return;
      if(topRequest&&!topRequest.attached){
        if(fn===parent)releaseTop();
        return;
      }
      Sound.unlock();
      Sound.play(fn===parent?'back':label==='Quick panel'?'quickOpen':'open');
      fn(n);
    };
    b.onfocus=()=>{if(focus!==n)highlight(n,false);};buttons.push(b);
  }
  sheet.append(section);
  document.getElementById('home').inert=true;
  sheet.hidden=false;
  if(!deferFocus)highlight(index);
  return section;
}
// Keep the draft when a thumb misses the keys on the lower screen.
sheet.onclick=e=>{if(e.target===sheet&&!ThorKeys.active)back();};
// Search uses exactly the same title and system text as the results folder.
// Keep queries, keystrokes and individual matches in this one transient editor.
function searchStatus(matches){
  return matches===0?'No matches':matches===1?'1 match':matches.toLocaleString()+' matches';
}
function shareSearchCount(){
  return paired()&&!p.swapped&&!p.journalPrivate&&!p.eco&&!docked&&!paused&&
    !opening&&!insertion&&!panelOnTop&&!document.hidden;
}
function searchGlance(){
  const n=sheet.children[0]?.searchMatches;
  return Number.isSafeInteger(n)&&shareSearchCount()?searchStatus(n):'';
}
function searchLibrary(parent=close){
  if(moving)return say('Finish arranging your folders first');
  field('Search titles and systems',query,v=>{
    if(native&&v.trim().toLowerCase()==='/keyboard')return keyboardOptions();
    close();
    if(!query){
      returnKey=group().key;
      if(!home)positions.set(returnKey,selected);
    }
    query=v;
    if(!v)return root();
    home=false;
    positions.delete('search');
    rebuild(true,'search');
    Motion.transition(transitionMode(),'open');
  },parent);
  const board=sheet.children[0],entry=board.querySelector('input'),meter=board.querySelector('output');
  meter.setAttribute('aria-live','polite');
  board.classList.add('tk-search');
  let pending,index;
  board.searchMatches=null;
  function publish(count){
    if(board.searchMatches===count)return;
    board.searchMatches=count;
    if(shareSearchCount())syncOpening();
  }
  function update(){
    if(board!==sheet.children[0])return;
    const needle=entry.value.trim().toLowerCase();
    let count=0;
    if(needle){
      if(!index)index=roms.concat(apps).map(Catalog.searchText);
      for(const title of index)if(title.includes(needle))count++;
    }else count=roms.length+apps.length;
    meter.textContent=entry.value.length>=entry.maxLength?entry.maxLength+' / '+entry.maxLength:
      needle?searchStatus(count):count.toLocaleString()+(count===1?' title':' titles');
    publish(needle?count:null);
  }
  board.onEdit=()=>{
    clearTimeout(pending);
    if(!entry.value.trim())update();
    else pending=setTimeout(update,90);
  };
  board.reindex=()=>{index=null;board.onEdit();};
  board.onExit=()=>{
    clearTimeout(pending);
    publish(null);
  };
  update();
}
function field(title,value,submit,parent=close,desc='',mode=''){
  clearTimeout(notice);toast.hidden=true;
  leaveDock();close(true);back=parent;
  document.getElementById('home').inert=true;
  sheet.setAttribute?.("aria-label",title);
  sheet.hidden=false;
  ThorKeys.open(sheet,title,value,submit,parent,desc,mode);
  return sheet.children[0];
}
const service=(value,t=current())=>send('service',{value,id:t?.id||'',title:t?.title||''});
let homeState='unknown';
function homeHint(){
  return !native?'Android only':homeState==='held'?'Cartigan active':homeState==='available'?'Set default':'Choose';
}
function homeChoice(){
  if(!native){say('Choose your Home app on Android');return;}
  menu('Android Home app',[
    ...(homeState==='held'?[]:[['Set Cartigan as default',()=>send('home')]]),
    ['Open Home settings',()=>send('homeSettings')]
  ],()=>settings('Android Home app'),0,homeState==='held'?'Cartigan is your default Home app.':'Choose Cartigan in Android to open it when you press Home.');
  homeStatus=homeChoice;
}
// Home styling is independent of the wallpaper and of the hardware mapping.
function homeStyle(parent=close,index=0){
  const change=(updates,row)=>{Object.assign(p,updates);preferences();homeStyle(parent,row);};
  const levels=['Soft','Full','Off'];
  const headings=FolderDisplay.values.folderCaption;
  menu('Home style',[
    ['Minimal',i=>change({cleanHome:true,homeHints:false,homeShapes:'Soft',homeCounts:true},i),p.cleanHome?'Selected':''],
    ['Classic',i=>change({cleanHome:false,homeHints:true,homeShapes:'Full',homeCounts:true},i),!p.cleanHome?'Selected':''],
    ['Button hints',i=>change({homeHints:!p.homeHints},i),p.homeHints?'Visible':'Hidden'],
    ['Floating shapes',i=>change({homeShapes:levels[(levels.indexOf(p.homeShapes)+1)%levels.length]},i),levels.includes(p.homeShapes)?p.homeShapes:'Soft'],
    ['Folder counts',i=>change({homeCounts:!p.homeCounts},i),p.homeCounts?'Visible':'Hidden'],
    ['Folder heading',i=>{
      const folderCaption=headings[(headings.indexOf(p.folderCaption)+1)%headings.length];
      change({folderCaption},i);
    },p.folderCaption],
    ['Status widgets',i=>widgets(0,()=>homeStyle(parent,i)),p.widgets.length+' active']
  ],parent,index,'Choose a heading for the preview. Turn off Folder counts to hide numbers on both screens.');
  sheet.children[0].classList.add('home-style');
}


function gameToolGlyph(host,path){
  if(!host||!document.createElementNS)return;
  const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg');
  svg.setAttribute('viewBox','0 0 24 24');
  svg.setAttribute('aria-hidden','true');svg.setAttribute('class','gx-icon');
  const stroke=document.createElementNS(ns,'path');
  stroke.setAttribute('d',path);svg.append(stroke);host.prepend(svg);
}
function gameFinder(parent=close){
  const perPage=6,collator=new Intl.Collator(undefined,{numeric:true,sensitivity:'base'});
  const sorts=['A–Z','Z–A','Recent','Most played','Play time'];
  const artModes=['Any','With art','Missing'],playModes=['Any','Played','Unplayed'];
  const fresh=()=>({text:'',system:'',art:0,star:false,play:0,sort:0});
  let filters=fresh(),page=0,results=[],systems=[],gamesRef,appsRef;
  const clean=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
  const positive=n=>Number.isFinite(n)&&n>0?n:0;
  const cover=game=>typeof game.art==='string'&&/^(?:blob:|data:image\/(?:png|jpeg|webp|svg\+xml)[;,]|https:\/\/appassets\.androidplatform\.net\/cover\/)/.test(game.art)?game.art:'';
  function collect(){
    gamesRef=roms;appsRef=apps;
    const needle=clean(filters.text),favorites=new Set(p.favorites),recent=new Map(p.recent.map((id,i)=>[id,i]));
    const counts=new Map();
    results=[];
    for(const game of roms.concat(apps)){
      const {title,system,id}=game;
      if(!title||!system||!id)continue;
      counts.set(system,(counts.get(system)||0)+1);
      if(filters.system&&filters.system!==system)continue;
      const star=favorites.has(id),plays=positive(p.plays[id]),time=positive(p.playtime[id]),rank=recent.get(id);
      const played=!!(plays||time||rank!==undefined);
      if(filters.star&&!star||filters.play&&played!==(filters.play===1))continue;
      if(filters.art&&!!cover(game)!==(filters.art===1))continue;
      if(needle&&!clean(title).includes(needle)&&!(typeof game.fileTitle==='string'&&clean(game.fileTitle).includes(needle)))continue;
      results.push({game,star,plays,time,rank:rank??Infinity});
    }
    systems=Array.from(counts).sort((a,b)=>collator.compare(a[0],b[0]));
    const byName=(a,b)=>collator.compare(a.game.title,b.game.title);
    results.sort([byName,(a,b)=>byName(b,a),(a,b)=>a.rank-b.rank||byName(a,b),
      (a,b)=>b.plays-a.plays||byName(a,b),(a,b)=>b.time-a.time||byName(a,b)][filters.sort]);
  }
  const add=(host,tag,cls,text)=>{
    const el=document.createElement(tag);el.className=cls;
    if(text!==undefined)el.textContent=text;
    host.append(el);return el;
  };
  function illustrate(host,{game,star}){
    const art=add(host,'i','gf-art');
    art.setAttribute('aria-hidden','true');
    const hue=Array.from(game.title.slice(0,20)).reduce((n,c)=>(n*31+c.codePointAt(0))%360,170);
    art.style.setProperty('--gf-hue',hue);
    add(art,'strong','gf-monogram',Array.from(game.title).slice(0,2).join('').toUpperCase());
    const src=cover(game);
    if(src){
      const img=add(art,'img','gf-image');
      img.alt='';img.decoding='async';img.onerror=()=>img.remove();img.src=src;
    }
    add(art,'b','gf-system',game.system);
    if(star)add(art,'b','gf-star','★');
    host.prepend(art);
  }
  function detail(entry,index){
    const {game,plays,time}=entry;
    function chooseGame(playNow){
      // Recheck after rescans so old results cannot dispatch an obsolete file.
      const android=game.system==='Android';
      const live=(android?apps:roms).find(t=>t.id===game.id&&t.system===game.system);
      const source=groups.findIndex(g=>g.key===(android?'android':'all'));
      if(!live||source<0||!groups[source].titles.includes(live)){
        show(0,true);say('Library changed. Choose a game again.');return;
      }
      close();
      if(playNow)launch(live);else go(source,live.id);
    }
    menu(game.title,[['Jump to game',()=>chooseGame(false)],['Play now',()=>chooseGame(true)]],
      ()=>show(index),0,game.system+'  ·  '+plays+(plays===1?' launch':' launches')+'  ·  '+Social.format(time)+' estimated');
    const section=sheet.children[0];
    section.classList.add('gf-detail');
    illustrate(section,entry);
  }
  function change(key,value,index){
    filters[key]=value;page=0;show(index,true);
  }
  function titleField(){
    field('Find a title',filters.text,s=>change('text',s.trim(),0),()=>show(0),'Search display names and original titles.');
  }
  function platforms(){
    const rows=[['All systems',()=>change('system','',1)],...systems.map(([name,count])=>
      [name,()=>change('system',name,1),String(count)])];
    menu('System',rows,()=>show(1),systems.findIndex(([name])=>name===filters.system)+1);
  }
  function show(index=0,refresh=false){
    if(refresh||gamesRef!==roms||appsRef!==apps)collect();
    const pages=Math.max(1,Math.ceil(results.length/perPage));
    page=Math.max(0,Math.min(page,pages-1));
    const slice=results.slice(page*perPage,page*perPage+perPage);
    const turn=delta=>{
      if(pages===1)return;
      page=wrap(page+delta,pages);Sound.play('page');
      show(focus>=6&&focus<6+slice.length?Math.min(focus,5+results.length-page*perPage):6);
    };
    function jump(){
      const backToPage=()=>show(7+slice.length);
      field('Go to page',String(page+1),s=>{
        const n=Number(s);
        if(!Number.isInteger(n)||n<1||n>pages){backToPage();say('Choose a page from 1 to '+pages);return;}
        page=n-1;show(6);
      },backToPage,'Choose a page from 1 to '+pages+'.');
    }
    const sort=()=>change('sort',wrap(filters.sort+1,sorts.length),5);
    const rows=[
      ['Title',titleField,filters.text||'Any'],
      ['System',platforms,filters.system||'All'],
      ['Artwork',()=>change('art',wrap(filters.art+1,3),2),artModes[filters.art]],
      ['Favorites',()=>change('star',!filters.star,3),filters.star?'Only':'Any'],
      ['Play state',()=>change('play',wrap(filters.play+1,3),4),playModes[filters.play]],
      ['Sort',sort,sorts[filters.sort]],
      ...slice.map((e,i)=>[e.game.title,()=>detail(e,6+i)])
    ];
    if(pages>1)rows.push(['L  Prev',()=>turn(-1)],[(page+1)+' / '+pages,jump],['Next  R',()=>turn(1)]);
    rows.push(['Reset',()=>{filters=fresh();page=0;show(0,true);}]);
    index=Math.max(0,Math.min(index,rows.length));
    menu('Game finder',rows,parent,index);
    const section=sheet.children[0];
    section.classList.add('gf-sheet');
    if(!section.querySelectorAll)return;
    const head=add(section,'div','gf-head'),facets=add(section,'div','gf-facets');
    const grid=add(section,'div','gf-grid'),foot=add(section,'div','gf-foot');
    head.append(section.querySelector('h2'));
    gameToolGlyph(head.querySelector('h2'),'M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M16 16l5 5');
    const count=add(head,'output','gf-count',results.length+(results.length===1?' match':' matches'));
    count.setAttribute('aria-live','polite');
    head.append(buttons.at(-1));
    for(let i=0;i<6;i++){
      const b=buttons[i];
      b.classList.toggle('gf-filtered',!!filters[['text','system','art','star','play','sort'][i]]);
      facets.append(b);
      if(i===0||i===5)b.prepend(add(b,'kbd','gf-key',i===0?'X':'Y'));
      b.title=rows[i][0]+' · '+rows[i][2];
    }
    ['M3 5h18v14H3zM6 12h4M8 10v4M15 13h.1M18 11h.1',
     'M3 4h18v16H3zM3 16l5-5 4 4 4-4 5 5M15 8h.1',
     'M12 3l2.7 5.7 6.3.8-4.5 4.5 1.1 6.3L12 17l-5.6 3.3 1.1-6.3L3 9.5l6.3-.8Z',
     'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l3 2'
    ].forEach((path,i)=>gameToolGlyph(buttons[i+1],path));
    slice.forEach((entry,i)=>{
      const b=buttons[i+6];
      b.classList.add('gf-game');
      b.setAttribute('aria-label',entry.game.title+' · '+entry.game.system+(entry.star?' · Favorite':''));
      b.title=entry.game.title;
      grid.append(b);illustrate(b,entry);
    });
    if(!slice.length){
      const empty=add(grid,'div','gf-empty');
      add(empty,'strong','',systems.length?'No matches':'No games yet');
      add(empty,'div','',systems.length?'Try another filter or choose Reset.':'Choose a ROM folder in Game library.');
    }
    if(pages>1){
      foot.append(...buttons.slice(6+slice.length,-2));
      foot.children[1].setAttribute('aria-label','Go to page '+(page+1)+' of '+pages);
    }else add(foot,'div','gf-hint','A  Options   ·   X  Title   ·   Y  Sort');
    buttons.at(-2).classList.add('gf-reset');
    section.append(buttons.at(-2));
    // Follow the displayed keys after rotation or resizing, including partial pages.
    section.pad=(key,i)=>{
      if(key==='l'||key==='r'){turn(key==='l'?-1:1);return true;}
      if(key==='x'){titleField();return true;}
      if(key==='y'){sort();return true;}
      if(!['up','down','left','right'].includes(key))return false;
      const vertical=key==='up'||key==='down',sign=key==='up'||key==='left'?-1:1;
      const point=b=>{
        const r=b.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
        return vertical?[y,x]:[x,y];
      };
      const [a,b]=point(buttons[i]);
      let best=Infinity,next=i;
      buttons.forEach((el,n)=>{
        const [x,y]=point(el),d=(x-a)*sign;
        if(d<=2)return;
        const score=d+Math.abs(y-b)*2;
        if(score<best){best=score;next=n;}
      });
      if(next!==i){Sound.play('move');highlight(next);}
      return true;
    };
    section.scrollTop=0;highlight(index);
  }
  show(0,true);
}


// A draft never touches the profile until Save shelf. Membership is always
// evaluated by the same predicate used on Home, including after a rescan.
function smartShelves(parent=close){
  const rules=()=>Catalog.shelfRules(p);
  const count=n=>n.toLocaleString()+(n===1?' title':' titles');
  const label=key=>groups.find(g=>g.key===key);
  const values={favorite:['Any','Favorites only','Not favorites'],played:['Any','Played','Unplayed'],art:['Any','Has artwork','Missing art']};
  const modes=['any','yes','no'];
  const blank=()=>({name:'Shelf '+(rules().length+1),systems:[],favorite:'any',played:'any',art:'any',text:''});
  function list(index=0){
    const all=rules();
    const rows=[['New shelf',()=>edit(),'+']];
    for(const [key,spec] of all){
      const g=label(key);
      rows.push([g?.label||spec.name,i=>edit(key,{...spec,name:g?.label||spec.name},i),
        (g?.pinned?'★  ':'')+count(g?.count||0)]);
    }
    if(!all.length)rows.push(
      ['Unplayed favorites',()=>edit('',{...blank(),name:'Unplayed favorites',favorite:'yes',played:'no'}),'Try preset'],
      ['Needs artwork',()=>edit('',{...blank(),name:'Needs artwork',art:'no'}),'Try preset']
    );
    menu('Smart shelves',rows,()=>parent(),index,'Choose filters to build a Home folder that updates as you play.');
    const section=sheet.children[0];
    section.classList.add('sh13-list');
    buttons.slice(1,all.length+1).forEach((b,i)=>{
      const g=label(all[i][0]);
      b.classList.add('sh13-existing');
      b.style.setProperty('--shelf-tone',folderTint(g?.color,Math.max(0,groups.indexOf(g))));
    });
  }
  function edit(key='',draft=blank(),returnIndex=0){
    if(!key&&rules().length>=Catalog.shelfLimit)return say('Delete a shelf before adding another');
    const original=key&&label(key);
    let pin=p.front.includes(key);
    const leave=()=>list(returnIndex);
    function commit(){
      if(!key){
        let id=Date.now();
        do{key='shelf:'+(id++).toString(36);}
        while(Object.prototype.hasOwnProperty.call(p.shelfSpecs,key)||Object.prototype.hasOwnProperty.call(p.folders,key)||p.front.includes(key)||p.order.includes(key));
      }
      p.shelfSpecs=Object.fromEntries(rules());
      p.shelfSpecs[key]=draft;
      // Keep a Home rename, color, sort, launch mode and placement on edits.
      if(p.folders[key])p.folders[key]={...p.folders[key],label:draft.name};
      if(pin&&!p.front.includes(key))p.front.unshift(key);
      else if(!pin)p.front=p.front.filter(x=>x!==key);
      save();close();home=true;query='';rebuild(true,key);
      Sound.play('folder');
    }
    function remove(index){
      menu('Delete '+original.label+'?',[
        ['Delete shelf only',()=>{
          delete p.shelfSpecs[key];delete p.folders[key];positions.delete(key);
          p.front=p.front.filter(x=>x!==key);p.order=p.order.filter(x=>x!==key);
          if(returnKey===key)returnKey='all';
          if(group()?.key===key){home=true;query='';}
          save();rebuild();list();
        }]
      ],()=>editor(index),1,'Your titles, files and play history stay in place.');
    }
    function preview(section){
      const box=document.createElement('aside');
      box.className='sh13-preview';
      box.innerHTML='<div class="sh13-folio" aria-hidden="true"></div><div class="sh13-details"><strong></strong><div role="status"></div></div>';
      section.insertBefore(box,buttons[0]);
      section.classList.add('sh13-editor');
      const art=box.firstElementChild,details=box.lastElementChild;
      function update(){
        const match=Catalog.shelfMatcher(p,draft),hits=[];
        let total=0;
        for(const library of [roms,apps])for(const t of library){
          if(!match(t))continue;
          if(++total<=3)hits.push(t);
        }
        details.firstElementChild.textContent=draft.name;
        details.lastElementChild.textContent=count(total)+'  ·  '+(pin?'Pinned to front':'Live preview');
        art.replaceChildren();
        for(const [i,t] of hits.entries()){
          const slip=document.createElement('i');
          slip.textContent=t.title.slice(0,2);
          slip.style.setProperty('--turn',String((i-(hits.length-1)/2)*15)+'deg');
          if(typeof t.art==='string'&&/^(data:image\/|blob:|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(t.art)){
            const img=document.createElement('img');
            img.alt='';img.onerror=()=>img.remove();img.src=t.art;slip.append(img);
          }
          art.append(slip);
        }
      }
      update();
      return update;
    }
    function systems(index){
      const choices=new Set(draft.systems);
      for(const group of [roms,apps])for(const t of group){
        if(typeof t.system==='string'&&t.system.trim()&&t.system.length<=100)choices.add(t.system);
      }
      const names=[...choices].sort((a,b)=>a.localeCompare(b));
      let update;
      function pick(name){
        if(!name)draft.systems=[];
        else if(draft.systems.includes(name))draft.systems=draft.systems.filter(v=>v!==name);
        else if(draft.systems.length>=128)return say('Up to 128 systems per shelf');
        else draft.systems.push(name);
        refresh();update();
      }
      function refresh(){
        ['',...names].forEach((system,i)=>{
          const enabled=system?draft.systems.includes(system):!draft.systems.length;
          buttons[i+1].setAttribute('aria-pressed',String(enabled));
          buttons[i+1].lastElementChild.textContent=enabled?'Selected':system?'Add':'Reset';
        });
      }
      const done=()=>editor(index);
      menu('Choose systems',[['Done',done,'A'],['All systems',()=>pick(''),'Reset'],
        ...names.map(name=>[name,()=>pick(name),'Add'])],done);
      update=preview(sheet.children[0]);refresh();highlight(0);
      sheet.children[0].scrollTop=0;
    }
    function editor(index=0){
      const actions=new Map(),rows=[];
      let update;
      function cycleRow(title,read,change){
        const n=rows.length;
        const cycle=step=>{
          change(step);buttons[n].lastElementChild.textContent=read();update();
        };
        actions.set(n,cycle);rows.push([title,()=>cycle(1),read()]);
      }
      function type(title,key,max,hint){
        rows.push([title,i=>field(title,draft[key],v=>{
          if(!v&&key==='name')return say('Give the shelf a name');
          if(v.length>max)return say('Use up to '+max+' characters');
          draft[key]=v;editor(i);
        },()=>editor(i),hint),draft[key]||'Any']);
      }
      rows.push(['Save shelf',commit,'Show on Home']);
      type('Shelf name','name',32,'Up to 32 characters.');
      rows.push(['Systems',systems,draft.systems.length>1?draft.systems.length+' selected':draft.systems[0]||'All']);
      for(const [key,title] of [['favorite','Favorites'],['played','Play status'],['art','Artwork']]){
        cycleRow(title,()=>values[key][modes.indexOf(draft[key])],
          step=>draft[key]=modes[wrap(modes.indexOf(draft[key])+step,3)]);
      }
      type('Contains','text',64,'Title, system or folder path. Leave blank for all.');
      cycleRow('Pin to front',()=>pin?'On':'Off',()=>pin=!pin);
      if(key)rows.push(['Delete shelf',remove]);
      menu(key?'Edit shelf':'New shelf',rows,leave,index);
      const section=sheet.children[0];
      update=preview(section);
      for(const n of actions.keys())buttons[n].classList.add('sh13-cycle');
      section.pad=(key,n)=>{
        if(!actions.has(n)||!['left','right'].includes(key))return false;
        Sound.play('move');actions.get(n)(key==='left'?-1:1);return true;
      };
      highlight(index);
      if(!index)section.scrollTop=0;
    }
    editor();
  }
  list();
}


// A temporary selection, independent of the home grid until Details or Launch.
function gameDesk(parent=close){
  const origin=current()&&group()?.titles.length?group():null;
  const source=origin||groups.find(g=>g.key==='all'&&g.titles.length)||groups.find(g=>g.key==='android');
  const key=source?.key;
  const list=()=>groups.find(g=>g.key===key)?.titles||[];
  const empty=()=>menu('Game desk',[['Game library',library]],parent,0,'Choose a game folder in Game library to browse its covers.');
  if(!list().length)return empty();
  let index=origin?selected:0,id=list()[index]?.id;
  // A scan can arrive at any time. Never dispatch by an obsolete index.
  function locate(){
    const titles=list();
    if(titles[index]?.id!==id)index=titles.findIndex(t=>t.id===id);
    return titles[index];
  }
  function action(fn){
    const title=locate();
    if(!title){
      if(!list().length)return empty();
      index=0;paint();say('Library changed · check your selection');return;
    }
    fn(title);
  }
  function browse(step){
    if(!list().length)return empty();
    locate();index=wrap(index+step,list().length);
    Sound.play('move');paint(step);
  }
  function change(field){
    action(t=>{
      const old=p[field],remove=old.includes(t.id);
      if(field==='pins'&&!remove&&old.length>=3)return say('Unpin a shortcut first');
      p[field]=remove?old.filter(v=>v!==t.id):old.concat(t.id);
      save();rebuild();
      if(!list().length)return parent();
      const next=list().findIndex(v=>v.id===t.id);
      index=next<0?Math.min(index,list().length-1):next;
      paint();
    });
  }
  function inspect(){
    action(t=>{
      const target=groups.findIndex(g=>g.key===key);
      close();
      if(current()!==t)go(target,t.id);
      if(current()?.id===t.id)details();
    });
  }
  menu('Game desk',[
    ['Launch',()=>action(t=>{
      close();
      // Keep the source folder's emulator and lower-display policy.
      if(!home&&group()?.key===key&&items[index]===t){selected=index;draw();}
      launch(t);
    }),'A'],
    ['Favorite',()=>change('favorites'),'X'],
    ['Pin',()=>change('pins')],
    ['Details',inspect,'Y'],
    ['Previous',()=>browse(-1),'L'],['Next',()=>browse(1),'R']
  ],parent);
  const page=sheet.children[0];
  if(!page?.querySelector||buttons.length<7)return;
  page.classList.add('gd14');
  const [play,fav,pin,info,prev,next,exit]=buttons;
  const el=(tag,cls,host,text)=>{
    const n=document.createElement(tag);n.className='gd14-'+cls;
    if(text!==undefined)n.textContent=text;
    host.append(n);return n;
  };
  const head=el('div','head',page);
  head.append(page.querySelector('h2'));
  const pos=el('span','pos',head);head.append(exit);
  gameToolGlyph(head.querySelector('h2'),'M4 3h13l3 3v15H4zM8 3v6h8V3M8 15h8M8 18h8');
  gameToolGlyph(play,'M6 3l14 9-14 9Z');
  gameToolGlyph(fav,'M12 3l2.7 5.7 6.3.8-4.5 4.5 1.1 6.3L12 17l-5.6 3.3 1.1-6.3L3 9.5l6.3-.8Z');
  gameToolGlyph(pin,'M6 4h12l-2 6 4 5H4l4-5zM12 15v6');
  gameToolGlyph(info,'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v6M12 7h.1');
  const deck=el('div','deck',page);
  const covers=el('div','covers',deck);
  covers.setAttribute('aria-hidden','true');
  deck.append(prev,next);
  prev.setAttribute('aria-label','Previous game');
  next.setAttribute('aria-label','Next game');
  const data=el('div','data',page);
  const system=el('span','system',data),name=el('h3','title',data);
  name.setAttribute('aria-live','polite');
  const playerName=el('div','route',data);
  const stats=el('div','stats',data);
  data.append(play);
  const tools=el('div','tools',page);tools.append(fav,pin,info);
  const update=(b,yes,on,off)=>{
    b.setAttribute('aria-pressed',String(yes));
    b.querySelector('span').textContent=yes?on:off;
  };
  function cover(t,slot){
    const card=el('div','card',covers);
    card.dataset.slot=slot;
    const art=el('div','art',card);
    let hue=0;for(const c of String(t.title).slice(0,60))hue=(hue*31+c.charCodeAt(0))%360;
    art.style.setProperty('--gd-hue',String(hue));
    el('strong','placeholder',art,String(t.title).slice(0,90));
    const url=t.art;
    // Only artwork from the bundled showcase, local previews or native cover cache.
    if(typeof url==='string'&&(/^(?:blob:|data:image\/(?:png|webp|jpeg|gif)[;,]|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(url)
       ||(!native&&url.startsWith('data:image/svg+xml,')))){
      const img=el('img','image',art);
      img.alt='';img.draggable=false;img.onerror=()=>img.remove();img.src=url;
    }
  }
  function paint(step=0){
    const titles=list(),t=titles[index];
    if(!t)return;
    id=t.id;
    pos.textContent=(index+1)+' / '+titles.length;
    for(const b of [prev,next])b.hidden=titles.length===1;
    system.textContent=t.system;
    name.textContent=t.title;name.title=t.title;
    playerName.textContent=t.system==='Android'?'Android app':routes.label(t);
    playerName.title=playerName.textContent;
    const count=Number.isSafeInteger(p.plays[id])&&p.plays[id]>0?p.plays[id]:0;
    const seconds=Number.isFinite(p.playtime[id])&&p.playtime[id]>0?p.playtime[id]:0;
    stats.textContent=count+' '+(count===1?'launch':'launches')+(seconds?' · ~'+Social.format(seconds):'');
    update(fav,p.favorites.includes(id),'Unfavorite','Favorite');
    update(pin,p.pins.includes(id),'Unpin','Pin');
    covers.replaceChildren();
    if(titles.length>1){
      cover(titles[wrap(index-1,titles.length)],'left');
      cover(titles[wrap(index+1,titles.length)],'right');
    }
    cover(t,'main');
    if(step&&p.motion&&!p.eco&&!display19Read().still&&!matchMedia('(prefers-reduced-motion:reduce)').matches)
      covers.lastElementChild.animate?.([{transform:'translateX('+(step*17)+'%) scale(.94)'},{transform:'none'}],{duration:175,easing:'ease-out'});
    if(paired()){
      page.pairedPreview={id,title:t.title,system:t.system,folder:false,hubKey:'',art:t.art||'',arts:t.art?[t.art]:[]};
      const scene=heroData();
      if(simulator)window.parent.showPanel?.(scene,true,p.swapped,tv(),p.display);
      if(native&&!paused)send('scene',scene);
    }
  }
  page.onExit=()=>{page.pairedPreview=null;if(paired()&&!paused)syncOpening();};
  page.pad=(k,i)=>{
    if(['left','right','l','r'].includes(k)){browse(k==='left'||k==='l'?-1:1);return true;}
    if(k==='x'||k==='y'){(k==='x'?fav:info).click();return true;}
    if(k==='up'||k==='down'){
      const order=[0,1,2,3,6],at=order.indexOf(i);
      Sound.play('move');highlight(order[wrap(at+(k==='up'?-1:1),order.length)]);return true;
    }
    return false;
  };
  let start=null;
  covers.onpointerdown=e=>{
    if(e.button!==0||!e.isPrimary)return;
    start=e.clientX;covers.setPointerCapture?.(e.pointerId);
  };
  covers.onpointercancel=()=>{start=null;};
  covers.onpointerup=e=>{
    if(start===null||!e.isPrimary)return;
    const dx=e.clientX-start;start=null;
    if(Math.abs(dx)>24)browse(dx<0?1:-1);
  };
  paint();highlight(0);
}


// Check what Home receives, after Android and Cartigan mapping. No raw key
// capture, binding changes or persistence. Quick, Swap and Back keep priority.
function controllerLab(parent=close){
  let listening=true,last='',total=0;
  const seen=new Set(),index=new Map();
  const teams=[
    ['Move',[['up','↑','Up'],['left','←','Left'],['down','↓','Down'],['right','→','Right']]],
    ['Face',[['a','A','Enter'],['x','X','X'],['y','Y','Y']]],
    ['Shoulders',[['l','L','Q'],['r','R','E'],['l2','L2','['],['r2','R2',']']]],
    ['More',[['l3','L3','C'],['r3','R3','V'],['select','Sel','/'],['start','Start','S']]]
  ];
  const names={up:'Up',left:'Left',down:'Down',right:'Right',select:'Select',start:'Start'};
  menu('Controller lab',[
    ['Pause',()=>toggle()],
    ['Reset',()=>{seen.clear();total=0;last='';render();}],
    ['AYN test',()=>testKey(5)],
    ['Setup',()=>hardware(2)]
  ],parent);
  const view=sheet.children[0];
  view.classList.add('thor-lab');
  const add=(host,tag,cls,text)=>{
    const node=document.createElement(tag);
    node.className='tl-'+cls;
    if(text)node.textContent=text;
    host.append(node);return node;
  };
  const title=view.querySelector('h2');
  const top=add(view,'div','top');
  top.append(title);
  const status=add(top,'div','state');
  const body=add(view,'div','body');
  const art=add(body,'div','art');
  art.setAttribute('aria-hidden','true');
  // The illustrated keys are driven exclusively by received action names.
  // Only fixed geometry and labels defined here go into the SVG.
  const key=(k,x,y,shape,label='',size=8,tint='#e4efff')=>
    `<g data-pad="${k}" transform="translate(${x} ${y})"><g>${shape}<text fill="${tint}" y="${size*.35}" font-size="${size}">${label}</text></g></g>`;
  const pill='<rect x="-13" y="-5" width="26" height="10" rx="5"/>';
  const stick='<circle r="17" fill="#152442" stroke="#54f7d8" stroke-width="2.4"/><circle class="tl-switch" r="13" fill="url(#tl-cap)"/><circle r="9" fill="none" stroke="#172033" stroke-width="2"/>';
  const bezel='<circle class="tl-switch" r="8" stroke="#121d31" stroke-width="1.7"/>';
  const arm='<rect class="tl-switch" x="-7" y="-7" width="14" height="14" rx="2"/>';
  art.innerHTML=`<svg viewBox="0 0 284 298" xmlns="http://www.w3.org/2000/svg" text-anchor="middle" font-family="inherit" font-weight="800">
    <defs>
      <linearGradient id="tl-pearl" x2=".16" y2="1"><stop stop-color="white"/><stop offset=".5" stop-color="#e7f3ff"/><stop offset="1" stop-color="#bed3e8"/></linearGradient>
      <linearGradient id="tl-glass" x2=".3" y2="1"><stop stop-color="#11213c"/><stop offset="1" stop-color="#234c68"/></linearGradient>
      <linearGradient id="tl-joint" x2="0" y2="1"><stop stop-color="#748ba9"/><stop offset=".4" stop-color="#f3fbff"/><stop offset="1" stop-color="#7991b1"/></linearGradient>
      <radialGradient id="tl-cap"><stop stop-color="#1a263c"/><stop offset=".78" stop-color="#2d415d"/><stop offset="1" stop-color="#657892"/></radialGradient>
    </defs>
    <rect x="22" y="12" width="240" height="278" rx="20" fill="#06152e" opacity=".48"/>
    <rect x="22" y="7" width="240" height="140" rx="15" fill="url(#tl-pearl)"/>
    <rect x="26" y="11" width="232" height="134" rx="12" fill="#081325"/>
    <rect x="31" y="16" width="222" height="124" rx="8" fill="url(#tl-glass)"/>
    <path d="M31 89Q55 66 95 89T180 94T253 65V131Q253 140 244 140H39Q31 140 31 131Z" fill="#3a8fbc" opacity=".34"/>
    <path d="M31 99Q76 139 142 109T253 96V131Q253 140 244 140H39Q31 140 31 131Z" fill="#5ffbda" opacity=".28"/>
    <path d="M31 127Q84 88 156 115T253 110V131Q253 140 244 140H39Q31 140 31 131Z" fill="#73ffdf" opacity=".25"/>
    <g fill="#fff"><text class="tl-caption" x="142" y="48" font-size="12" letter-spacing="2">AYN THOR</text>
      <text class="tl-key" x="142" y="91" font-size="36">Ready</text>
      <text class="tl-tally" x="142" y="126" font-size="15">0 inputs</text></g>
    <rect x="22" y="148" width="240" height="136" rx="17" fill="#7b99bd"/>
    <rect x="21" y="145" width="242" height="134" rx="17" fill="url(#tl-pearl)" stroke="white"/>
    <rect x="29" y="143" width="226" height="10" rx="5" fill="url(#tl-joint)"/>
    <path d="M70 144V152M101 144V152M183 144V152M214 144V152" stroke="#607d99"/>
    <rect x="219" y="146" width="9" height="3" rx="1.5" fill="#43ffb9"/>
    <rect x="73" y="155" width="138" height="121" rx="8" fill="#0b1527"/>
    <rect x="77" y="159" width="130" height="113" rx="5" fill="url(#tl-glass)"/>
    <circle cx="142" cy="215" r="42" stroke="#587694" fill="none" stroke-width="7"/>
    <circle class="tl-dial" cx="142" cy="215" r="42" transform="rotate(-90 142 215)" stroke="#63ffdc" stroke-linecap="round" fill="none" stroke-width="7" stroke-dasharray="0 264"/>
    <text class="tl-score" x="142" y="224" font-size="25" fill="white">0/15</text>
    <g fill="#2e415b">
      ${key('select',47,163,pill,'SEL',6.5)}${key('start',237,163,pill,'START',6)}
      ${key('l3',47,197,stick)}${key('r3',237,239,stick)}
      ${key('up',47,224,arm,'▲',6)}${key('down',47,252,arm,'▼',6)}${key('left',33,238,arm,'◀',6)}${key('right',61,238,arm,'▶',6)}
      <circle cx="47" cy="238" r="9"/>
      ${key('a',252,195,bezel,'A',9,'#74ffd9')}${key('b',237,210,bezel,'B',9,'#ff9992')}
      ${key('x',237,180,bezel,'X',9,'#8ad7ff')}${key('y',222,195,bezel,'Y',9,'#ffe78d')}
      ${key('l2',18,115,pill,'L2')}${key('l',18,132,pill,'L')}
      ${key('r2',266,115,pill,'R2')}${key('r',266,132,pill,'R')}
    </g>
    <g fill="#9bb3ce" stroke="#5a7699"><rect x="35" y="266" width="24" height="7" rx="4"/><rect x="225" y="266" width="24" height="7" rx="4"/></g>
  </svg>`;
  const side=add(body,'div','side');
  const dashboard=add(side,'div','dashboard');
  const count=add(dashboard,'strong','count');
  const lastKey=add(dashboard,'span','last');
  const list=add(side,'div','list');
  list.setAttribute('role','list');
  list.setAttribute('aria-label','Mapped actions');
  for(const [label,items] of teams){
    const line=add(list,'div','row');
    line.setAttribute('role','listitem');
    add(line,'span','label',label);
    const group=add(line,'div','group');
    for(const [name,caption,hotkey] of items){
      const cell=add(group,'span','chip',caption);
      index.set(name,{hotkey,cell,action:names[name]||caption,part:art.querySelector('[data-pad="'+name+'"]')});
    }
  }
  const cue=add(side,'div','cue');
  cue.setAttribute('role','status');
  const footer=add(view,'div','foot');
  const guide=add(view,'div','help');
  const actions=buttons.slice();
  actions.forEach((b,i)=>{
    footer.append(b);
    b.setAttribute('aria-label',['Pause listening','Reset checklist','Test AYN button','Displays & controls','Back'][i]);
  });
  const readout=art.querySelector('.tl-key'),tally=art.querySelector('.tl-tally'),score=art.querySelector('.tl-score'),dial=art.querySelector('.tl-dial');
  function render(){
    const active=index.get(last);
    let next=null;
    for(const [k,item] of index){
      const done=seen.has(k);
      if(!done&&!next)next=item;
      item.part.classList.toggle('tl-seen',done);
      item.part.classList.toggle('tl-hot',last===k);
      item.cell.classList.toggle('tl-seen',done);
      item.cell.classList.toggle('tl-hot',last===k);
      item.cell.setAttribute('aria-label',item.action+(done?' received':' pending'));
      item.cell.title=item.action+(native?'':' · Keyboard '+item.hotkey);
    }
    readout.textContent=active?.action||'Ready';
    tally.textContent=total+' input'+(total===1?'':'s');
    const parts=seen.size+'/'+index.size;
    count.textContent=parts+' checked';
    score.textContent=parts;
    lastKey.textContent=active?'Last · '+active.action:'';
    dial.setAttribute('stroke-dasharray',(seen.size/index.size*264)+' 264');
    view.dataset.listening=String(listening);
    status.textContent=listening?(native?'Mapped input':'Preview'):'Paused';
    actions[0].querySelector('span').textContent=listening?'Pause':'Resume';
    actions[0].setAttribute('aria-label',listening?'Pause listening':'Resume listening');
    cue.textContent=!next?'All mapped actions received':listening?
      'Try '+next.action+(native?'':' · Keyboard '+next.hotkey):'Move with arrows · A to choose';
    guide.textContent=listening?(native?'Start pauses · B returns':'Start / S pauses · B / Esc returns'):'Start resumes · B returns';
  }
  function toggle(){
    listening=!listening;
    highlight(0);render();
  }
  view.pad=(k)=>{
    if(k==='b'||!index.has(k))return false;
    if(!listening){
      if(k==='start'){toggle();return true;}
      return false;
    }
    const fresh=!seen.has(k);
    seen.add(k);last=k;total++;
    if(k==='start')toggle();else render();
    if(fresh)Sound.play(seen.size===index.size?'open':'move');
    return true;
  };
  // Only the single keyboard preview lacks a left stick click shortcut.
  // Keep this binding local to the lab and let the native bridge own input.
  if(!native)view.addEventListener('keydown',event=>{
    if(listening&&!paused&&!locked&&!event.repeat&&!event.ctrlKey&&!event.metaKey&&!event.altKey&&event.key.toLowerCase()==='c'){
      event.preventDefault();view.pad('l3');
    }
  });
  render();
  highlight(0);
  view.scrollTop=0;
}


// Each built-in score loops until the listener changes it. Previous, next
// and shuffle operate on the selected shelf, leaving its saved order intact.
// The deadline belongs to this session, never a saved profile or a folder.
function sleepChanged(left){
  if(!left){
    p.music=false;
    save();
    draw();
  }
  sheet.children[0]?.sleepUpdate?.(left);
}
function sleepLabel(left){
  return left>59?Math.ceil(left/60)+'m':left+'s';
}
function musicRoom(parent=close){
  const catalog=Sound.tracks.slice(1);
  const shelves=['all','favorites','playlist'];
  const tracksOnly=value=>Array.isArray(value)?[...new Set(value.filter(t=>catalog.includes(t)))]:[];
  p.musicStars=tracksOnly(p.musicStars);
  p.musicQueue=tracksOnly(p.musicQueue);
  if(!shelves.includes(p.musicShelf))p.musicShelf='all';
  const collection=()=>p.musicShelf==='playlist'?p.musicQueue:p.musicShelf==='favorites'?p.musicStars:catalog;
  const iconPaths={
    previous:'M6 5v14m13-14L9 12l10 7z',next:'M18 5v14M5 5l10 7-10 7z',
    play:'M6 4l13 8-13 8z',stop:'M6 6h12v12H6z',
    shuffle:'M3 6h2.5c5 0 7 12 12 12H21m-3-3 3 3-3 3M3 18h2.5q2 0 4-3m5-6q1.8-3 4-3H21m-3-3 3 3-3 3',
    heart:'M12 20C6 15 2 12 2 8a5 5 0 0 1 10-1A5 5 0 0 1 22 8c0 4-4 7-10 12Z',
    playlist:'M3 5h12M3 10h9M3 15h6m11 1V6h2m-2 10a3.6 3.6 0 1 1-7.2 0 3.6 3.6 0 1 1 7.2 0',
    all:'M12 2a10 10 0 1 1 0 20 10 10 0 1 1 0-20m0 7a3 3 0 1 1 0 6 3 3 0 1 1 0-6',
    add:'M5 12h14M12 5v14',added:'M4 12l5 5L20 6',remove:'M6 6l12 12M18 6 6 18',
    up:'M5 15l7-7 7 7',down:'M5 9l7 7 7-7',
    sleep:'M20 14A9 9 0 0 1 10 3a9.25 9.25 0 1 0 10 11ZM15 4h6l-6 6h6',
    theme:'M12 2l2.8 7.2L22 12l-7.2 2.8L12 22l-2.8-7.2L2 12l7.2-2.8z',
    volume:'M3 9h4l5-5v16l-5-5H3zm13-1q4 4 0 8m3-11q6 7 0 14'
  };
  const icon=name=>'<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2"><path d="'+iconPaths[name]+'"/></svg>';
  const padNum=n=>String(n).padStart(2,'0');
  const playing=()=>p.music&&p.musicVolume>0;
  function show(anchor='power',scroll=0){
    const rows=[],ids=[],titles=[],list=collection(),queue=p.musicShelf==='playlist';
    function action(id,label,fn){
      ids.push(id);titles.push(label);rows.push([label,fn]);
      return rows.length-1;
    }
    function saveSound(){
      Sound.configure(p);save();draw();paint();
    }
    function play(song){
      if(!p.musicVolume)return volume();
      p.track=song;p.music=true;saveSound();
      const at=list.indexOf(Sound.nowPlaying());
      if(at>=0){
        if(tracks.some(row=>row.includes(focus)))highlight(tracks[at][0]);
        else lines[at].scrollIntoView({block:'nearest'});
      }
    }
    function power(){
      if(!p.musicVolume)return volume();
      p.music=!p.music;saveSound();
    }
    function step(direction){
      if(!list.length)return say('Choose tracks in All first');
      const current=list.indexOf(Sound.nowPlaying());
      const start=current<0?(direction<0?0:-1):current;
      play(list[wrap(start+direction,list.length)]);
    }
    function random(){
      if(!list.length)return say('Choose tracks in All first');
      const pool=list.length>1?list.filter(t=>t!==Sound.nowPlaying()):list;
      play(pool[Math.floor(Math.random()*pool.length)]);
    }
    function volume(){
      const offset=rail.scrollTop;
      level('Music volume','musicVolume',()=>show('volume',offset))[1](0);
    }
    function switchShelf(name){
      p.musicShelf=name;save();show(name);
    }
    function change(track,kind){
      const before=rail.scrollTop,i=list.indexOf(track);
      const target=kind==='star'?p.musicStars:p.musicQueue;
      const index=target.indexOf(track);
      if(kind==='up'||kind==='down'){
        const to=index+(kind==='up'?-1:1);
        if(to<0||to>=target.length)return;
        [target[index],target[to]]=[target[to],target[index]];
        say(track+' moved to '+(to+1),true);
      }else if(index<0)target.push(track);
      else target.splice(index,1);
      save();
      const next=list.includes(track)?track:list[Math.min(i,list.length-1)];
      show(next?(kind==='star'&&queue?'track':kind)+next:'browse',before);
    }
    const theme=action('theme','Theme music',()=>play('Auto'));
    function timerMenu(){
      const exit=()=>show('sleep',rail.scrollTop);
      const choices=[5,15,30,45,60,90];
      const rows=choices.map(minutes=>[minutes+' minutes',()=>{
        if(!p.musicVolume)return say('Raise music volume first.');
        if(!p.music){p.music=true;Sound.configure({music:true});save();}
        Sound.sleep(minutes,sleepChanged);
        exit();
      }]);
      const armed=Sound.sleepLeft()>0;
      if(armed)rows.unshift(['Cancel timer',()=>{Sound.sleep(0);exit();}]);
      const dialog=menu('Sleep timer',rows,exit,0,
        'Start music and fade it out over the final 15 seconds. Time away counts. The timer ends if you stop music or restart Cartigan.');
      const status=document.createElement('strong');
      dialog.querySelector('p').prepend(status);
      dialog.sleepUpdate=left=>{
        if(!left&&armed)return timerMenu();
        status.textContent=left?sleepLabel(left)+' left · ':'';
      };
      dialog.sleepUpdate(Sound.sleepLeft());
    }
    const vol=action('volume','Music volume',volume);
    const sleep=action('sleep','Sleep timer',timerMenu);
    const transport=[
      action('previous','Previous track',()=>step(-1)),action('power','Play music',power),
      action('next','Next track',()=>step(1)),action('shuffle','Shuffle pick',random)
    ];
    const tabs=shelves.map((s,i)=>action(s,['All','Favorites','Playlist'][i],()=>switchShelf(s)));
    const tracks=list.map(track=>{
      const entry=[action('track'+track,track,()=>play(track))];
      if(queue){
        entry.push(action('up'+track,'Move '+track+' up',()=>change(track,'up')));
        entry.push(action('down'+track,'Move '+track+' down',()=>change(track,'down')));
      }else{
        entry.push(action('star'+track,(p.musicStars.includes(track)?'Unfavorite ':'Favorite ')+track,()=>change(track,'star')));
      }
      entry.push(action('add'+track,(p.musicQueue.includes(track)?'Remove from playlist · ':'Add to playlist · ')+track,()=>change(track,'add')));
      return entry;
    });
    if(!tracks.length)tracks.push([action('browse','Browse all',()=>switchShelf('all'))]);
    const start=Math.max(0,ids.indexOf(anchor));
    menu('Music room',rows,parent,start);
    const root=sheet.children[0],keys=Array.from(root.querySelectorAll('button'));
    if(!keys.length)return;
    root.classList.add('mr-room');
    updateMusic();
    root.classList.toggle('mr-static',p.eco||!p.animated||!p.motion);
    function group(name,host=root){
      const el=document.createElement('div');
      el.className='mr-'+name;host.append(el);return el;
    }
    function button(host,n,mark,label=''){
      const key=keys[n];
      key.classList.remove('tb-sample');
      key.dataset.mr=ids[n];key.title=titles[n];key.setAttribute('aria-label',titles[n]);
      key.innerHTML=mark?icon(mark):'';
      if(label){
        const text=document.createElement('span');text.textContent=label;key.append(text);
      }
      host.append(key);return key;
    }
    const head=group('head');
    head.append(root.querySelector('h2'));
    const auto=button(head,theme,'theme','Theme music');
    button(head,vol,'volume',p.musicVolume+'%');
    const timer=button(head,sleep,'sleep','Timer');
    function displayTime(left){
      timer.lastElementChild.textContent=left?sleepLabel(left):'Timer';
      timer.title=left?'Sleep timer · '+sleepLabel(left)+' left':'Sleep timer';
      timer.setAttribute('aria-label',timer.title);
      timer.setAttribute('aria-pressed',String(!!left));
    }
    root.sleepUpdate=left=>{if(left)displayTime(left);else paint();};
    head.append(keys.at(-1));
    const deck=group('deck'),art=group('art',deck);
    art.setAttribute('aria-hidden','true');
    art.innerHTML='<i></i>';
    const status=group('status',deck),title=group('track',deck);
    title.setAttribute('aria-live','polite');
    const player=group('player',deck);
    transport.forEach((id,i)=>button(player,id,['previous','play','next','shuffle'][i]));
    const tips=group('tips',deck);
    tips.innerHTML='<b>L</b> Previous <b>R</b> Next';
    const browser=group('browser'),strip=group('tabs',browser),rail=group('rail',browser);
    tabs.forEach((id,i)=>{
      const b=button(strip,id,['all','heart','playlist'][i],titles[id]);
      const count=document.createElement('b');
      count.textContent=[catalog,p.musicStars,p.musicQueue][i].length;
      b.append(count);b.setAttribute('aria-pressed',String(shelves[i]===p.musicShelf));
    });
    if(!list.length){
      const empty=group('empty',rail);
      empty.innerHTML=icon(queue?'playlist':'heart');
      const hint=group('hint',empty);
      hint.textContent=queue?'Add tracks with + in All.':'Tap a heart in All to save a favorite.';
      button(empty,tracks[0][0],null,'Browse all');
    }
    const lines=list.map((song,i)=>{
      const line=group('line',rail),ids=tracks[i];
      const select=button(line,ids[0],null,song);
      const sleeve=document.createElement('i');
      sleeve.setAttribute('aria-hidden','true');
      window.paintSleeve(sleeve,{track:song,index:catalog.indexOf(song)});
      select.prepend(sleeve);
      const num=document.createElement('b');num.textContent=padNum(i+1);select.prepend(num);
      if(queue){
        button(line,ids[1],'up').setAttribute('aria-disabled',String(i===0));
        button(line,ids[2],'down').setAttribute('aria-disabled',String(i===list.length-1));
      }else button(line,ids[1],'heart').setAttribute('aria-pressed',String(p.musicStars.includes(song)));
      const added=p.musicQueue.includes(song);
      const add=button(line,ids.at(-1),queue?'remove':added?'added':'add');
      if(!queue)add.setAttribute('aria-pressed',String(added));
      return line;
    });
    function paint(){
      const on=playing(),track=Sound.nowPlaying(),toggle=keys[transport[1]];
      if(title.textContent!==track){
        title.textContent=track;
        window.paintSleeve(art,{track,index:catalog.indexOf(track)});
      }
      displayTime(Sound.sleepLeft());
      root.classList.toggle('mr-on',on);
      auto.setAttribute('aria-pressed',String(p.track==='Auto'));
      toggle.innerHTML=icon(on?'stop':'play');
      toggle.title=on?'Stop music':'Play music';
      toggle.setAttribute('aria-label',toggle.title);
      const playingLabel=track==='Bamboo Rain'&&p.bambooPiano?'Piano only':'Now playing';
      status.textContent=on?playingLabel:p.musicVolume?'Stopped':'Muted';
      const count=document.createElement('span');count.textContent='  ·  '+padNum(catalog.indexOf(track)+1)+' / '+catalog.length;
      status.append(count);
      lines.forEach((line,i)=>{
        const active=list[i]===track;
        line.classList.toggle('mr-selected',active);
        keys[tracks[i][0]].setAttribute('aria-current',String(active));
        line.querySelector('b').innerHTML=active&&on?icon('volume'):padNum(i+1);
      });
    }
    paint();
    const header=[theme,vol,sleep,keys.length-1];
    root.pad=(key,n)=>{
      if(key==='l'||key==='r'){
        Sound.play('bank');step(key==='l'?-1:1);return true;
      }
      const selected=tracks.findIndex(row=>row.includes(n));
      if(key==='x'||key==='y'){
        const song=selected>=0&&list.length?list[selected]:Sound.nowPlaying();
        if(!list.includes(song))return true;
        Sound.play('favorite');change(song,key==='x'?'star':'add');return true;
      }
      if(!['left','right','up','down'].includes(key))return false;
      const vertical=key==='up'||key==='down',dir=key==='left'||key==='up'?-1:1;
      let to;
      if(transport.includes(n)){
        const pos=transport.indexOf(n);
        if(vertical&&getComputedStyle(player).display==='grid'&&(dir>0)===(pos<2)){
          to=transport[pos+2*dir];
        }else to=vertical?(dir<0?header[0]:tabs[shelves.indexOf(p.musicShelf)]):
          pos+dir===4?tracks[Math.max(0,list.indexOf(Sound.nowPlaying()))][0]:transport[wrap(pos+dir,4)];
      }else{
        const groups=[header,tabs,...tracks],row=groups.findIndex(line=>line.includes(n));
        const group=groups[row],col=group.indexOf(n);
        if(vertical){
          const target=groups[wrap(row+dir,groups.length)];
          to=target[row===1&&dir===1?0:Math.min(col,target.length-1)];
        }else if(!col&&dir<0)to=transport[1];
        else to=group[wrap(col+dir,group.length)];
      }
      Sound.play('move');highlight(to);return true;
    };
    rail.scrollTop=scroll;
    highlight(start);
  }
  show();
}


// A single reversible action belongs to the active profile, not to imported data.
const workshopHistory=new WeakMap();
function changeTheme(parent=close){
  const limit=12,validPhoto=()=>native?typeof p.wallStamp==='string'&&/^[0-9A-Za-z_-]{1,120}$/.test(p.wallStamp):!!photo;
  const choices={...sceneryChoices,theme:Themes.names,wallpaper:Themes.wallpapers,track:Sound.tracks,
    shell:['Pearl','Graphite','Candy','Glass'],boot:Motion.boots,transition:Motion.transitions,style:Motion.launches};
  const nameOf=v=>{
    if(typeof v!=='string'||v.length>96||/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/.test(v))return '';
    const name=v.trim().replace(/\s+/g,' ').normalize('NFC');
    return Array.from(name).length<=24?name:'';
  };
  // Copy known primitives only. Custom refers to the launcher's single photo
  // slot. No URL, image data, storage path or imported object is ever copied.
  function read(value){
    if(!value||typeof value!=='object'||Array.isArray(value))return null;
    const result={};
    for(const [key,options] of Object.entries(choices)){
      // Presets created before separate display controls use the original pacing.
      const choice=value[key]===undefined && Object.prototype.hasOwnProperty.call(sceneryChoices,key)?defaults()[key]:value[key];
      if(!options.includes(choice))return null;
      result[key]=choice;
    }
    for(const key of ['animated','motion','music']){
      if(typeof value[key]!=='boolean')return null;
      result[key]=value[key];
    }
    if(!Number.isFinite(value.dim)||value.dim<0||value.dim>100)return null;
    if(typeof value.accent!=='string'||value.accent&&!/^#[0-9a-f]{6}$/i.test(value.accent))return null;
    return {...result,dim:value.dim,accent:value.accent};
  }
  const active=()=>read({...p,accent:/^#[0-9a-f]{6}$/i.test(p.accent)?p.accent:''});
  const same=(a,b)=>!!a&&!!b&&Object.keys(a).every(key=>a[key]===b[key]);
  const pack=p.workshopSets,items=[],lookup=name=>items.findIndex(x=>x.name.toLowerCase()===name.toLowerCase());
  if(pack?.version===1&&Array.isArray(pack.items)){
    for(const item of pack.items.slice(0,limit)){
      const name=nameOf(item?.name),kit=read(item?.kit);
      if(name&&kit&&lookup(name)<0)items.push({name,kit});
    }
  }
  const commit=()=>{p.workshopSets={version:1,items:items.slice()};save();};
  const mark=label=>workshopHistory.set(p,{label,items:items.slice()});
  const returnHere=()=>list();
  const copyName=(name,cb,cancel)=>field('Preset name',name,value=>{
    const text=nameOf(value);
    if(!text)return say('Enter a name with 1 to 24 characters');
    cb(text);
  },cancel,'Use up to 24 characters.');
  function confirmAction(title,label,message,accept,cancel){
    menu(title,[['Cancel',cancel],[label,accept]],cancel,0,message);
    sheet.children[0].classList.add('tw-confirm');
  }
  function write(name,kit,cancel){
    const index=lookup(name);
    function store(){
      if(index<0&&items.length>=limit){
        menu('Choose a slot',items.map((item,i)=>[item.name,()=>{
          confirmAction('Replace preset?','Replace preset','Replace “'+item.name+'” with “'+name+'”?',()=>{
            mark('Replace');items[i]={name,kit};commit();list(i);
          },store);
        },item.kit.theme]),cancel,0,'All 12 slots are in use. Choose a preset to replace.');
        return;
      }
      mark(index<0?'Save':'Replace');
      if(index<0)items.push({name,kit});else items[index]={name,kit};
      commit();list(index<0?items.length-1:index);
    }
    if(index<0)return store();
    confirmAction('Replace preset?','Replace preset','Replace “'+items[index].name+'” with '+kit.theme+' and '+(kit.music?kit.track:'music off')+'?',store,cancel);
  }
  function undo(){
    const action=workshopHistory.get(p);
    if(!action)return returnHere();
    workshopHistory.delete(p);
    if(action.kit){
      if(!same(active(),action.after))return returnHere();
      Object.assign(p,action.kit);
      if(p.wallpaper==='Custom'&&!validPhoto())p.wallpaper='Auto';
      preferences();
    }else{
      items.splice(0,items.length,...action.items);
      commit();
    }
    list();
  }
  function applyKit(kit,done=list){
    // Restore the real scene before changing preferences, so Back, quick
    // settings, swap and the Android lifecycle never commit a preview.
    close();
    const next={...kit};
    if(next.wallpaper==='Custom'&&!validPhoto())next.wallpaper='Auto';
    const old=active();
    if(old&&!same(old,next))workshopHistory.set(p,{label:'Apply',kit:old,after:next});
    Object.assign(p,next);priorScene=null;
    preferences();done();
  }
  function audition(kit,section){
    const data=heroData(),wallpaper=kit.wallpaper==='Custom'&&!validPhoto()?'Auto':kit.wallpaper;
    const scenery=liveScenery(kit.animated);
    Themes.apply(kit.theme,kit.accent,wallpaper,scenery,data.photoURL,kit.dim,p.wallCompat,kit);
    section.pairedPreview={theme:kit.theme,wallpaper,shell:kit.shell,dim:kit.dim,spin:false,scenery,
      wallPace:kit.wallPace,upperIcons:kit.upperIcons,lowerIcons:kit.lowerIcons,
      accent:document.documentElement.style.getPropertyValue('--accent').trim()};
    const hero=heroData();
    if(simulator&&paired())window.parent.showPanel?.(hero,true,p.swapped,false,p.display);
    if(native&&paired()&&!paused&&!insertion){clearTimeout(cardTimer);send('scene',hero);}
    section.onExit=()=>{section.onExit=null;section.pairedPreview=null;applyScene();draw();};
  }
  function node(tag,host,text,cls){
    const elem=document.createElement(tag);
    elem.textContent=text;elem.className=cls;host.append(elem);
    return elem;
  }
  function swatch(host,kit,large=false){
    const preview=node('div',host,'',large?'tw-art tw-banner':'tw-art');
    preview.setAttribute('aria-hidden','true');
    // Only known artwork can enter CSS. A photo uses the same local
    // image source as the launcher, never a URL supplied by the preset.
    if(kit.wallpaper==='Custom'&&validPhoto()){
      const image=node('img',preview,'','tw-photo');
      image.alt='';image.src=native?'https://appassets.androidplatform.net/cover/wallpaper?v='+p.wallStamp:photo;
      image.style.opacity=String(1-kit.dim/100);
      image.onerror=()=>{image.remove();preview.style.backgroundImage=Themes.swatch(kit.theme);};
    }else if(kit.wallpaper==='Plain')preview.style.backgroundImage='none';
    else if(kit.wallpaper==='Auto'||kit.wallpaper==='Custom'||Themes.names.includes(kit.wallpaper))
      preview.style.backgroundImage=Themes.swatch(Themes.names.includes(kit.wallpaper)?kit.wallpaper:kit.theme);
    else{
      Themes.decorate(preview,kit.wallpaper);
      preview.style.backgroundImage=preview.style.getPropertyValue('--sample');
      preview.classList.remove('tb-sample');
    }
    if(kit.accent)preview.style.setProperty('--tw-chip',kit.accent);
    else{
      Themes.decorate(preview,kit.theme);
      preview.classList.remove('tb-sample');
    }
    node('i',preview,'','tw-chip');
    return preview;
  }
  function panel(kit,subtitle){
    const section=sheet.children[0];
    section.classList.add('tw-set');
    const banner=swatch(section,kit,true);
    node('strong',banner,kit.theme,'tw-title');
    node('span',banner,subtitle,'tw-subtitle');
    section.querySelector('h2').after(banner);
    return section;
  }
  const music=kit=>kit.music?(kit.track==='Auto'?'Auto soundtrack':kit.track):'Music off';
  const paper=kit=>kit.wallpaper==='Custom'?(validPhoto()?'Shared photo':'Photo missing'):kit.wallpaper;
  const summary=kit=>[music(kit),kit.shell,paper(kit)==='Auto'?'':paper(kit)].filter(Boolean).join(' · ');
  function view(index){
    const item=items[index],{name,kit}=item,backToList=()=>list(index),again=()=>view(index);
    const missing=kit.wallpaper==='Custom'&&!validPhoto();
    const rows=[
      [missing?'Apply with auto wallpaper':'Apply preset',()=>applyKit(kit),same(kit,active())?'Current':'A'],
      ['Use and customize',()=>applyKit(kit,editor)],
      ['Rename',()=>copyName(name,text=>{
        const match=lookup(text);
        if(match>=0&&match!==index)return say('A preset already has that name');
        mark('Rename');items[index]={name:text,kit};commit();list(index);
      },again)],
      ['Replace with current',()=>write(name,active(),again)],
      ['Remove preset',()=>confirmAction('Remove preset?','Remove preset','Remove “'+name+'” from saved themes? Your current appearance will stay the same.',()=>{
        mark('Remove');items.splice(index,1);commit();list(Math.min(index,items.length-1));
      },again)]
    ];
    menu(name,rows,backToList,0,[kit.boot,kit.transition,kit.style,kit.accent||'Theme accent',
      kit.wallpaper==='Custom'?'Uses the current photo slot.':''].filter(Boolean).join(' · '));
    const section=panel(kit,summary(kit));
    section.classList.add('tw-detail');
    node('small',section.querySelector('h2'),'Preview','tw-count');
    audition(kit,section);
  }
  // Only saved themes have a temporary audition. Ordinary choices write the
  // current profile immediately, and Back leaves committed changes intact.
  function editor(row=0){
    const kit=active();
    if(!kit){parent();return say('Check your theme settings');}
    function update(key,value,i){
      if(p[key]!==value){
        priorScene=null;
        p[key]=value;
        preferences();
      }
      editor(i);
    }
    function chooseKit(key,label){
      return [label,i=>{
        const values=choices[key];
        menu(label,values.map(value=>[value,()=>{
          if(key==='wallpaper'&&value==='Custom'&&!validPhoto())return say('Choose a photo in Appearance first');
          update(key,value,i);
        },kit[key]===value?'Selected':'']),()=>editor(i),values.indexOf(kit[key]));
      },key==='wallpaper'?paper(kit):kit[key]];
    }
    const flip=(key,label)=>[label,i=>update(key,!kit[key],i),kit[key]?'On':'Off'];
    const rows=[
      chooseKit('theme','Theme'),chooseKit('wallpaper','Wallpaper'),
      ['Accent color',i=>field('Hex color',kit.accent,value=>{
        if(value&&!/^#[0-9a-f]{6}$/i.test(value))return say('Use # followed by six hex digits');
        update('accent',value,i);
      },()=>editor(i),'Leave blank to follow the theme.'),kit.accent||'Automatic'],
      chooseKit('shell','Cartridge shell'),chooseKit('track','Soundtrack'),flip('music','Background music'),
      chooseKit('boot','Boot animation'),chooseKit('transition','Folder transitions'),chooseKit('style','Launch sequence'),
      flip('motion','Folder & cartridge motion'),flip('animated','Animated scenery'),
      chooseKit('wallPace','Scenery speed'),chooseKit('upperIcons','Upper icons'),chooseKit('lowerIcons','Lower icons')
    ];
    if(kit.wallpaper==='Custom')rows.push(['Photo dimming',i=>{
      const levels=Array.from({length:21},(_,n)=>n*5);
      menu('Photo dimming',levels.map(v=>[v+'%',()=>update('dim',v,i),v===kit.dim?'Selected':'']),
        ()=>editor(i),Math.round(kit.dim/5));
    },kit.dim+'%']);
    rows.push(['Saved themes',()=>list(),String(items.length)]);
    menu('Change theme',rows,parent,Math.min(row,rows.length-1));
    const section=panel(kit,summary(kit));
    section.classList.add('tw-editor');
    if(row)highlight(focus);else section.scrollTop=0;
  }
  function list(index=-1){
    const kit=active(),action=workshopHistory.get(p);
    if(!kit){parent();return say('Check your theme settings');}
    const rows=[
      ['Keep a copy',()=>copyName('',name=>write(name,kit,returnHere),returnHere)]
    ];
    if(action&&(!action.kit||same(kit,action.after)))rows.push(['Undo '+action.label.toLowerCase(),undo,action.kit?.theme||'']);
    const start=rows.length;
    for(const [i,item] of items.entries())rows.push([item.name,()=>view(i),item.kit.theme+' · '+music(item.kit)]);
    menu('Saved themes',rows,()=>editor(Infinity),index>=0?start+index:0);
    const section=panel(kit,summary(kit));
    section.classList.add('tw-library');
    node('small',section.querySelector('h2'),items.length+' / '+limit,'tw-count');
    for(const [i,item] of items.entries()){
      const b=buttons[start+i];
      b.classList.remove('tb-sample');b.classList.add('tw-saved');
      b.prepend(swatch(b,item.kit));
      if(same(item.kit,kit))node('b',b,'✓','tw-used').setAttribute('aria-label','Current');
    }
    if(index>=0)highlight(start+index);else section.scrollTop=0;
  }
  editor();
}


// Read the existing counter snapshot. The journal never starts a clock or logs an event.
function playJournal(parent=close){
  const blocked=()=>docked||tv();
  const states=['Unmarked','Up next','Playing','On hold','Finished'];
  const filters=['All titles',...states,'With notes'];
  const palette=['#00ab91','#538be2','#ed9161','#a080df','#d5618d','#899aaa'];
  const positive=n=>Number.isSafeInteger(n)&&n>0?n:0;
  const tidy=s=>typeof s==='string'?Array.from(s.replace(/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/g,' ').trim()).slice(0,240).join(''):'';
  const profile=p;
  const library=new Map([...roms,...apps].map(g=>[g.id,g]));
  const entries=new Map();
  for(const [id,item] of Object.entries(p.journalEntries)){
    if(!id||!item||typeof item!=='object'||Array.isArray(item))continue;
    const state=states.includes(item.state)?item.state:states[0],note=tidy(item.note);
    if(note||state!==states[0])entries.set(id,{state,note});
  }
  const info=id=>entries.get(id)||{state:states[0],note:''};
  const ids=new Set([...Object.keys(p.plays),...Object.keys(p.playtime),...entries.keys(),...library.keys()]);
  const all=new Map(),played=[],systems=new Map();
  let time=0,runs=0;
  for(const id of ids){
    if(!id)continue;
    const game=library.get(id),sec=positive(p.playtime[id]),plays=positive(p.plays[id]);
    const row={id,game,sec,plays,title:tidy(game?.title)||'Unavailable title',system:game?(tidy(game.system)||'Unknown'):'Unavailable'};
    if(sec||plays){
      played.push(row);time+=sec;runs+=plays;
      if(!systems.has(row.system))systems.set(row.system,{title:row.system,sec:0,plays:0,list:[]});
      const system=systems.get(row.system);
      system.sec+=sec;system.plays+=plays;system.list.push(row);
    }
    if(game||sec||plays||entries.has(id))all.set(id,row);
  }
  const duration=sec=>sec?Social.format(sec):'—';
  const recent=p.recent.map(id=>all.get(id)).filter(Boolean);
  const rank=(a,b)=>b.sec-a.sec||b.plays-a.plays||a.title.localeCompare(b.title);
  const platforms=[...systems.values()].sort(rank);
  const metric=time?'sec':'plays',total=time||runs;
  const currentGame=all.get(current()?.id);
  const notes=()=>[...entries.values()].filter(item=>item.note).length;
  const activeFilter=()=>filters.includes(p.journalFilter)?p.journalFilter:filters[0];
  function node(tag,cls,text){
    const el=document.createElement(tag);el.className='pj18-'+cls;
    if(text!==undefined)el.textContent=text;
    return el;
  }
  function protect(){
    // The keyboard needs the same physical-dock guard as the journal, even in forced handheld layout.
    sheet.children[0].classList.add('pj18');
    refreshDisplay=()=>playJournal(parent);
  }
  function show(title,rows,back,i=0,description=''){
    menu(title,rows,back,Math.min(i,rows.length),description);
    protect();
    const section=sheet.children[0];section.classList.add('pj18-paper');
    return section;
  }
  function paint(section,part='list'){
    section.dataset.journal=part;
    section.scrollTop=0;highlight(focus);
  }
  function totals(section,showSystems){
    const card=node('aside','card');
    card.append(node('strong','eyebrow',showSystems?'Lifetime totals':'Totals only'));
    const ring=node('div','ring');
    if(showSystems&&total){
      let start=0;
      const arcs=platforms.slice(0,5).map((s,i)=>{
        const end=start+100*s[metric]/total;
        const arc=palette[i]+' '+start+'% '+end+'%';start=end;
        return arc;
      });
      if(platforms.length>5)arcs.push(palette[5]+' '+start+'% 100%');
      ring.style.background='conic-gradient('+arcs.join(',')+')';
    }
    const center=node('div','center');
    center.append(node('b','number',time?duration(time):String(runs)),node('small','label',time?'Est. play time':'Launches'));
    ring.append(center);card.append(ring);
    const stats=node('div','totals');
    for(const [n,label] of [[played.length,'Played'],[runs,'Launches']]){
      const stat=node('div','stat');stat.append(node('b','',String(n)),node('small','',label));stats.append(stat);
    }
    card.append(stats);
    if(showSystems&&total){
      for(const [i,system] of platforms.slice(0,3).entries()){
        const line=node('div','legend');
        const key=node('i','dot');key.style.backgroundColor=palette[i];
        line.append(key,node('span','system',system.title),node('b','',time?duration(system.sec):String(system.plays)));
        card.append(line);
      }
    }else if(showSystems)card.append(node('small','welcome','Open a title from Cartigan to start your journal.'));
    section.append(card);
    section.style.setProperty('--pj18-rows',String(section.children.length-1));
    paint(section,'book');
  }
  function cover(){
    const external=blocked();
    const section=show('Play journal',external?[
      ['Show totals only',()=>{
        const page=show('Play journal',[],cover,0,'No titles, platforms or notes are shown.');
        totals(page,false);
      }]
    ]:[['Open journal',()=>home()]],parent,0,external?
      'Your journal is hidden in TV layout and while docked. Switch to the undocked handheld to view titles and notes.':
      'Your journal is hidden. Open it to see your titles and notes.');
    paint(section,'cover');
  }
  function home(i=0){
    if(blocked())return cover();
    const actions=[];
    if(currentGame)actions.push(['Selected game',n=>detail(currentGame,()=>home(n)),currentGame.title]);
    actions.push(
      ['Recent games',n=>list('Recent games',recent,()=>home(n),'recent'),recent[0]?.title||'None yet'],
      ['Most played',n=>list('Most played',played,()=>home(n),'rank'),String(played.length)],
      ['Platforms',n=>byPlatform(()=>home(n)),String(platforms.length)],
      ['Progress',n=>list('Progress',[...all.values()],()=>home(n),'progress'),activeFilter()],
      ['Privacy & data',n=>privacy(()=>home(n)),p.journalPrivate?'Ask first':'Local']
    );
    const page=show('Play journal',actions,parent,i);
    totals(page,true);
  }
  function privacy(back,i=0){
    const page=show('Privacy & data',[
      ['Ask before opening',()=>{p.journalPrivate=!p.journalPrivate;save();draw();privacy(back);},p.journalPrivate?'On':'Off'],
      ['Hide journal now',cover],
      ['Clear all notes',()=>{
        const check=show('Clear all notes?',[
          ['Clear notes',()=>{
            for(const [id,item] of entries){
              if(item.state===states[0])entries.delete(id);else item.note='';
            }
            persist();privacy(back,2);
          }]
        ],()=>privacy(back,2),1,'Remove notes from this profile. Progress and play history stay intact.');
        paint(check);
      },String(notes())]
    ],back,i,'The journal uses existing launch counts and estimated time away from Cartigan, which can include other apps. Notes and progress stay in your profile, including on SD. The opening prompt is not a password.');
    paint(page);
  }
  function byPlatform(back,page=0,index=0){
    const rows=platforms.slice(page*8,page*8+8);
    const items=rows.map(s=>[s.title,n=>list(s.title,s.list,()=>byPlatform(back,page,n),'rank'),
      (s.sec?duration(s.sec)+' · ':'')+s.plays+(s.plays===1?' launch':' launches')]);
    const shift=d=>byPlatform(back,page+d);
    paging(items,page,platforms.length,shift);
    const view=show('Platforms',items,back,index,!total?'Launch a title to see its platform here.':
      (time?'Share of estimated play time':'Share of launches')+' · '+platforms.length+' platforms');
    rows.forEach((s,i)=>{
      const meter=node('i','meter'),bar=node('i','bar');
      meter.setAttribute('aria-hidden','true');bar.style.width=100*s[metric]/total+'%';
      bar.style.backgroundColor=palette[Math.min(page*8+i,5)];
      meter.append(bar);buttons[i].append(meter);buttons[i].classList.add('pj18-chart');
    });
    paint(view);
  }
  function paging(rows,page,length,shift){
    if(page>0)rows.push(['Previous page',()=>shift(-1)]);
    if((page+1)*8<length)rows.push(['Next page',()=>shift(1)]);
  }
  function list(title,source,back,mode,page=0,index=0,search='',sortPlays=!time){
    const progress=mode==='progress',ranked=mode==='rank';
    const filter=activeFilter(),needle=search.toLowerCase();
    const rows=source.filter(row=>{
      if(progress){
        const item=info(row.id);
        if(filter==='With notes'?!item.note:filter!=='All titles'&&item.state!==filter)return false;
        if(needle&&!(row.title+' '+row.system).toLowerCase().includes(needle))return false;
      }
      return true;
    });
    if(ranked)rows.sort(sortPlays?(a,b)=>b.plays-a.plays||rank(a,b):rank);
    if(progress)rows.sort((a,b)=>a.title.localeCompare(b.title));
    page=Math.min(page,Math.max(0,Math.ceil(rows.length/8)-1));
    const items=[];
    const again=(n=0)=>list(title,source,back,mode,page,n,search,sortPlays);
    if(progress){
      items.push(['Filter',()=>{
        const choice=show('Filter progress',filters.map(label=>[label,()=>{
          p.journalFilter=label;save();list(title,source,back,mode,0,0,search);
        },label===filter?'Selected':'']),()=>again(),filters.indexOf(filter));
        paint(choice);
      },filter],[search?'Clear search':'Search titles',()=>{
        if(search)return list(title,source,back,mode,0,1);
        field('Search titles','',v=>list(title,source,back,mode,0,1,tidy(v)),()=>again(1),'Search by title or platform.');
        protect();
      },search]);
    }
    if(ranked&&rows.length)items.push(['Sort by',()=>list(title,source,back,mode,0,0,'',!sortPlays),sortPlays?'Launches':'Play time']);
    const start=items.length;
    const visible=rows.slice(page*8,page*8+8);
    for(const row of visible){
      const meta=info(row.id);
      const hint=progress?meta.state+(meta.note?' •':''):ranked?(sortPlays?String(row.plays):duration(row.sec)):row.system;
      items.push([row.title,n=>detail(row,()=>again(Math.min(n,start+Math.max(0,rows.length-1)))),hint]);
    }
    const shift=d=>list(title,source,back,mode,page+d,start,search,sortPlays);
    paging(items,page,rows.length,shift);
    const empty=progress?(source.length?'No matching games. Change the filter or search.':'Add games to your library to start tracking progress.'):
      mode==='recent'?'No recent titles. Open a game from your library to add it here.':'No recorded launches or play time yet.';
    const view=show(title,items,back,index,!rows.length?empty:
      (page*8+1)+'–'+(page*8+visible.length)+' of '+rows.length+(mode==='recent'?' · Latest first':progress?' · • Has a note':''));
    visible.forEach((row,i)=>{
      if(mode!=='recent')buttons[start+i].children[0].append(node('span','sub',row.system));
    });
    view.pad=key=>{
      if((key==='l'&&page>0)||(key==='r'&&(page+1)*8<rows.length)){
        Sound.play('page');shift(key==='l'?-1:1);return true;
      }
      return false;
    };
    paint(view);
  }
  function persist(){
    p.journalEntries=Object.fromEntries(entries);
    save();Sound.play('stamp');
  }
  function detail(row,back,index=0){
    if(blocked())return cover();
    const meta=info(row.id);
    const update=(state,note,n)=>{
      if(blocked()||profile!==p)return;
      if(state===states[0]&&!note)entries.delete(row.id);else entries.set(row.id,{state,note});
      persist();detail(row,back,n);
    };
    const rows=[];
    if(row.game)rows.push([row.plays||row.sec||p.recent.includes(row.id)?'Play again':'Play',()=>{
      if(blocked())return cover();
      const game=roms.find(g=>g.id===row.id)||apps.find(g=>g.id===row.id);
      if(!game||profile!==p)return say('Library changed. Open the journal again.');
      close();launch(game);
    },row.system]);
    rows.push(['Set progress',n=>{
      const chooser=show('Set progress',states.map(label=>[label,()=>update(label,meta.note,n),label===meta.state?'Selected':'']),
        ()=>detail(row,back,n),states.indexOf(meta.state),row.title);
      paint(chooser);
    },meta.state],[meta.note?'Edit note':'Add note',n=>{
      field('Journal note',meta.note,v=>update(meta.state,tidy(v),n),()=>detail(row,back,n),
        'Saved in this profile. Apply an empty note to remove it.');
      protect();
    }]);
    const page=show(row.title,rows,back,index,row.system+' · '+row.plays+(row.plays===1?' launch':' launches')+
      (row.sec?' · '+duration(row.sec)+' estimated':' · No time recorded'));
    if(meta.note){
      const text=node('div','note',meta.note);
      page.querySelector('p').after(text);
    }
    paint(page,'entry');
  }
  Sound.play('journal');
  if(blocked()||p.journalPrivate)cover();else home();
}


// Separate reading profiles follow the launcher layout, including auto docking.
function display19Read(which=tv()?'tv':'hand'){
  const data=p.displayReading?.[which];
  const choice=(field,last=1)=>{
    const value=data?.[field];
    return Number.isInteger(value)&&value>=0&&value<=last?value:0;
  };
  return {size:choice('size',2),ring:choice('ring',2),strip:choice('strip'),
    ends:choice('ends'),still:choice('still')};
}
function display19Sync(){
  const {size,ring,strip,still}=display19Read(),d=document.documentElement.dataset;
  const states={readScale:size,readRing:ring,readStrip:strip,readStill:still};
  for(const [key,value] of Object.entries(states)){
    if(value===0){if(d[key]!==undefined)delete d[key];}
    else if(d[key]!==String(value))d[key]=String(value);
  }
}
function display19Limit(key,i,n,shelf){
  if(!display19Read().ends||moving||n<2)return false;
  const plus=['right','down','next'].includes(key);
  const stride=carousel()?(key==='prev'||key==='next'?5:1):
    shelf&&['up','down'].includes(key)?5:1;
  if(stride>1)return plus?i+stride>=n:i<stride;
  return plus?i===n-1:i===0;
}
function displayStudio(parent=close){
  let target=tv()?'tv':'hand';
  const options=[
    ['Text size','size',['Standard','Large','Extra large'],'Enlarge menu text, the selected title and the reading strip.'],
    ['Focus outline','ring',['Theme','Amber','Ice'],'Follow a double outline against light and dark artwork.'],
    ['Title strip','strip',['Off','On'],'Keep the selected title on a solid bar below your library.'],
    ['Library ends','ends',['Wrap','Stop'],'Stop at the ends of your library. Menus still wrap.'],
    ['Reduce motion','still',['Off','On'],'Skip automatic openings, transitions, spins and animated launches.']
  ];
  const captions=['Switch between two independent profiles. Changes save automatically.',
    ...options.map(row=>row[3]),'Apply large text, an amber outline and a title strip. Navigation and motion stay as set.',
    'Restore only this display profile. Your layout and theme stay as set.','Return to the previous menu.'];
  function write(values){
    p.displayReading={hand:display19Read('hand'),tv:display19Read('tv'),[target]:values};
    save();draw();
  }
  function change(i,step){
    const values=display19Read(target);
    if(i===0)target=target==='tv'?'hand':'tv';
    else if(i<=options.length){
      const [,key,list]=options[i-1];
      values[key]=wrap(values[key]+step,list.length);
      write(values);
    }else if(i===6)write({...values,size:1,ring:1,strip:1});
    else if(i===7)write({});
    paint(i);
  }
  const action=i=>change(i,1);
  menu('Display studio',[
    ['Edit profile',action,'Handheld'],
    ...options.map(([name,,labels])=>[name,action,labels[0]]),
    ['Reading preset',action,'Apply'],['Restore defaults',action,'Reset']
  ],parent);
  const panel=sheet.children[0];
  panel.classList.add('d19');
  const preview=document.createElement('div');
  preview.className='d19-preview';
  preview.innerHTML=`<div class="d19-art" aria-hidden="true">
    <svg viewBox="0 0 440 105" preserveAspectRatio="xMidYMid slice" width="100%" height="100%">
      <circle cx="355" cy="44" r="29" fill="#ffe5a0"/>
      <path fill="#489e9a" d="M0 55L93 9 218 81 300 55 418 28 440 66V105H0Z"/>
      <path fill="#135960" d="M0 82Q77 29 217 89T440 52V105H0Z"/>
      <path fill="#0f414e" d="M0 92L29 50 42 80 63 41 90 89Q310 125 419 64L440 90V106H0Z"/>
    </svg><strong>Alpine Rush</strong></div>
    <div class="d19-hint" role="status" aria-live="polite" aria-atomic="true"></div>`;
  panel.querySelector('h2').after(preview);
  const hint=preview.lastElementChild;
  function paint(i){
    const values=display19Read(target);
    const layout=target==='tv'?'TV':'Handheld';
    const texts=[layout,...options.map(([,key,labels])=>labels[values[key]])];
    texts.forEach((text,index)=>{
      const small=buttons[index].querySelector('small');
      if(small.textContent!==text)small.textContent=text;
    });
    preview.dataset.size=String(values.size);
    preview.dataset.ring=String(values.ring);
    preview.dataset.strip=String(values.strip);
    const editing=target===(tv()?'tv':'hand')?'':' preview';
    hint.textContent=layout+editing+' · '+captions[i];
    if(i===6||i===7)hint.textContent=layout+' · '+(i===6?'Reading preset applied.':'Display defaults restored.');
    highlight(i);
  }
  panel.pad=(key,i)=>{
    if(i>options.length||!['left','right'].includes(key))return false;
    change(i,key==='left'?-1:1);Sound.play('move');return true;
  };
  panel.addEventListener('focusin',event=>{
    const idx=buttons.indexOf(event.target);
    if(idx>=0)hint.textContent=(target==='tv'?'TV':'Handheld')+' · '+captions[idx];
  });
  paint(0);
}


function playLater(parent){
  PlayLater({...gameTools('Play later',parent),save,redraw:()=>rebuild()});
}
const toolActions={
  browser:()=>native ? send('browser') : say('Browser opens on your Thor in the Android app.'),
  keyboard:()=>keyboardOptions(),
  search: searchLibrary,
  find: gameFinder,
  shelf: smartShelves,
  desk: gameDesk,
  music: musicRoom,
  journal: playJournal,
  pad: controllerLab,
  home: homeStyle,
  theme: changeTheme,
  display: displayStudio,
  picker: back=>PlayPicker(gameTools('Play picker',back)),
  later: playLater,
  check: checkLibrary,
  layouts: layoutSlots,
  grid: back=>layoutMenu(tv(),0,back),
  scene: sceneStudio,
  widgets: back=>widgets(0,back),
  emulators: back=>routes.all(back),
  tuner: back=>Tuner.open({p,menu,save,back,say})
};

function hubTargets(){
  const targets=[],seen=new Set();
  const add=(t,category)=>{if(t?.id&&!seen.has(t.id)){targets.push([t,category]);seen.add(t.id);}};
  add(current(),'Selected');
  for(const t of pinned)add(t,'Pinned');
  for(const t of groups.find(g=>g.key==='recent')?.titles.slice(0,6)||[])add(t,'Recent');
  for(const t of groups.find(g=>g.key==='favorites')?.titles.slice(0,4)||[])add(t,'Favorite');
  return targets;
}
// Restoring one page never changes the other page's layout.
function consoleHub(parent=close,start=1,bank=0,selectedId){
  const orderKey=bank?'hubExtras':'hubTiles';
  const savedOrder=()=>Deck.order(bank,p[orderKey]);
  let order=savedOrder();
  let targets=hubTargets(),edit=false,hold=0;
  let cursor=Math.max(0,targets.findIndex(([t])=>t.id===selectedId));
  function refresh(index){
    const id=targets[cursor]?.[0].id;
    targets=hubTargets();
    cursor=Math.max(0,targets.findIndex(([t])=>t.id===id));
    render(index);
  }
  const end=()=>{if(edit){edit=false;const pos=hold||1;hold=0;render(pos);}else parent();};
  const step=(by,i)=>{if(targets.length>1){cursor=wrap(cursor+by,targets.length);render(i);}};
  function render(index){
    const [game,source]=targets[cursor]||[];
    const goGame=()=>{
      if(game){
        const t=roms.find(t=>t.id===game.id)||apps.find(t=>t.id===game.id);
        if(!t){say('Library changed. Reopen Console hub.');return;}
        close();launch(t);
      }else if(roms.length){close();go(groups.findIndex(g=>g.key==='all'));}
      else library();
    };
    function tile(i){
      if(!edit)return toolActions[order[i-1]](()=>refresh(i));
      if(!hold){hold=i;render(i);return;}
      [order[hold-1],order[i-1]]=[order[i-1],order[hold-1]];
      hold=0;render(i);
    }
    const restore=()=>{order=Deck.order(bank,[]);hold=0;render(1);};
    const arrange=()=>{
      edit=!edit;hold=0;
      if(!edit){p[orderKey]=order.slice();save();}
      render(1);
    };
    const undo=()=>{order=savedOrder();end();};
    const advance=targets.length>1;
    const rows=[
      edit?[hold?'Choose a destination':'Pick a tile',()=>highlight(hold||1),hold?Deck.get(order[hold-1]).label:'Swap positions']:
        [game?.title||(roms.length?'All games':'Add games'),goGame,game?source+' · '+(cursor+1)+'/'+targets.length:roms.length+' games'],
      ...order.map(id=>[Deck.get(id).label,tile]),
      edit?['Reset',restore]:advance?['Next game',i=>step(1,i)]:['Library',library],
      [edit?'Save':'Arrange',arrange]
    ];
    const page=menu(edit?'Arrange hub':'Console hub',rows,edit?undo:parent,index);
    page.classList.add('deck20');
    page.libraryChanged=()=>refresh(focus);
    const mark=document.createElement('img');mark.alt='';mark.src='brand.webp';page.querySelector('h2').prepend(mark);
    const flip=()=>{
      if(edit||page!==sheet.children[0])return;
      Sound.play('move');
      consoleHub(parent,focus,1-bank,game?.id);
    };
    if(!edit){
      Deck.switcher(page.querySelector('h2'),bank,flip);
      if(game)previewGame(game);
    }
    page.dataset.edit=String(edit);
    const lead=buttons[0];lead.classList.add('deck-lead');
    const art=document.createElement('img');
    art.alt='';
    const url=game?.art;
    art.src=!edit&&typeof url==='string'&&/^(blob:|data:image\/|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(url)?url:'brand.webp';
    if(edit||!url)art.classList.add('deck-logo');
    art.onerror=()=>{art.onerror=null;art.classList.add('deck-logo');art.src='brand.webp';};
    lead.prepend(art);
    if(game&&!edit)lead.setAttribute('aria-label','Launch '+game.title+' · '+source);
    if(edit)buttons[12].querySelector('span').textContent='Cancel';
    for(let i=1;i<=9;i++){
      const b=buttons[i],id=order[i-1];
      b.dataset.tool=id;
      Deck.mark(b,id);
      if(edit)b.setAttribute('aria-pressed',String(hold===i));
    }
    page.pad=(key,i)=>{
      if(key==='y'&&!edit){flip();return true;}
      if(key==='start'&&edit){arrange();return true;}
      if(key==='x'&&i>0&&i<10){
        if(!edit)edit=true;
        tile(i);return true;
      }
      if(!edit&&['l','r'].includes(key)){step(key==='r'?1:-1,i);return true;}
      if(!['left','right','up','down'].includes(key))return false;
      if(!edit&&!i&&(key==='left'||key==='right')&&advance){step(key==='right'?1:-1,i);return true;}
      let to;
      if(key==='left'||key==='right'){
        const by=key==='left'?-1:1;
        to=i===0?(by===1?1:3):i-wrap(i-1,3)+wrap(i-1+by,3);
      }else if(!i)to=key==='down'?2:11;
      else if(key==='up')to=i<=3?0:i-3;
      else to=i>9?0:i+3;
      Sound.play('move');highlight(to);return true;
    };
    highlight(index);
  }
  render(start);
}


function previewGame(game){
  previewScene(game?{id:'',hubKey:'',title:game.title,system:game.system,
    art:game.art||'',arts:[],folder:false}:null);
}
function gameTools(title,back=()=>settings(title)){
  return {
    profile:p,games:()=>roms,apps:()=>apps,menu,highlight,say,
    back,
    preview:previewGame,
    play:t=>{close();launch(t);}
  };
}
function checkLibrary(parent){
  LibraryCheck({...gameTools('Library check',parent),failures:native?failedCovers:null,reveal:t=>{
    const all=groups.findIndex(g=>g.key==='all');
    if(all<0||!roms.includes(t))return say('Library changed. Check again.');
    close();go(all,t.id);
  }});
}
function layoutSlots(back=()=>settings('Layout slots')){
  LayoutSlots({profile:p,menu,highlight,field,say,save,
    back,
    redraw:()=>{apply();rebuild();}
  });
}
// Only show launch actions for Android packages found in the current app list.
let peanutBuilds=[];
const peanutFiles=new Map();
// Keep exported links with their owning app. Dynamic shortcuts also belong
// solely to the build that published them. File hints are a last resort.
function peanutMatch(id){
  if(!id)return {hint:id===null?'No base ID':'Pair by ID',builds:[]};
  const linked=p.peanutLinks[id];
  const compatible=peanutBuilds.filter(app=>app.peanuts===true);
  const recent=compatible.filter(app=>Array.isArray(app.peanutRecent)&&app.peanutRecent.includes(id));
  const file=peanutFiles.get(id);
  if(!linked&&!recent.length&&!file)
    return {hint:file===null?'Multiple files':'No match',builds:[]};
  const entry=linked||recent.length?null:file;
  const route=routes.resolve(entry||{system:'Peanuts Native'});
  const preferred=route.pkg.split('/')[0];
  const candidates=!linked&&recent.length?recent:compatible;
  const builds=linked?.pkg?candidates.filter(app=>app.id===linked.pkg):
    candidates.slice().sort((a,b)=>Number(b.id===preferred)-Number(a.id===preferred));
  const source=linked?'Home link':entry?'Filename match · '+entry.path.split('/').pop():'Recent shortcut';
  return {hint:builds.length?(entry?'File match':'Linked'):'Check build',builds,entry,source};
}
function matchedSwitchId(t){
  const id=Routes.switchId(t);
  return id===''?p.switchPairs[t.id]||'':id;
}
function switchPeanuts(t){
  const id=matchedSwitchId(t),match=peanutMatch(id);
  const rows=match.builds.map(app=>['Play via '+peanutBuildLabel(app.id),()=>{
    // Recheck the game, hint and selected build after cartridge insertion.
    const valid=()=>{
      const key=matchedSwitchId(current()),next=peanutMatch(key);
      if(key===id&&next.source===match.source&&next.builds.some(b=>b.id===app.id)&&
        (match.entry?sameTitleTarget(match.entry,next.entry):!next.entry))return true;
      say('Peanuts link changed. Select the game again.');
      return false;
    };
    close();
    launch(t,null,valid,{pkg:app.id,titleId:id,entry:match.entry});
  },'Once']);
  rows.push(['Use Switch emulator',()=>{close();launch(t);},routes.label(t)]);
  if(Routes.switchId(t)===''){
    const owner=p;
    if(id)rows.push(['Unpair this game',()=>{
      delete p.switchPairs[t.id];save();switchPeanuts(t);
    },id]);
    else rows.push(['Pair by title ID',()=>{
      const editor=field('Pair by title ID','',value=>{
        if(sheet.children[0]!==editor||owner!==p||!sameTitleTarget(t,current())||Routes.switchId(current())!=='')
          return say('Library changed. Select the game again.');
        const key=peanutId(value);
        if(!/^01[A-F0-9]{11}000$/.test(key)||!peanutMatch(key).source)
          return say('No matching Peanuts entry. Check the 16-character base game ID.');
        p.switchPairs[t.id]=key;save();switchPeanuts(current());
      },()=>switchPeanuts(t),'Enter the title ID from this game’s Peanuts shortcut.','hex');
    }]);
  }
  rows.push(['Refresh apps',()=>send('apps')],['Peanuts setup',peanutSetup]);
  const tip=match.source?match.source+' · '+id+' · '+(match.builds.length?
    'Peanuts checks readiness. Your Switch default stays the same.':'Refresh apps or check the selected build.'):
    match.hint==='Multiple files'?'Several exports share this ID. Import the Frontend folder to identify the owning app.':
    id===null?'Use a base game in .nsp or .xci format with a single title ID.':
    id?'No export for '+id+'. Scan your prepared games or import the Peanuts Frontend folder.':
    'Pair this game with an existing Peanuts entry using the ID from its filename.';
  titleMenu(t,switchPeanuts,'Peanuts Native',rows,details,0,tip);
}
// Peanuts Home links have no document URI. Keep them out of the scanned library.
function updatePeanutFolder(){
  save();
  rebuild();
}
function peanutId(value){
  const id=typeof value==='string'?value.trim():'';
  return /^[a-fA-F0-9]{16}$/.test(id)?id.toUpperCase():'';
}
function peanutLink(value,pkg=''){
  const name=typeof value==='string'?value.trim():'';
  if(!name||name.length>80||/[\x00-\x1f]/.test(name))return null;
  if(typeof pkg!=='string'||!Routes.peanutFamily(pkg)||!/^[\w.]+$/.test(pkg))pkg='';
  return {name,pkg};
}
// Import once. The token belongs to this menu and this player, even if the
// folder picker returns after a profile switch or a second import attempt.
const peanutImportLimit=512;
let importSerial=0;
function importPeanutFolder(includeFrontend=false){
  // menu callbacks receive a row index. Only true opts into a combined scan.
  includeFrontend=includeFrontend===true;
  const owner=p,token=Date.now()+'-'+(++importSerial);
  const page=menu('Frontend folder',[],peanutsNative,0,
    'Reading Peanuts shortcuts. Your ROM folder stays the same.');
  page.onExit=()=>send('cancelPeanutFolder',{value:token});
  page.folderReady=result=>{
    if(result?.token!==token||owner!==p||sheet.children[0]!==page||!page.isConnected)return;
    page.onExit=null;
    if(result.status==='cancel')return peanutsNative();
    const retry=message=>menu('Frontend folder',[['Choose folder',importPeanutFolder]],peanutsNative,0,message);
    if(result.status!=='ok'||!Array.isArray(result.entries))
      return retry('Could not read the folder. Choose the Peanuts Frontend folder and allow read access.');
    const imported=new Map();
    let added=0,kept=0,skipped=Number(result.skipped)||0;
    for(const item of result.entries.slice(0,peanutImportLimit)){
      const id=peanutId(item?.id),link=peanutLink(item?.name,item?.pkg);
      if(!id||!link?.pkg){skipped++;continue;}
      if(item.buildConflict===true){skipped++;continue;}
      if(p.peanutLinks[id]){
        // Do not infer a replacement from conflicting exports of the same ID.
        imported.set(id,imported.has(id)&&imported.get(id)!==link.pkg?'':link.pkg);
        kept++;
        continue;
      }
      p.peanutLinks[id]=link;
      added++;
    }
    if(added)updatePeanutFolder();
    peanutImportResults(result,added,kept,skipped,imported);
  };
  send('peanutFolder',{value:token,includeFrontend});
}
function peanutImportResults(result,added,kept,skipped,imported){
  const rows=[];
  const found=added+kept;
  let message=added+' added · '+kept+' already linked'+(skipped?' · '+skipped+' skipped':'')+'.';
  if(result.nested&&found)message+=' Found a Frontend subfolder.';
  if(result.moreFrontend===true){
    message+=' More exports may be in Frontend. Select the same parent again to check both levels.';
    const owner=p;
    rows.push(['Include Frontend subfolder',()=>{
      if(p===owner&&sheet.children[0]===resultPage)importPeanutFolder(true);
    },'Choose parent']);
  }
  if(result.entries.some(item=>item?.buildConflict===true))
    message+=' Conflicting build exports skipped. Choose a folder from one build.';
  if(result.duplicates)message+=' Duplicate IDs ('+result.duplicates+').';
  if(result.unreadable)message+=' Unreadable files or folders ('+result.unreadable+'). Allow read access and retry.';
  if(result.invalid)message+=' Invalid shortcuts ('+result.invalid+'). Export fresh copies from Peanuts.';
  // Unread rows may contain a conflicting package for the same title ID.
  const partial=result.limited||result.entries.length>peanutImportLimit;
  if(partial)message+=' Import limit reached. Choose a smaller folder before repairing exported links.';
  if(found)rows.push(['View linked games',()=>Object.keys(p.peanutLinks).length>6?peanutShelf():peanutsNative()]);
  if(result.prepared||result.switchFiles){
    if(result.prepared)message+=' Scan '+result.prepared+' .nup '+(result.prepared===1?'file':'files')+' in Game library.';
    if(result.switchFiles)message+=' Switch files found ('+result.switchFiles+') use a separate emulator.';
    rows.push(['Game library',library,'Scan folder']);
  }
  if(!found&&!result.prepared&&!result.switchFiles&&!result.unreadable&&!result.invalid)
    message+=' In Peanuts Native, use Settings → Library → Add folder → Frontend. Choose that same folder here once games are ready.';
  const refresh=()=>peanutImportResults(result,added,kept,skipped,imported);
  if(!partial)peanutRepairRow(rows,imported,refresh,()=>resultPage);
  if(found)rows.push(['Check setup',peanutSetup]);
  rows.push(['Choose folder',importPeanutFolder]);
  const resultPage=menu('Frontend folder',rows,peanutsNative,0,message);
  resultPage.libraryChanged=refresh;
}
// Recompute on app refresh. Never infer support from an app name or repoint
// a player's saved build automatically.
function missingPeanutBuild(link,available){
  const preferred=link.pkg||routes.resolve({system:'Peanuts Native'}).pkg;
  return !available.length||(!!preferred&&!available.some(app=>app.id===preferred));
}
// A default build never overrides explicit links. Offer a separate, explicit
// choice for missing packages. Imports may update only IDs exported by that build.
function peanutRepairRow(rows,scope,back,origin){
  const owner=p,builds=peanutBuilds;
  const targets=builds.filter(app=>app.peanuts===true);
  if(!targets.length)return;
  const installed=new Set(builds.filter(app=>app.peanuts!==false).map(app=>app.id));
  const groups=new Map();
  let count=0;
  for(const [id,link] of Object.entries(owner.peanutLinks)){
    if(!link.pkg||installed.has(link.pkg))continue;
    const target=scope?.get(id);
    if(scope&&!targets.some(app=>app.id===target))continue;
    const key=link.pkg+'/'+(target||'');
    if(!groups.has(key))groups.set(key,{source:link.pkg,target,links:[]});
    groups.get(key).links.push([id,link]);
    count++;
  }
  if(!count)return;
  const current=page=>p===owner&&peanutBuilds===builds&&sheet.children[0]===page;
  const quantity=n=>n+(n===1?' link':' links');
  const title=scope?'Repair imported links':'Repair missing links';
  function review(){
    const options=Array.from(groups.values(),group=>{
      const {source,target,links}=group;
      const name=peanutBuildLabel(source)+(target?' → '+peanutBuildLabel(target):'');
      return [name,()=>{
        if(!current(page))return;
        if(target)confirmRepair(group,target,review);
        else choose(group);
      },quantity(links.length)];
    });
    const page=menu(title,options,back,0,scope?
      'Only matching title IDs with a missing build are shown. Your saved names stay the same.':
      'Pick the old build to replace. Only links assigned to that missing build will change.');
    page.libraryChanged=back;
  }
  function choose(group){
    const options=targets.map(app=>[peanutBuildLabel(app.id),()=>{
      if(current(page))confirmRepair(group,app.id,()=>choose(group));
    },app.id]);
    const page=menu('Choose replacement',options,review,0,
      quantity(group.links.length)+' from '+group.source+'. Choose the build that has these games on Home.');
    page.libraryChanged=back;
  }
  function confirmRepair({source,links},target,cancel){
    const names=links.slice(0,3).map(([,link])=>link.name).join(' · ');
    const more=links.length>3?' and '+(links.length-3)+' more':'';
    const page=menu('Change Peanuts build?',[
      ['Keep current links',cancel],
      ['Change build',()=>{
        if(!current(page)||paused||locked||!ready)return;
        if(!links.every(([id,link])=>p.peanutLinks[id]===link&&link.pkg===source))return back();
        for(const [,link] of links)link.pkg=target;
        save();
        back();
        say(quantity(links.length)+' updated · '+peanutBuildLabel(target));
      },quantity(links.length)]
    ],cancel,0,source+' → '+target+'. '+names+more+'. This changes Cartigan links only. No games or saves move.');
    page.libraryChanged=back;
  }
  rows.push([title,()=>{
    if(current(origin()))review();
  },quantity(count)]);
}
function peanutSetup(){
  const available=peanutBuilds.filter(app=>app.peanuts!==false);
  const games=roms.filter(game=>game.system==='Peanuts Native').length;
  const links=Object.values(p.peanutLinks);
  const missing=links.filter(link=>missingPeanutBuild(link,available)).length;
  const rows=[['Refresh apps',()=>send('apps'),available.length+' compatible']];
  if(missing)rows.push(['Review missing builds',()=>peanutShelf(null,true),String(missing)]);
  if(missing)peanutRepairRow(rows,null,peanutSetup,()=>page);
  if(links.length)rows.push(['Linked games',()=>peanutShelf(),String(links.length)]);
  if(games)rows.push(['Prepared folders',()=>browseRomFolders(null,'Peanuts Native',peanutSetup),String(games)]);
  rows.push(['Import Frontend folder',importPeanutFolder,'.nutshell'],
    ['Game library',library,games+' prepared'],
    ['Boot emulator',()=>routes.boot('Peanuts Native',peanutSetup),'Choose build']);
  let tip=available.length?'Choose the build that owns each game on Peanuts Home.':
    peanutBuilds.length?'App visible, but shortcuts are unavailable. Update Peanuts and refresh.':
    'Open Peanuts Native in this Android profile and finish setup. Then refresh apps.';
  if(!games&&!links.length)tip+=' Import an exported Frontend folder or scan prepared files in Game library.';
  const page=menu('Peanuts setup',rows,peanutsNative,0,tip);
  page.libraryChanged=peanutSetup;
}
function linkPeanutTitle(){
  field('Peanuts title ID','',value=>{
    const id=peanutId(value);
    if(!id)return say('Enter exactly 16 characters using 0–9 and A–F.');
    if(p.peanutLinks[id]){
      peanutsNative(id);
      return say('Already linked · '+p.peanutLinks[id].name);
    }
    field('Game name','',name=>{
      const link=peanutLink(name);
      if(!link)return say('Enter a game name up to 80 characters.');
      p.peanutLinks[id]=link;
      updatePeanutFolder();
      peanutsNative(id);
    },peanutsNative,'Choose a name for this profile.');
  },peanutsNative,'For games on Peanuts Home, enter the 16 characters in brackets in the .nutshell filename.','hex');
}
function peanutBuildLabel(id){
  return id==='dev.nxnative.android.peanuts'?'Peanuts Native':
    id==='dev.nxnative.android.peanuts.plus'?'Peanuts Plus':
    id==='dev.nxnative.android'?'test build':id==='dev.nxnative.android.play'?'Play build':id.slice('dev.nxnative.android.'.length);
}
function peanutShelf(focusId,missingOnly=false,fromHome=false){
  const owner=p,size=12;
  const sort=new Intl.Collator(undefined,{numeric:true,sensitivity:'base'});
  const clean=text=>text.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
  const ids=Object.keys(p.peanutLinks).sort((a,b)=>
    sort.compare(p.peanutLinks[a].name,p.peanutLinks[b].name)||a.localeCompare(b));
  let query='',index=Math.max(0,ids.indexOf(focusId));
  function show(restore){
    if(owner!==p)return;
    const available=native?peanutBuilds.filter(app=>app.peanuts!==false):[];
    const needle=clean(query);
    const matches=ids.filter(id=>{
      const link=p.peanutLinks[id];
      return link&&(!missingOnly||missingPeanutBuild(link,available))&&
        (!needle||clean(link.name).includes(needle)||id.toLowerCase().includes(needle));
    });
    // Refreshes can change both the filtered list and its toolbar. Match by ID
    // so an asynchronous scan cannot turn an A press into a different launch.
    const retained=restore?.id?matches.indexOf(restore.id):-1;
    if(retained>=0)index=retained;
    index=Math.max(0,Math.min(index,matches.length-1));
    const page=Math.floor(index/size),pages=Math.max(1,Math.ceil(matches.length/size));
    const current=()=>owner===p&&sheet.children[0]===panel;
    const update=value=>{query=value.trim();index=0;show();};
    const search=()=>field('Find linked games',query,update,show,'Search by name or part of a Peanuts title ID.');
    function turn(delta){
      if(pages===1)return;
      index=wrap(page+delta,pages)*size;
      Sound.play('page');
      show();
    }
    function jump(){
      field('Go to page',String(page+1),value=>{
        const n=Number(value);
        if(!Number.isInteger(n)||n<1||n>pages)return say('Enter a page from 1 to '+pages);
        index=(n-1)*size;
        show();
      },show,'Choose a page from 1 to '+pages+'.');
    }
    const rows=[['Search',search,query||'X']];
    if(query)rows.push(['Clear',()=>update('')]);
    if(pages>1)rows.push(['L',()=>turn(-1)],[(page+1)+' / '+pages,jump],['R',()=>turn(1)]);
    const first=rows.length;
    const visible=matches.slice(page*size,(page+1)*size);
    for(const id of visible){
      const link=p.peanutLinks[id];
      rows.push([link.name,()=>{
        if(!current()||p.peanutLinks[id]!==link)return;
        index=matches.indexOf(id);
        linkedPeanutGame(id,available,peanutBuildLabel,()=>show({id}));
      },id]);
    }
    if(fromHome&&!Object.keys(p.peanutLinks).length)return close();
    const exit=fromHome?close:missingOnly?peanutSetup:()=>peanutsNative();
    let selected=matches.length?first+index%size:0;
    if(restore?.back)selected=rows.length;
    else if(restore?.tool!==undefined)selected=restore.tool<first?restore.tool:0;
    else if(restore?.id&&retained<0)selected=0;
    const panel=menu(missingOnly?'Missing builds':fromHome?'Peanuts links':'Linked games',rows,exit,selected);
    panel.className='peanut-shelf';
    const header=document.createElement('div'),tools=document.createElement('div');
    const list=document.createElement('div'),count=document.createElement('output');
    count.textContent=matches.length;
    header.append(panel.querySelector('h2'),count,buttons.at(-1));
    tools.append(...buttons.slice(0,first));
    if(pages>1){
      ['Previous page','Go to page','Next page'].forEach((label,i)=>{
        buttons[first-3+i].setAttribute('aria-label',label);
      });
    }
    for(const [i,id] of visible.entries()){
      const button=buttons[first+i],link=p.peanutLinks[id];
      const build=document.createElement('b');
      build.textContent=!native?'Preview':!available.length?'No build':
        missingPeanutBuild(link,available)?'Missing build':!link.pkg?'Automatic':peanutBuildLabel(link.pkg);
      const cartridge=document.createElement('i');
      cartridge.setAttribute('aria-hidden','true');
      cartridge.className='linked-cart';
      cartridge.style.setProperty('--link-color',String([...id].reduce((h,c)=>(h*31+c.charCodeAt(0)*137)%360,0)));
      cartridge.textContent=Array.from(link.name).slice(0,2).join('').toUpperCase();
      button.prepend(cartridge);
      button.append(build);
      list.append(button);
    }
    if(!matches.length)list.textContent=query?'No games match “'+query+'”.':
      missingOnly?'All links have a compatible build.':'No linked games remain in this profile.';
    panel.append(header,tools,list);
    panel.scrollTop=0;
    highlight(selected);
    panel.libraryChanged=()=>{
      if(!current())return;
      if(focus<first)show({tool:focus});
      else if(focus===rows.length)show({back:true});
      else show({id:visible[focus-first]});
    };
    panel.pad=(key,row)=>{
      if(row>=first&&row<rows.length)index=page*size+row-first;
      if(key==='x')search();
      else if(key==='l'||key==='r')turn(key==='l'?-1:1);
      else return false;
      return true;
    };
  }
  show();
}
function linkedPeanutGame(id,available,label,backToLink=()=>peanutsNative(id)){
  const link=p.peanutLinks[id];
  if(!link)return;
  const system='Peanuts Native';
  const {pkg,dual}=routes.resolve({system});
  const preferred=link.pkg||pkg;
  const rows=available.map(app=>['Play with '+label(app.id),()=>{
    if(sheet.children[0]!==page||!peanutBuilds.includes(app)||link!==p.peanutLinks[id]||locked||paused)return;
    if(link.pkg!==app.id){link.pkg=app.id;save();}
    close();
    Sound.play('launch');
    clearTimeout(cardTimer);
    send('card',{id:'',title:link.name,system});
    const launch={titleId:id,pkg:app.id,dual};
    if(!dual&&p.companionSystems[system])launch.companion=companionForTitle('',system);
    send('launchPeanut',launch);
  },app.id===preferred?'Preferred':app.id]);
  if(!rows.length&&native)rows.push(['Refresh apps',()=>send('apps')]);
  rows.push(['Remove link',()=>{
    const confirm=menu('Remove link?',[
      ['Keep link',backToLink],
      ['Remove from profile',()=>{
        if(sheet.children[0]!==confirm||link!==p.peanutLinks[id])return;
        delete p.peanutLinks[id];
        updatePeanutFolder();
        backToLink();
      }]
    ],backToLink,0,link.name+' will stay in Peanuts Native.');
  }]);
  const selected=available.findIndex(app=>app.id===preferred);
  const hint=!native?'Launch on Android.':!available.length?'No compatible build. Check Peanuts Native and refresh.':
    preferred&&selected<0?'Preferred build unavailable. Choose another build with this game.':
    'Choose the build that has this game on Home. Peanuts may ask you to finish setup.';
  const page=menu(link.name,rows,backToLink,Math.max(0,selected),id+' · '+hint);
  page.libraryChanged=backToLink;
}
function peanutsNative(focusId){
  const system='Peanuts Native';
  const builds=native?peanutBuilds:[];
  const rows=[];
  const available=builds.filter(t=>t.peanuts!==false);
  const label=peanutBuildLabel;
  for(const app of builds){
    if(app.shortcutOnly)continue;
    rows.push(['Open '+label(app.id),()=>{
      if(sheet.children[0]!==page||!peanutBuilds.includes(app))return;
      close();
      launch(app);
    },app.id]);
  }
  if(available.length){
    rows.push(['Choose installed build',()=>{
      if(sheet.children[0]!==page)return;
      const choices=available.map(app=>[label(app.id),()=>{
        if(sheet.children[0]!==chooser||!peanutBuilds.includes(app))return;
        p.players[system]={...routes.resolve({system}),pkg:app.id,core:''};
        save();
        peanutsNative();
      },routes.resolve({system}).pkg===app.id?'Selected':app.id]);
      const chooser=menu('Choose installed build',choices,peanutsNative,0,
        'Use this build for prepared games. Individual game choices stay in place.');
      chooser.libraryChanged=peanutsNative;
    },routes.resolve({system}).pkg||'Automatic']);
  }
  const status=!native?'Preview only. App detection runs on Android.':
    available.length?(routes.resolve({system}).dual?'Peanuts can use both screens.':'Cartigan keeps the lower display.'):
    builds.length?'App found. Update Peanuts Native to use frontend shortcuts.':
    'No supported app detected. Refresh apps or check that Peanuts Native is enabled in this Android profile.';
  const games=roms.filter(t=>t.system===system);
  if(games.length)rows.push(['Browse prepared games',()=>{
    const index=groups.findIndex(g=>g.key==='system:'+system);
    if(index<0)return say('Show the Peanuts Native folder first.');
    close();
    go(index);
  },String(games.length)]);
  const links=Object.entries(p.peanutLinks);
  if(links.length>6&&p.peanutLinks[focusId])return peanutShelf(focusId);
  if(links.length)rows.push(
    ['Linked games',()=>peanutShelf(),String(links.length)],
    ['Peanuts links on Home',n=>{
      if(sheet.children[0]!==page)return;
      p.peanutHome=p.peanutHome===false;
      updatePeanutFolder();
      peanutsNative();
      highlight(n);
    },p.peanutHome===false?'Hidden':'Shown']);
  if(native)rows.push(['Check setup',peanutSetup,available.length+' compatible'],
    ['Import Frontend folder',importPeanutFolder,'.nutshell']);
  rows.push(['Link by title ID',linkPeanutTitle,'Peanuts Home']);
  let selected=0;
  if(links.length<=6)for(const [id,link] of links){
    if(id===focusId)selected=rows.length;
    rows.push([link.name,()=>{
      if(sheet.children[0]===page)linkedPeanutGame(id,available,label);
    },id]);
  }
  rows.push(['Boot emulator',()=>routes.boot(system,peanutsNative),'Choose build'],
    ['Game library',library,'Scan folder']);
  if(native)rows.push(['Refresh apps',()=>send('apps')]);
  const page=menu(system,rows,()=>settings(system),selected,
    status+' Scan a folder of .nup or .nutshell shortcuts. Switch ROMs keep their own emulator.');
  page.libraryChanged=peanutsNative;
}
const keyboardLabels={missing:'Not listed',unknown:'Check Android',off:'Off',enabled:'Enabled',selected:'Selected'};
const keycapThemes=['Auto','Pearl','Graphite','High contrast'];
let keyboardState='unknown',keyboardLower=true;

function tryKeys(title,done){
  field(title,'',done,done,'Sample text clears when you leave.');
  sheet.children[0]?.classList?.add('tk-trial');
}

function keyboardOptions(index=0){
  const action=value=>send('keyboard',{value});
  const done=()=>keyboardOptions(1);
  const rows=[
    ['Keycap theme',()=>keycapOptions(),p.keycapTheme],
    ['Try launcher keys',()=>tryKeys('Try launcher keys',done),'Built in']
  ];
  if(native)rows.push(
    ['Android keyboard settings',()=>action('settings'),keyboardLabels[keyboardState]],
    ['Choose keyboard',()=>action('picker'),'Android picker'],
    ['Test Android keyboard',()=>action('test'),'Current selection'],
    ['Prefer lower screen',()=>action('lower'),keyboardLower?'When paired':'Off'],
    ['Physical keyboard',()=>action('hardware'),'Show on-screen']
  );
  const page=menu('Keyboard',rows,()=>settings('Keyboard'),index,native
    ? keyboardState==='selected' ? 'Test typing here. If keys stay hidden, open Physical keyboard and turn on Show on-screen keyboard.'
    : keyboardState==='enabled' ? 'Choose Cartigan keyboard in the picker to use it in other apps.'
    : keyboardState==='missing' ? 'Android hasn’t listed the keyboard yet. Reopen keyboard settings to check again.'
    : 'For other apps, enable Cartigan keyboard in Android keyboard settings. Then select it under Choose keyboard.'
    : 'Launcher keys are built in. The optional Android keyboard is available in the APK.');
  page.onKeyboardState=()=>keyboardOptions(focus);
  if(native)action('status');
}

function keycapOptions(){
  const rows=keycapThemes.map((name,i)=>[name,()=>{
    if(p.keycapTheme!==name){
      p.keycapTheme=name;
      syncKeyboard();
      save();
    }
    const done=()=>keycapOptions();
    tryKeys('Try '+name+' keys',done);
  },name===p.keycapTheme?'Selected':'']);
  const page=menu('Keycap theme',rows,()=>keyboardOptions(),keycapThemes.indexOf(p.keycapTheme),
    'Choose a style to save and try it. Auto follows Home. Cartigan keyboard uses it the next time it opens.');
  page.querySelectorAll('button').forEach((button,i)=>{
    if(i>=keycapThemes.length)return;
    button.classList.remove("tb-sample");
    const sample=document.createElement('i');
    sample.className='tk-sample';
    sample.dataset.keycaps=keycapThemes[i];
    sample.setAttribute('aria-hidden','true');
    button.querySelector('span').prepend(sample);
    button.setAttribute('aria-pressed',String(p.keycapTheme===keycapThemes[i]));
  });
}

function syncKeyboard(){
  const root=document.documentElement;
  root.dataset.keycaps=p.keycapTheme;
  if(native)send('keyboardStyle',{
    theme:keycapThemes.indexOf(p.keycapTheme),
    accent:root.style.getPropertyValue('--accent'),
    dark:root.dataset.tone==='dark'
  });
}


let updateInfo={message:'Reading update preferences…'};
function updatesMenu(action='check',query=true){
  const backToSettings=()=>settings('Software updates');
  if(!native){
    menu('Software updates',[],backToSettings,0,
      'The Android app checks for new alphas on GitHub. This browser preview stays offline.');
    return;
  }
  const state=updateInfo, keys=[], rows=[];
  const busy=state.busy||['checking','downloading','installing'].includes(state.phase);
  const supported=state.version&&state.supported!==false&&(!state.review||state.supported);
  const current=()=>!sheet.hidden&&sheet.children[0]===page;
  // Reopening a cached page requests a fresh snapshot before accepting input.
  let pending=query?'state':'';
  function add(key,label,hint){
    keys.push(key);
    rows.push([label,()=>{
      // A late tap, a repeated A or a second tap before the bridge replies
      // must not act on an old release or start a second operation.
      if(!current()||state!==updateInfo||paused||pending||busy)return;
      pending=key;
      send('updates',{value:key});
    },hint]);
  }
  if(supported){
    if(state.ready){
      add('install','Install update',state.ready);
      add('discard','Remove download','Keep app');
    }else{
      add('check','Check now',state.phase==='checking'?'Checking…':'GitHub');
      if(state.available||state.phase==='downloading'){
        add('download','Download update',state.phase==='downloading'?'Downloading…':state.available);
      }
    }
    add('toggle','Automatic downloads',state.auto?'Daily':'Off');
  }
  // Back is a real selection. In particular, a completed download must
  // never transfer a held confirm button to Install or Remove.
  const selected=keys.includes(action)?keys.indexOf(action):rows.length;
  const message=(state.review?'Review builds only. ':'')+(state.message||'');
  const page=menu('Software updates',rows,backToSettings,selected,message,{},true);
  page.className='updates';
  const status=page.querySelector('p');
  status?.setAttribute('role','status');
  if(state.version){
    const summary=document.createElement('dl');
    const version=(tag,revision)=>tag?(revision?tag+' · R'+revision:tag):'—';
    function fact(label,value){
      const line=document.createElement('div');
      const term=document.createElement('dt'), detail=document.createElement('dd');
      term.textContent=label;
      detail.textContent=value;
      line.append(term,detail);
      summary.append(line);
    }
    fact('Installed',version(state.version,state.revision));
    fact(state.review?'Latest Review':'Latest Alpha',version(state.latest,state.latestRevision));
    const date=new Date(state.checked);
    fact('Last successful check',state.checked>0&&Number.isFinite(date.getTime())?
      date.toLocaleString(undefined,{dateStyle:'medium',timeStyle:'short'}):'Never');
    page.querySelector('h2').after(summary);
  }
  if(busy)for(const button of buttons.slice(0,-1))button.setAttribute('aria-disabled','true');
  highlight(selected);
  page.refreshUpdates=()=>{
    if(!current())return;
    const key=keys[focus];
    const replaced=(key==='install'||key==='discard')&&(pending===key||state.ready!==updateInfo.ready);
    updatesMenu(!keys.length?'check':replaced||!key?'back':key,false);
  };
  if(query)send('updates',{value:'state'});
}
function settings(target,parent){
  if(parent||!target)settingsParent=parent||null;
  libraryParent=null;
  const exit=settingsParent||close;
  const rows=[
    ['Android Home app',homeChoice,homeHint()],
    ['Appearance',()=>appearance(),'Wallpaper & style'],
    ['Change theme',()=>changeTheme(()=>settings('Change theme')),p.theme],
    ['Grid layout',()=>layoutMenu(),tv()?'TV':'Handheld'],
    ['Home style',()=>homeStyle(()=>settings('Home style')),'Labels & buttons'],
    ['Home ribbon',()=>Ribbon.edit({profile:p,menu,save,redraw:draw,
      back:()=>settings('Home ribbon')}),p.ribbonOn?'Shortcuts':'Off'],
    ['Shortcuts & widgets',()=>shortcuts(),'Pinned items'],
    ['Layout slots',()=>layoutSlots(),'Save & restore'],

    ['Game library',library,roms.length+' titles'],
    ['Scrape',()=>scrapeMenu(),'Get covers & info'],
    ['Emulator defaults',()=>routes.all(()=>settings('Emulator defaults')),'Apps & cores'],
    ['Boot emulator',()=>routes.bootList(()=>settings('Boot emulator')),'Per console'],
    ['Peanuts Native',peanutsNative,'Games & links'],
    ['Smart shelves',()=>smartShelves(()=>settings('Smart shelves')),'Saved filters'],
    ['Game desk',()=>gameDesk(()=>settings('Game desk')),'Art & launch'],
    ['Library check',()=>checkLibrary(),'Find duplicates'],
    ['Search library',()=>searchLibrary(()=>settings('Search library')),'By title'],
    ['Game finder',()=>gameFinder(()=>settings('Game finder')),'By filter'],
    ['Play picker',()=>PlayPicker(gameTools('Play picker')),'Pick a game'],
    ['Play later',()=>playLater(),'Queue'],

    ['Displays & controls',()=>hardware(),'Screens & AYN'],
    ['Sound & haptics',()=>audio(),'Volume & music'],
    ['Keyboard',()=>keyboardOptions(),p.keycapTheme],
    ['Controller lab',()=>controllerLab(()=>settings('Controller lab')),'Test buttons'],
    ['Display studio',()=>displayStudio(()=>settings('Display studio')),'Text & motion'],
    ['Quick panel',settingsParent||(()=>hub.quick(0,{parent:()=>settings('Quick panel')})),'Shortcuts'],
    ...(native?[['Sleep & standby',()=>standby(()=>settings('Sleep & standby')),Standby.label()]]:[]),

    ['Android apps',()=>act('android'),'App drawer'],
    ['Connected services',services,'Accounts & keys'],
    ['Media lounge',()=>hub.media(1,()=>settings('Media lounge')),'Photos & video'],
    ['Music room',()=>musicRoom(()=>settings('Music room')),'Playlist'],
    ['Player lounge',()=>lounge(()=>settings('Player lounge')),'Player cards'],
    ['Play journal',()=>playJournal(()=>settings('Play journal')),'Time & progress'],

    ['Software updates',()=>updatesMenu(),updateInfo.ready||updateInfo.available||(updateInfo.review?'Review':'Alpha')],
    ['Device setup',()=>hub.setup(),'Permissions'],
    ['Android settings',()=>send('settings'),'Open Android'],
    ['Controls',help,'Button guide'],
    ['Welcome tour',tour,'Run setup again'],
    ['Console hub',()=>consoleHub(()=>settings('Console hub')),'All shortcuts']
  ];
  const index=target==='Back'?rows.length:Math.max(0,rows.findIndex(([label])=>label===target));
  const headings={'Android Home app':'Home','Game library':'Games','Displays & controls':'Device',
    'Android apps':'Apps','Software updates':'System'};
  const page=menu('Settings',rows,exit,index,'',headings,true);
  page.classList.add('preferences');
  const selected=()=>rows[focus]?.[0]||'Back';
  const openHub=()=>{
    const from=selected();
    Sound.play('open');consoleHub(()=>settings(from));
  };
  const find=()=>{
    const from=selected();
    SettingsFinder({rows,headings,field,menu,returnTo:()=>settings(from),select:settings});
  };
  const hint=buttons[0].querySelector('small');
  homeStatus=()=>{hint.textContent=homeHint();};
  refreshDisplay=()=>settings(selected());
  NavigationTabs({page,rows,buttons,highlight,openHub,find,profile:p,index,exit});
}
function shortcuts(){
  const extras=Widgets.values(p,{groups,folder,items});
  menu('Shortcuts & widgets',[
    ...pinned.map(t=>[t.title,()=>{close();launch(t);},t.system]),
    ['Edit widgets',()=>widgets(0,shortcuts)],['Android apps',()=>act('android')],['Media',()=>hub.media()]
  ],()=>settings('Shortcuts & widgets'),0,Object.values(extras).join(' · ')||'Pin games in Details to find them here.');
}
function help(){Guide.show(menu,()=>settings('Controls'));}
function browseRomFolders(origin,system,back){
  if(moving)return say('Finish arranging your folders first');
  const owner=p;
  RomBrowser.open({
    source:()=>roms,alive:()=>owner===p,menu,field,highlight,say,origin,
    system,back:back||(()=>origin&&current()===origin?details():library()),
    select:game=>{
      if(owner!==p||!roms.includes(game)||locked||paused)return;
      const target=groups.findIndex(g=>g.key==='system:'+game.system);
      const index=target<0?groups.findIndex(g=>g.key==='all'):target;
      if(index<0)return say('Show the game folder first.');
      close();
      go(index,game.id);
    }
  });
}
let profileInfo={};
function profileLocation(){
  if(!native)return 'Preview';
  return ({local:'On device',external:'Selected folder',fallback:'Local fallback'})[profileInfo.location]||'Checking…';
}
function profileReport(){
  const rows=[];
  const location=profileLocation();
  if(native&&profileInfo.location){
    if(['external','fallback'].includes(profileInfo.location)){
      const owner=p, source=profileInfo.location;
      const current=()=>owner===p&&source===profileInfo?.location;
      rows.push(['Use on-device profile',()=>{
        if(!current())return;
        const note=source==='fallback'
          ?'You’re using device storage temporarily. Make it the default even when the SD card returns?'
          :'Open the settings and library already on this device? Your SD profile stays unchanged.';
        const confirm=menu('Use on-device profile?',[
          ['Cancel',profileReport],
          ['Use device storage',()=>{
            if(!confirm.isConnected||!current()||paused||!ready)return;
            close();
            send('useLocalProfile');
          }]
        ],profileReport,0,note+' No files are copied or deleted. Choose the SD folder again to switch back.');
      }]);
    }
    rows.push(['Choose SD profile folder',()=>send('profile'),'Open picker']);
    rows.push(['Choose ROM folder',()=>send('roms'),profileInfo.linked?'Change':'Connect']);
    if(profileInfo.linked&&!profileInfo.indexBlocked)rows.push(['Rescan library',()=>send('scan')]);
    if(profileInfo.previous&&!profileInfo.indexBlocked){
      const owner=p, report=profileInfo;
      const current=()=>owner===p&&report===profileInfo;
      rows.push(['Previous ROM folder',()=>{
        if(!current())return;
        const confirm=menu('Switch ROM folders?',[
          ['Keep current folder',profileReport],
          ['Scan previous folder',()=>{
            if(!confirm.isConnected||!current()||paused||!ready)return;
            close();
            send('previousRoms',{value:report.previous});
          }]
        ],profileReport,0,'Scan the last folder used by this profile. A successful scan switches folders. You can review missing games first. Your files stay in place.');
        confirm.onProfileInfo=profileReport;
        confirm.libraryChanged=profileReport;
      }]);
    }
  }
  const state=!native?'The preview stores settings in this browser.':
    !profileInfo.location?'Waiting for the active profile.':
    profileInfo.location==='fallback'?'The saved folder could not open. This session uses the on-device profile.':
    profileInfo.location==='external'?'Settings and the game list use your selected folder.':
    'Settings and the game list use app storage on this device.';
  const limits=[profileInfo.blocked?'Settings':'',profileInfo.indexBlocked?'Game list':''].filter(Boolean);
  const status=limits.length?'Read-only · '+limits.join(' and '):'';
  const link=native&&profileInfo.location&&!profileInfo.linked?'Choose a ROM folder to connect your files.':'';
  const page=menu('Profile storage',rows,library,0,
    [location+' · '+roms.length+' scanned',state,status,link].filter(Boolean).join('\n'));
  page.querySelector('p').style.whiteSpace='pre-line';
  page.onProfileInfo=profileReport;
  page.libraryChanged=profileReport;
}
function library(parent){
  // Menu actions normally receive their row number. Only an explicit
  // callback changes the return path through nested library tools.
  if(typeof parent==='function')libraryParent=parent;
  menu('Game library',[
    ['Choose ROM folder',()=>send('roms')],
    ['Browse ROM folders',()=>browseRomFolders(),roms.length+' games'],
    ['Scrape now',fill,'Missing only or refresh'],['Import local covers',fillLocal,'Match filenames'],['Rescan library',()=>send('scan')],
    ['Profile storage',profileReport,profileLocation()],
    ['Choose SD profile folder',()=>send('profile')],['Refresh Android apps',()=>send('apps')],
    ['New collection',()=>newSet()],['Smart folders',()=>rules()],['Clear pinned shortcuts',()=>{p.pins=[];save();rebuild();say('Shortcuts cleared');}],
    ['Clear recent titles',()=>{p.recent=[];save();rebuild();say('Cleared recent titles');}]
  ],libraryParent||(()=>settings('Game library')),0,'Search for metadata and artwork. Choose missing only or refresh automatic matches. Keep manually edited titles and covers.',{'Choose ROM folder':'Games & artwork','Profile storage':'Storage & apps','New collection':'Organization','Clear pinned shortcuts':'Cleanup'});
}
function rules(){
  menu('Smart folders',[
    ['Add a rule',()=>field('Title, system or path contains','',value=>{
      if(!value||value.length>60)return say('Enter 1 to 60 characters');
      if(!p.rules.includes(value))p.rules.push(value);
      save();rebuild();rules();
    },rules)],
    ...p.rules.map(v=>[v,()=>{p.rules=p.rules.filter(r=>r!==v);save();rebuild();rules();},'Remove rule'])
  ],library,0,'A rule such as Racing collects matching games automatically. Removing a rule leaves every game intact.');
}
function preferences(){apply();save();draw();}
function toggle(label,key,refresh){return [label,i=>{p[key]=!p[key];preferences();refresh(i);},p[key]?'On':'Off'];}
function newSet(t=null){
  field('Collection name','',name=>{
    if(!name||name.length>32)return say('Enter a name up to 32 characters');
    const key='set:'+Date.now();
    p.collections[key]={name,ids:t?[t.id]:[]};
    save();close();query='';home=true;rebuild(true,key);
    say(t?'Added to '+name:'Choose Y on a game to add it to this collection');
  },t?details:library);
}
function organize(t){
  const sets=Object.entries(p.collections).filter(([id,c])=>id.startsWith('set:')&&Array.isArray(c?.ids));
  menu('Collections',[
    ['New collection',()=>newSet(t)],...sets.map(([k,c])=>[p.folders[k]?.label||c.name,()=>{
      c.ids=c.ids.includes(t.id)?c.ids.filter(x=>x!==t.id):c.ids.concat(t.id);
      save();close();rebuild();say(c.ids.includes(t.id)?'Added to collection':'Removed from collection');
    },c.ids.includes(t.id)?'Remove':'Add'])
  ],details,0,t.title);
}
function setFolder(patch){
  const k=group().key;
  p.folders[k]={...p.folders[k],...patch};
  save();rebuild();
}
function pinFolder(){
  const k=group().key;
  p.front=p.front.includes(k)?p.front.filter(x=>x!==k):[k,...p.front];
  save();rebuild();say(group().pinned?'Pinned to front':'Unpinned');
}
function beginMove(){
  const g=group();close();home=true;moving={key:g.key,label:g.label};draw();
}
function endMove(index,commit){
  const source=moving.key;
  moving=null;
  if(commit){
    const keys=groups.map(g=>g.key);
    const dest=keys[index];
    if(source!==dest){
      const pinnedCount=groups.filter(g=>g.pinned).length;
      const src=keys.indexOf(source);
      keys.splice(src,1);keys.splice(index,0,source);
      const destPinned=groups[index].pinned;
      const count=pinnedCount+Number(destPinned)-Number(groups[src].pinned);
      const missing=p.front.filter(k=>!keys.includes(k));
      p.front=keys.slice(0,count).concat(missing);
      p.order=keys.concat(p.order.filter(k=>!keys.includes(k)));
      save();
    }
  }
  rebuild(true,source);Sound.play(commit?'folder':'back');
}
// Scope an artwork override to one menu. Closing the menu restores Home.
function previewScene(data){
  if(!paired()||sheet.hidden||paused||insertion)return;
  const page=sheet.children[0];
  if(!page.onExit){
    page.onExit=()=>{
      page.pairedPreview=null;
      if(paired()&&!paused)syncOpening();
    };
  }
  page.pairedPreview=data;
  syncOpening();
}
function styleFolder(){
  const original=group();
  const find=()=>groups.find(g=>g.key===original.key);
  FolderStudio({
    folder:original,index:folder,find,menu,field,highlight,say,preview:previewScene,
    back:()=>find()?customize(1):close(),
    commit:patch=>{
      if(!find()||group().key!==original.key){close();return say('Folder changed. Open it again.');}
      close();setFolder(patch);Sound.play('folder');
    }
  });
}
function customize(i=0){
  const g=group(),k=g.key;
  const screen=p.folders[k]?.screen;
  const rows=[
    ['Rename',()=>field('Folder name',g.label,v=>{setFolder({label:v.slice(0,32)});customize();},()=>customize(),'Leave empty to restore '+g.name)],
    ['Folder studio',styleFolder,'Color & cover'],
    ['Sort games',n=>menu('Sort games',Catalog.options.map(sort=>[sort,()=>{setFolder({sort});customize(n);},g.sort===sort?'Selected':'']),()=>customize(n),Catalog.options.indexOf(g.sort)),g.sort],
    ['Open as',n=>{setFolder({view:g.view==='shelf'?'grid':'shelf'});customize(n);},g.view],
    [g.pinned?'Unpin folder':'Pin to front',n=>{pinFolder();customize(n);}],
    ['Grid layout',n=>layoutMenu(tv(),0,()=>customize(n))],
    ['Lower screen',n=>{setFolder({screen:screen==='Cover'?'Release':screen==='Release'?'Default':'Cover'});customize(n);},['Cover','Release'].includes(screen)?screen:'Default'],
    ['Move on grid',beginMove],['Create collection',()=>newSet()],['Smart folders',()=>rules()]
  ];
  if(k==='peanut-links'){
    // This folder opens a dedicated searchable shelf with a build picker.
    const useful=rows.filter(([label])=>!['Sort games','Open as','Lower screen'].includes(label));
    useful.splice(2,0,['Peanuts settings',()=>peanutsNative(),'Builds & links']);
    return menu(g.label,useful,close,i,g.count+' linked games');
  }
  if(k!=='media')rows.splice(2,0,['Folder music',n=>{
    FolderMusic({profile:p,folder:g,menu,highlight,activeKey:activeFolder,back:()=>customize(n),
      commit:track=>{
        if(group()?.key!==k){close();return say('Folder changed. Open it again.');}
        setFolder({track});customize(n);
      }});
  },Sound.tracks.includes(p.folders[k]?.track)?p.folders[k].track:'Main']);
  if(k.startsWith('system:')){
    const system=k.slice(7);
    rows.splice(3,0,['Boot emulator',n=>routes.boot(system,()=>{
      if(group()?.key===k)customize(n);
      else close();
    }),routes.label({system})]);
  }
  if(k.startsWith('set:'))rows.push(['Remove collection',()=>menu('Remove '+g.label+'?',[
    ['Remove folder only',()=>{delete p.collections[k];delete p.folders[k];
      p.front=p.front.filter(x=>x!==k);p.order=p.order.filter(x=>x!==k);
      positions.delete(k);save();close();
      home=true;query='';rebuild(true,'all');}]
  ],()=>customize(),0,'Your games and files stay in place.')]);
  menu(g.label,rows,close,i,g.count+' titles');
}
function layoutMenu(wide=tv(),i=0,parent=()=>settings('Grid layout')){
  const refresh=n=>layoutMenu(wide,n,parent);
  const rows=[['Editing',()=>layoutMenu(!wide,0,parent),wide?'TV':'Handheld']];
  for(const folders of [true,false]){
    const {prefix,cols,rows:height}=Catalog.layout(p,wide,folders);
    for(const [label,key,n,min,max] of [['columns','Cols',cols,folders&&!wide?2:3,6],['rows','Rows',height,1,5]]){
      rows.push([(folders?'Folder ':'Game ')+label,idx=>{p.layout[prefix+key]=n===max?min:n+1;save();draw();refresh(idx);},String(n)]);
    }
  }
  const mode=wide?'tvCarousel':'handCarousel';
  rows.push(['Folder view',idx=>{p.layout[mode]=!p.layout[mode];save();draw();refresh(idx);},p.layout[mode]?'Carousel':'Grid']);
  rows.push(['Restore this layout',()=>{for(const k in p.layout)if(k.startsWith(wide?'tv':'hand'))delete p.layout[k];save();draw();refresh(0);}]);
  if(!wide)rows.push(['Large folders',()=>{
    Object.assign(p.layout,{handFoldersCols:2,handFoldersRows:2,handCarousel:false});
    save();close();draw();
  },'2 × 2']);
  menu('Grid layout',rows,parent,i,'Press A to cycle values. Handheld and TV dimensions are saved separately.');
  refreshDisplay=()=>layoutMenu(tv(),focus,parent);
}
function level(label,key,refresh){return [label,i=>menu(label,Array.from({length:21},(_,j)=>[j*5+'%',()=>{p[key]=j*5;preferences();refresh(i);},p[key]===j*5?'Selected':'']),()=>refresh(i),Math.round(p[key]/5)),p[key]+'%'];}
function bambooArrangement(index){
  const modes=['Full score','Piano only'];
  const selected=Number(p.bambooPiano);
  const exit=()=>audio(index);
  menu('Bamboo Rain',modes.map((name,i)=>[name,()=>{
    p.bambooPiano=i===1;
    Sound.configure({bambooPiano:p.bambooPiano});
    save();exit();
  },i===selected?'Selected':'']),exit,selected,
    'Mint Waves plays Bamboo Rain on Auto. Choose soft piano or the full score with pads, bells and brushes. Other tracks stay the same.');
}
let volumeScope='off';
function volumeLabel(){
  if(volumeScope==='off')return 'Android';
  if(!p.themedVolume)return 'Paused';
  return volumeScope==='on'?'Cartigan':'Needs access';
}
function volumeOptions(parent,index=0){
  const set=value=>send('volumeScope',{value});
  const page=menu('Volume in other apps',[
    ['Use themed rocker',()=>{
      if(!p.themedVolume){p.themedVolume=true;preferences();volumeOptions(parent,0);}
      set('on');
    },volumeScope==='off'?'Enable':volumeLabel()],
    ...(volumeScope==='pending'?[['Android Accessibility',()=>set('settings'),'Open']]:[]),
    ['Use Android volume',()=>set('off'),volumeScope==='off'?'Selected':'Turn off']
  ],parent,index,'Select Use themed rocker, then enable Cartigan · AYN, volume & sleep in Accessibility. It filters volume keys to adjust media and show your theme over apps. It saves no keys and reads no screen content. Calls and locked screens use Android.');
  const hadLink=volumeScope==='pending';
  page.onVolumeScope=()=>{
    let next=focus;
    if(hadLink&&volumeScope!=='pending')next=Math.max(0,next-1);
    else if(!hadLink&&volumeScope==='pending'&&next>0)next++;
    volumeOptions(parent,next);
  };
  set('status');
}
function audio(i=0){
  const page=menu('Sound & haptics',[
    toggle('Background music','music',audio),
    ['Soundtrack',n=>FolderMusic({profile:p,menu,highlight,activeKey:activeFolder,
      back:()=>audio(n),commit:track=>{
        p.track=track;p.music=true;preferences();audio(n);
      }}),p.track],
    level('Music volume','musicVolume',audio),
    ['Bamboo Rain',bambooArrangement,p.bambooPiano?'Piano only':'Full score'],
    toggle('Menu sounds','sfx',audio),
    level('Effects volume','sfxVolume',audio),
    ['Action sounds',n=>Tuner.sounds({p,menu,save,say,back:()=>audio(n)}),'Preview & assign'],
    toggle('Haptics','haptics',audio),level('Vibration','vibration',audio),
    ['Vibration by action',n=>Tuner.feedback({p,menu,save,back:()=>audio(n)}),'Pulse length'],
    ['Audio DSP',n=>Tones.show({menu,send,say,back:()=>audio(n),focus:()=>focus}),Tones.label()],
    ['Audio tuner',n=>Tuner.open({p,menu,save,back:()=>audio(n),say})],
    ['Music room',n=>musicRoom(()=>audio(n)),'Playlist'],
    ...(native?[['Volume indicator',n=>{
      p.themedVolume=!p.themedVolume;preferences();audio(n);
    },p.themedVolume?'Cartigan':'Android'],
    ['Volume in other apps',n=>volumeOptions(()=>audio(n)),volumeLabel()]]:[])
  ],()=>settings('Sound & haptics'),i,'',{'Background music':'Music','Menu sounds':'Sound effects','Haptics':'Controller','Audio DSP':'Equalizer'});
  page.onDsp=page.onVolumeScope=()=>audio(focus);
}
function choose(title,list,key,parent){
  menu(title,list.map(v=>[v,()=>{
    if(v==='Custom'&&key==='wallpaper'&&!(native?p.wallStamp:photo))return pickPhoto();
    p[key]=v;preferences();parent();
  },v===p[key]?'Selected':'']),parent,list.indexOf(p[key]));
}
function pickPhoto(){
  if(native)return send('wallpaper');
  const input=document.createElement('input');input.type='file';input.accept='image/jpeg,image/webp,image/png';
  input.onchange=()=>{
    const file=input.files[0];if(!file)return;
    if(!['image/png','image/webp','image/jpeg'].includes(file.type)||file.size>12*1024*1024)return say('Choose PNG, JPEG or WebP up to 12 MiB');
    if(photo)URL.revokeObjectURL(photo);photo=URL.createObjectURL(file);
    p.wallpaper='Custom';preferences();appearance(2);
  };input.click();
}
// Scene changes preserve audio levels, accessibility, input and library preferences.
const scenes=[
  ['Mint Waves','Bamboo Rain','Bloom','Drift','Pearl','Magnetic'],
  ['Night Glass','Polar Lights','Starmap','Fan','Glass','Magnetic'],
  ['Sakura Local','Spring Ticket','Daytrip','Postcard','Pearl','Magnetic'],
  ['Lantern Line','Last Train','Night train','Ripple','Graphite','Warp'],
  ['Cloud Harbor','Rainy Patio','Cloudlift','Drift','Pearl','Magnetic'],
  ['Dusk Harbor','Amber Hours','Tidepool','Ripple','Glass','Magnetic'],
  ['Cosmos','Lunar Glass','Starmap','Fan','Graphite','Warp'],
  ['Ultraviolet','Pixel Relay','Prism','Flipbook','Candy','Slingshot']
].map(([theme,track,boot,transition,shell,style])=>({theme,track,boot,transition,shell,style,wallpaper:'Auto',accent:''}));
let priorScene=null;
function useScene(kit,undo=false){
  priorScene=undo?null:Object.fromEntries(Object.keys(kit).map(k=>[k,p[k]]));
  Object.assign(p,kit);
  close();preferences();Sound.play('page');
  Motion.transition(transitionMode(),'open');
  say(undo?'Previous scene restored':p.theme+(p.music?'  ·  '+p.track:''),true);
}
function sceneStudio(parent=()=>appearance(10),page=Math.max(0,Math.floor(scenes.findIndex(k=>k.theme===p.theme)/4))){
  const visible=scenes.slice(page*4,page*4+4);
  const rows=visible.map(kit=>[kit.theme,()=>useScene(kit),kit.track]);
  if(priorScene)rows.push(['Undo last scene',()=>useScene(priorScene,true),priorScene.theme]);
  rows.push(['Replay boot',async()=>{
    if(p.eco||p.boot==='Off')return say('Boot is off in Motion studio or Eco mode');
    close();await boot();
  }]);
  menu('Scene studio',rows,parent,Math.max(0,visible.findIndex(k=>k.theme===p.theme)));
  const panel=sheet.children[0];
  panel.classList.add('studio-grid');
  panel.classList.toggle('with-undo',!!priorScene);
  const pager=document.createElement('button');
  pager.className='studio-next';
  pager.dataset.page=(page+1)+' / 2  ›';
  pager.setAttribute('aria-label','Scene page '+(page+1)+' of 2. Switch page with L or R');
  pager.onclick=()=>{Sound.play('page');sceneStudio(parent,1-page);};
  panel.querySelector('h2').append(pager);
  for(let n=0;n<visible.length;n++){
    const kit=visible[n];
    buttons[n].style.setProperty('--art',Themes.swatch(kit.theme));
    buttons[n].title=[kit.theme,kit.track,kit.shell,kit.boot,kit.transition,kit.style].join(' · ');
  }
  buttons.at(-2).title=p.boot;
  highlight(focus);
}
const saverTimes=[0,1,2,5,10,15,30];
const clockLabel=n=>n?n+' min':'Off';
const stillClock=()=>p.eco||!p.motion||display19Read().still||matchMedia('(prefers-reduced-motion:reduce)').matches;
const idleClock=window.createIdleClock?.(wakeClock);
let clockTimer;
function armClock(){
  clearTimeout(clockTimer);
  if(!idleClock||!p.saverMinutes||!ready||paused||document.hidden||idleClock.active)return;
  clockTimer=setTimeout(()=>{
    if(sheet.hidden&&!moving&&!topRequest&&!tourSession&&!document.querySelector('dialog[open]'))showClock();
    if(!idleClock.active)armClock();
  },p.saverMinutes*60000);
}
function showClock(){
  if(!idleClock||!ready||paused||document.hidden||locked||opening||insertion||handoff||Duo.active)return;
  clearTimeout(clockTimer);
  idleClock.show(stillClock());
  window.pauseHome?.(true);
  Themes.pause?.(true);
  syncOpening();
}
function wakeClock(){
  const active=!!idleClock?.active;
  if(!p.saverMinutes&&!active)return false;
  if(active){
    idleClock.hide();
    syncBackdrop();
    if(ready&&!paused)syncOpening();
  }
  armClock();
  return active;
}
document.addEventListener('visibilitychange',wakeClock);
function saverSettings(parent,index=0){
  const again=i=>saverSettings(parent,i);
  menu('Screen saver',[
    ['Start after',i=>menu('Start after',saverTimes.map(n=>[clockLabel(n),()=>{
      p.saverMinutes=n;save();armClock();syncOpening();again(i);
    },n===p.saverMinutes?'Selected':'']),()=>again(i),saverTimes.indexOf(p.saverMinutes)),clockLabel(p.saverMinutes)],
    ['Preview',showClock,'A']
  ],parent,index,'A dim clock drifts across the idle library. Tap either screen or press a button to wake.');
}
function appearance(i=0){
  menu('Appearance',[
    ['Theme',()=>choose('Theme',Themes.names,'theme',()=>appearance()),p.theme],
    ['Wallpaper',()=>choose('Wallpaper',Themes.wallpapers,'wallpaper',()=>appearance(1)),p.wallpaper],
    ['Choose photo',pickPhoto],level('Wallpaper dimming','dim',appearance),
    toggle('Animated scenery','animated',appearance),
    ['Cartridge shell',()=>choose('Cartridge shell',['Pearl','Candy','Graphite','Glass'],'shell',()=>appearance(5)),p.shell],
    ['Grid layout',()=>layoutMenu(tv(),0,()=>appearance(6))],
    ['Motion studio',()=>studio()],['Widgets',()=>widgets()],
    ['Accent color',()=>field('Hex color',p.accent,v=>{
      if(v&&!/^#[0-9a-f]{6}$/i.test(v))return say('Use # followed by six hex digits');
      p.accent=v;preferences();appearance(9);
    },()=>appearance(9),'Leave empty for the theme default.'),p.accent||'Automatic'],
    ['Scene studio',()=>sceneStudio(),'8 scenes'],
    ['Folder display',i=>FolderDisplay.open({profile:p,menu,preferences,
      group:group()||groups[0],index:folder,back:()=>appearance(i)}),p.folderFinish],
    ['Wallpaper playback',()=>wallpaperPlayback(),sceneryStatus()],
    ['Screen saver',i=>saverSettings(()=>appearance(i)),clockLabel(p.saverMinutes)]
  ],()=>settings('Appearance'),i,'',{'Theme':'Theme & scenery','Cartridge shell':'Library style','Motion studio':'Motion & details'});
}
function studio(i=0){
  menu('Motion studio',[
    ['Boot animation',()=>choose('Boot animation',Motion.boots,'boot',()=>studio()),p.boot],
    ['Preview boot',async()=>{close();await boot();studio(1);}],
    ['Folder transitions',()=>choose('Folder transitions',Motion.transitions,'transition',()=>studio(2)),p.transition],
    toggle('Folder & cartridge motion','motion',studio),
    ['Launch sequence',()=>choose('Launch sequence',Motion.launches,'style',()=>studio(4)),p.style],
    ['Preview launch',async()=>{
      if(!canAnimateLaunch())return say('Launch animation is disabled by your motion settings');
      const wasHome=home;close();locked=true;Sound.play('launch');
      try{
        if(home&&group().titles.length&&group().key!=='media')go(folder);
        if(current()){if(!matchMedia('(prefers-reduced-motion:reduce)').matches)await insert(current());}else say('Open a game folder to preview insertion');
      }
      finally{insertion='';locked=false;if(wasHome&&!home)root();else draw();studio(5);}
    }]
  ],()=>appearance(7),i);
}
function widgets(i=0,parent=()=>appearance(8)){
  const rows=Widgets.names.map(w=>[w,n=>{
    p.widgets=p.widgets.includes(w)?p.widgets.filter(x=>x!==w):p.widgets.concat(w);preferences();widgets(n,parent);
  },p.widgets.includes(w)?'Visible':'Hidden']);
  rows.push(['Artwork screen',n=>Widgets.editor(p,menu,preferences,()=>widgets(n,parent)),
    p.gameGlance==='Same as Home'?p.glance:p.glance+' / '+p.gameGlance]);
  rows.push(['Edit nameplate',()=>field('Nameplate',p.signature,v=>{
    p.signature=v.slice(0,20);if(p.signature&&!p.widgets.includes('Nameplate'))p.widgets.push('Nameplate');
    save();draw();widgets(rows.length-1,parent);
  },()=>widgets(rows.length-1,parent),'Up to 20 characters.'),p.signature||'Cartigan']);
  menu('Widgets',rows,parent,i,'Enable widgets in display order. Find extra widgets in Settings → Shortcuts & widgets.');
}
let lightStatus='Requires supported joystick LEDs';
const lightRegions=['Accents','Artwork','Edges','Scene'];
function syncLights(check=false){
  send('lights',{on:p.lights,level:p.lightLevel,eco:p.eco,check,single:p.lightSingle,region:p.lightRegion});
}
function lightMenu(i=0,parent=()=>hardware(7)){
  const companion=apps.find(a=>a.id==='pl.mateuszkaflowski.ambiled'||/^AmbiAnalog$/i.test(a.title));
  const wayfinder=apps.find(a=>['app.wayfinder','com.thorwayfinder.app'].includes(a.id));
  const guide={Accents:'Favors vivid colors.',Artwork:'Samples the center.',Edges:'Samples the outer edges.',Scene:'Averages each half.'};
  const page=menu('Joystick lighting',[
    ['Follow top screen',n=>{p.lights=!p.lights;save();lightMenu(n,parent);syncLights(true);},p.lights?'On':'Off'],
    ['Brightness',n=>{p.lightLevel=p.lightLevel>=100?10:(Math.floor(p.lightLevel/10)+1)*10;save();lightMenu(n,parent);syncLights(true);},p.lightLevel+'%'],
    ['Color mode',n=>{p.lightSingle=!p.lightSingle;save();lightMenu(n,parent);syncLights(true);},p.lightSingle?'One color':'Left & right'],
    ['Preview left and right',()=>syncLights(true),'Sample window'],
    ['Color source',n=>{
      p.lightRegion=lightRegions[(lightRegions.indexOf(p.lightRegion)+1)%lightRegions.length];
      save();lightMenu(n,parent);syncLights(true);
    },p.lightRegion],
    ...(wayfinder?[['Open Wayfinder',()=>{close();launch(wayfinder);},'External apps']]:[]),
    ...(companion?[['Open AmbiAnalog',()=>{close();launch(companion);},'External apps']]:[])
  ],parent,i,guide[p.lightRegion]+' Tracks the top screen in Cartigan only. '+(p.lights?lightStatus:'Preview works with lighting off.'));
  page.onLightStatus=()=>lightMenu(focus,parent);
}
function idle(i=0){
  const loop=(key,list,n)=>{p[key]=list[(list.indexOf(p[key])+1)%list.length];preferences();idle(n);};
  menu('During a game',[
    ['Game artwork',n=>{
      if(p.companionGallery){p.companionGallery=false;p.companionFace='Gallery';}
      loop('companionFace',['Spotlight','Cartridge','Gallery'],n);
    },p.companionGallery?'Gallery':p.companionFace],
    toggle('Details and shortcuts','gameTools',idle),
    toggle('Dim idle lower screen','idleDim',idle),
    ['Idle level',n=>loop('idleLevel',dimLevels,n),p.idleLevel+'%'],
    ['Idle delay',n=>loop('idleDelay',dimSeconds,n),p.idleDelay+' seconds'],
    toggle('Spin artwork','companionSpin',idle),
    ['Fade to black',n=>loop('blackAfter',fadeMinutes,n),
      p.blackAfter?p.blackAfter+' min after dim':'Off'],
    ['Styles by system',n=>artSystems(()=>idle(n)),Object.keys(p.companionSystems).length+' custom']
  ],()=>hardware(9),i,'Idle level dims only the lower picture. Artwork shifts every 20 seconds while dimmed. Tap once to wake.');
}
// Test one input without entering the bindings editor. Only Android can
// report whether firmware forwarded a physical key or it was already mapped.
let keyProbe=null;
let aynActive=false;
function aynOptions(index=0){
  const state=aynActive?'Connected':'Off';
  const page=menu('AYN button',[
    ['Android Accessibility',()=>send('aynSetup'),state],
    ['Assign a spare button',()=>send('learn',{value:'quick'}),'Top controls'],
    ...(aynActive?[['Restore stock button',()=>send('aynRestore'),'Turn off']]:[])
  ],()=>hardware(4),index,
  'To enable AYN, select Android Accessibility and turn on Cartigan · AYN, volume & sleep. AYN opens controls on top only. Press AYN or B to close. Key events stay on this device. Firmware may take priority.');
  page.onAynState=()=>aynOptions(0);
}
function stopKeyTest(cancel=true){
  if(!keyProbe)return;
  const {timer}=keyProbe;
  keyProbe=null;
  clearTimeout(timer);
  if(cancel&&native)send('cancelTestKey');
}
function finishKeyTest(status,cancel=false){
  if(!keyProbe)return;
  const {index}=keyProbe;
  const labels={filtered:'Cartigan captured AYN',detected:'Button detected',mapped:'Already mapped to Quick panel',
    timeout:'No button detected',cancelled:'Test cancelled',simulated:'Simulated input only'};
  if(!Object.prototype.hasOwnProperty.call(labels,status))return;
  stopKeyTest(cancel);
  hardware(index,labels[status]);
}
function testKey(index){
  const cancel=()=>finishKeyTest('cancelled',true);
  const copy=native?'Press the AYN button once within 10 seconds. Any button Android forwards can register. B cancels. Your mappings stay unchanged.':
    'Simulation only. Tap AYN on the preview controller or press M within 10 seconds. The browser cannot test Thor hardware.';
  menu('Test AYN button',[],cancel,0,copy);
  buttons[0].children[0].textContent='Cancel test';
  keyProbe={index,timer:setTimeout(()=>finishKeyTest('timeout',true),native?12000:10000)};
  if(native)send('testKey');
}
// Preview only changes the viewport guide. Keep drafts out of autosaves.
let calibration=null;
function setInset(value){
  document.documentElement.style.setProperty('--tv-inset',value+'vmin');
}
function endCalibration(){
  if(!calibration)return;
  calibration=null;
  delete document.documentElement.dataset.tvCalibration;
  setInset(p.tvInset);
}
function adjustInset(step){
  const value=calibration.value+step;
  calibration.value=step===0?(value+1)%7:Math.min(6,Math.max(0,value));
  setInset(calibration.value);
  buttons[0].querySelector('small').textContent=calibration.value+'%';
}
function calibrateTV(index){
  const exit=()=>hardware(index);
  menu('TV safe area',[
    ['Safe area',()=>adjustInset(0),p.tvInset+'%'],
    ['Save',()=>{p.tvInset=calibration.value;save();exit();}]
  ],exit,0,'Percent of the shorter screen edge. ← → adjust · A cycle · B cancel');
  calibration={value:p.tvInset};
  sheet.children[0].classList.add('tv-calibration');
  document.documentElement.dataset.tvCalibration='true';
  buttons[0].querySelector('small').setAttribute('aria-live','polite');
}
function startupRow(){
  if(native)return [['Display report',()=>send('displayReport'),'Refresh rate & WebView']];
  return simulator?[['Display report',n=>window.parent.previewStartup?.(buttons[n]),'Preview Native Home']]:[];
}
function hardware(i=0,result=''){
  menu('Displays & controls',[
    ['Layout',()=>choose('Layout',['auto','handheld','tv'],'display',()=>hardware()),layoutHint()],
    toggle('Dual screens','panel',hardware),['Map buttons',bindings],toggle('3D screen labels','labels',hardware),
    native?['AYN button',()=>aynOptions(),aynActive?'Connected':'Setup']:
      ['Assign AYN / shortcut button',()=>send('learn',{value:'quick'}),'Quick panel'],
    ['Test AYN button',testKey,result||(native?'No changes':'Simulation only')],
    ['Restore lower display',n=>{p.panel=true;preferences();hardware(n);}],['Joystick lighting',()=>lightMenu()],['Swap screens',swapScreens,tv()?'Unavailable on TV':p.swapped?'Folders above':'Folders below'],['During a game',()=>idle(),p.idleDim?p.idleLevel+'%':'Off'],
    ['TV safe area',calibrateTV,p.tvInset+'%'],
    toggle('TV controller guide','tvGuide',hardware),
    ...startupRow()
  ],()=>settings('Displays & controls'),i,'Quick opens on the top screen. If the AYN test fails, use a spare button. DS and 3DS release the lower screen by default.');
  refreshDisplay=()=>hardware(focus,result);
  sheet.children[0].onAynState=refreshDisplay;
}
function bindings(){
  menu('Map a control',['a','b','x','y','l','r','l2','r2','start','select','l3','r3','left','right','up','down','swap','reset'].map(value=>[value==='reset'?'Restore defaults':value.toUpperCase(),()=>send('learn',{value})]),()=>hardware(2));
}
function services(){menu('Connected services',[
  ['Local achievement book',()=>send('book'),'Import JSON'],['Session credentials',()=>service('keys')],['RetroAchievements dashboard',()=>service('ra')],
  ['Open Steam Link',()=>service('steamlink')],['Forget session keys',()=>service('forget')]
],()=>settings('Connected services'),0,'Find SteamGridDB covers, Steam search and Discord sharing in title details. Credentials stay in memory.');}
const companionFaces=['Spotlight','Cartridge','Gallery'];
function titleFace(name){
  return companionFaces.includes(name)?name:'';
}
// Omitting a timer means inherit. Explicitly choosing zero keeps dimmed art visible.
const spinRates=[50,75,100];
function titleStyle(style){
  const out={face:titleFace(style?.face),still:style?.still===true};
  if(dimSeconds.includes(style?.delay))out.delay=style.delay;
  if(dimLevels.includes(style?.level))out.level=style.level;
  if(fadeMinutes.includes(style?.blackAfter))out.blackAfter=style.blackAfter;
  if(spinRates.includes(style?.spinRate))out.spinRate=style.spinRate;
  if(typeof style?.startBlack==='boolean')out.startBlack=style.startBlack;
  if(!out.still&&style?.spin===true)out.spin=true;
  return out.face||out.still||out.spin||out.spinRate||out.delay!=null||out.level!=null||out.blackAfter!=null||out.startBlack!=null ? out : null;
}
function validArtSystem(key){
  return typeof key==='string'&&key.length<=64&&key.trim()===key&&!!key&&
    !/[\\/\x00-\x1f]/.test(key)&&!Object.hasOwn(Object.prototype,key)&&key!=='prototype';
}
function artSystems(back,selected){
  const names=Routes.artworkSystems();
  const active=new Set(['Android']);
  for(const {system} of roms)if(validArtSystem(system)){names.add(system);active.add(system);}
  for(const system of Object.keys(p.companionSystems))names.add(system);
  const sorted=Array.from(names).sort((a,b)=>Number(active.has(b))-Number(active.has(a))||
    Routes.platform(a).localeCompare(Routes.platform(b)));
  const rows=sorted.map(system=>{
    const saved=p.companionSystems[system];
    return [Routes.platform(system),()=>systemEditor(system,()=>artSystems(back,system)),
      saved?.startBlack?'OLED black':saved?saved.face||'Custom':'Default'];
  });
  const page=menu('Styles by system',rows,back,Math.max(0,sorted.indexOf(selected)),
    'Single-screen games use these settings. A title’s own choices take priority.');
  page.libraryChanged=()=>artSystems(back,sorted[focus]);
}
function systemEditor(system,back,index=0){
  const owner=p;
  const style=p.companionSystems[system]||{face:'',still:false};
  const change=(patch,n)=>{
    if(owner!==p||sheet.children[0]!==page)return;
    const clean=titleStyle({...style,...patch});
    if(clean)p.companionSystems[system]=clean;
    else delete p.companionSystems[system];
    save();systemEditor(system,back,n);
  };
  const rows=artRows(style,change,null);
  rows.push(['Reset for this system',()=>{
    if(owner!==p||sheet.children[0]!==page)return;
    delete p.companionSystems[system];save();back();
  }]);
  const page=menu(Routes.platform(system)+' artwork',rows,back,index,
    'Keeps game and screen choices unchanged. Default timers follow During a game.');
}
function companionForTitle(id,system){
  const base=p.companionSystems[system];
  const style=p.companionTitles[id];
  const fallback=p.companionGallery?'Gallery':titleFace(p.companionFace)||'Spotlight';
  return {...base,...style,face:style?.face||base?.face||fallback,
    still:!!(style?.still||(!style?.spin&&base?.still))};
}
// A rescan can select a neighbor behind a still-open menu. Even a matching
// game ID can point at a different document URI after a folder change.
function sameTitleTarget(a,b){
  return !!b&&a.id===b.id&&a.uri===b.uri&&a.system===b.system;
}
function titleMenu(t,refresh,title,rows,parent,index,description){
  const owner=p;
  function valid(){
    if(owner!==p||sheet.children[0]!==page)return false;
    if(sameTitleTarget(t,current()))return true;
    // Consume a queued confirmation on Back, never on the replacement game.
    menu('Library changed',[],close,0,'Select the title again to continue.');
    return false;
  }
  const guarded=rows.map(([label,action,hint])=>[label,n=>{if(valid())action(n);},hint]);
  const page=menu(title,guarded,parent,index,description);
  page.libraryChanged=()=>{
    if(!valid()||!refresh||(current()===t&&refresh!==switchPeanuts))return;
    // Same file, new row objects. Rebind the sheet to the fresh entries.
    const n=focus;
    refresh(current());
    highlight(n);
  };
  return page;
}
function companionEditor(t,index=0){
  const style=p.companionTitles[t.id]||{face:'',still:false};
  const change=(patch,n)=>{
    const next=titleStyle({...style,...patch});
    if(next)p.companionTitles[t.id]=next;
    else delete p.companionTitles[t.id];
    save();companionEditor(t,n);
  };
  const base=p.companionSystems[t.system]||{};
  const rows=artRows(style,change,base);
  rows.push(['System defaults',()=>systemEditor(t.system,()=>{
    const fresh=current();
    if(sameTitleTarget(t,fresh))companionEditor(fresh,rows.length-2);
    else close();
  }),Routes.platform(t.system)]);
  rows.push(['Reset for this title',()=>{delete p.companionTitles[t.id];save();details();}]);
  titleMenu(t,companionEditor,'Companion style',rows,details,index,t.title+
    (p.idleDim?' · Only for single-screen play.':' · Auto dim is off. Enable it in During a game to use timers.'));
}
function artRows(style,change,base){
  const rows=['',...companionFaces].map(face=>[
    face||(base?'Use system style':'Use default style'),n=>change({face},n),
    face===style.face?(!face&&base?.face?base.face:'Selected'):''
  ]);
  // A title may opt into motion when its system is still. The master
  // Spin artwork, power and accessibility settings always take precedence.
  const nextMotion=style.still?{still:false,spin:!!base}:
    style.spin?{spin:false}:{still:true};
  const label=style.still?'Still':style.spin?'Spin':base?.still?'System · Still':base?'Follow system':'Default';
  rows.push(['Artwork motion',n=>change(nextMotion,n),label]);
  function option(key,label,values,format,defaultValue){
    const value=style[key];
    // The final choice clears this override without resetting other options.
    const hint=value==null?(base?'System · ':'Default · ')+format(base?.[key]??defaultValue):format(value);
    rows.push([label,n=>change({[key]:values[values.indexOf(value)+1]},n),hint]);
  }
  option('spinRate','Rotation speed',spinRates,v=>v+'%',100);
  option('delay','Dim after',dimSeconds,s=>s+' sec',p.idleDelay);
  option('level','Idle level',dimLevels,v=>v+'%',p.idleLevel);
  option('blackAfter','Fade to black',fadeMinutes,m=>m?m+' min after dim':'Off',p.blackAfter);
  const choices=base?.startBlack?[false,true]:[true,false];
  option('startBlack','Start in OLED black',choices,v=>v?'On':'Off',false);
  return rows;
}
// A turn belongs to this Details sheet only. Use the guarded menu button
// for touch and controller input so a library rescan invalidates both paths.
let inspectionSerial=0;
function details(){
  const t=current();if(!t)return library();
  const artOwner=p;
  const rows=[['Launch',()=>{close();act('open');}],['Choose artwork',()=>Extras.artwork(t,{
    menu,field,service,details,native,say,draw,valid:()=>p===artOwner&&current()===t
  })],
    ['Search Steam',()=>service('steam',t)],['Share to Discord',()=>service('discord',t)]];
  rows.push([p.pins.includes(t.id)?'Unpin shortcut':'Pin to home',()=>{
    if(p.pins.includes(t.id))p.pins=p.pins.filter(id=>id!==t.id);
    else if(p.pins.length>=3)return say('Unpin a shortcut first');
    else p.pins.push(t.id);
    save();close();rebuild();
  }]);
  const state=p.dual[t.id];
  rows.push(['Lower screen for this title',()=>{
    if(typeof state!=='boolean')p.dual[t.id]=true;
    else if(state)p.dual[t.id]=false;
    else delete p.dual[t.id];
    save();details();
  },typeof state!=='boolean'?'Inherit':state?'Release to game':'Show cover']);
  if(t.system!=='Android'){
    const saved=p.later.includes(t.id);
    rows.push([saved?'Remove from Play later':'Save for later',()=>{
      if(!roms.includes(t)){close();return say('Library changed. Select the game again.');}
      p.later=saved?p.later.filter(id=>id!==t.id):p.later.concat(t.id);
      save();close();rebuild();
      say(saved?'Removed from Play later':'Saved to Play later');
    }]);
  }
  rows.push(['Collections',()=>organize(t)]);
  if(!query)rows.push(['Folder settings',()=>customize()]);

  if(t.system!=='Android')rows.splice(1,0,[t.system+' defaults',()=>player(t),routes.label({system:t.system})],['Launch this game with',()=>routes.title(t,details),routes.label(t)]);
  if(t.system!=='Android'){
    rows.splice(3,0,['Try another emulator',()=>routes.trial(t,details,(choice,confirmPlayer)=>{
      if(artOwner!==p||paused||locked||!ready)return;
      if(!sameTitleTarget(t,current()))return menu('Library changed',[],close,0,'Select the title again to continue.');
      close();
      launch(current(),choice,confirmPlayer);
    }),'Once']);
    if(native&&t.system==='Switch')rows.splice(4,0,
      ['Peanuts Native',()=>switchPeanuts(t),peanutMatch(matchedSwitchId(t)).hint]);
    rows.push(['Play together',()=>together(t),'Wi-Fi']);
    rows.push(['Show in ROM folder',()=>browseRomFolders(t),'Nearby games']);
    rows.push(['Scrape this game',()=>{
      if(artOwner!==p||paused||locked||!ready||!sameTitleTarget(t,current()))
        return say('Library changed. Select the game again.');
      scrapeBatch([current()]);
    },'Artwork & details']);
  }
  const meta=p.metadata[t.id];
  if(t.system!=='Android')rows.push(['Edit metadata title',()=>field('Display title',meta?.title||t.title,value=>{
    if(value)p.metadata[t.id]={...meta,title:value.slice(0,160),manual:true,source:'Manual'};
    else delete p.metadata[t.id];
    save();rebuild();details();
  },details,'Clear to use the filename again. Manual titles are protected during refresh.')]);
  rows.push([t.favorite?'Remove from Favorites':'Add to Favorites',()=>{close();act('favorite');}]);
  rows.push(['Game desk',()=>gameDesk(details),'Art & launch']);
  const style=companionForTitle(t.id,t.system);
  rows.push(['Companion style',()=>companionEditor(t),style.startBlack?'OLED black':style.face+(style.still?' · Still':'')]);
  if(native)rows.push(['Game manual',n=>gameManual(t,n),'PDF']);
  const inspect=paired(),turnIndex=t.system==='Android'?1:4;
  let rear=false;
  function printSide(){
    const uses=Number(p.plays[t.id])||0;
    const history=p.journalPrivate?'':uses+(uses===1?' launch':' launches')+' · '+Social.format(p.playtime[t.id]);
    previewScene({inspectKey:page.inspectKey,inspectId:t.id,rear,history:rear?history:''});
  }
  if(inspect)rows.splice(turnIndex,0,['Turn cartridge',()=>{
    rear=!rear;
    printSide();
  },'X']);
  const page=titleMenu(t,details,t.title,rows,close,0,[meta?.title,meta?.year,meta?.source].filter(Boolean).join(' · ')+(meta?' · ':'')+(t.path||t.system)+' · '+(Number(p.plays[t.id])||0)+' launches · '+Social.format(p.playtime[t.id])+' estimated');
  if(inspect){
    const button=buttons[turnIndex];
    page.inspectKey=String(++inspectionSerial);
    page.pad=key=>{
      if(key!=='x')return false;
      if(paired()&&!locked&&!paused&&!insertion)button.click();
      return true;
    };
    printSide();
  }
}
function together(t){
  const emufii=apps.find(a=>/^emufii\b/i.test(a.title));
  titleMenu(t,together,'Play together',[
    ['Same Wi-Fi room',()=>send('room',{title:t.title,id:t.id,system:t.system}),'Six digits'],
    ...(emufii?[['Open Emufii',()=>{close();launch(emufii);},'External app']]:[]),
    ['Launch normally',()=>{close();launch(t);}]
  ],details,0,'Choose the same title, version and region. The room checks title and platform. Use the emulator’s own multiplayer menu to connect.');
}
let manualSerial=0;
function gameManual(t,returnIndex){
  const owner=p,session=profileSession;
  const matches=()=>owner===p&&session===profileSession&&sameTitleTarget(t,current());
  const leave=()=>{
    if(!matches())return close();
    details();
    highlight(returnIndex);
  };
  const title=t.title+' · '+t.system;
  function confirmRemoval(){
    const keep=()=>show('status');
    titleMenu(t,null,'Remove manual?',[
      ['Keep manual',keep],['Remove copy',()=>show('remove')]
    ],keep,0,title+' · Only Cartigan’s private copy will be removed. Your original PDF stays in place.');
  }
  function show(action){
    if(!native||!matches()||paused||!ready||locked)return;
    let ticket='',attached=false;
    // The file picker can trigger a same-title apps refresh on return.
    // Keep this page and its request alive while titleMenu checks the target.
    const page=titleMenu(t,null,'Game manual',[
      ['Choose PDF',()=>request('choose'),'Up to 32 MB'],
      ['Remove copy',()=>{if(!ticket&&attached)confirmRemoval();},'Checking…']
    ],leave,0,title);
    const status=page.querySelector('p');
    status.setAttribute('aria-live','polite');
    function update(message){
      status.textContent=title+' · '+message;
      buttons[0].setAttribute('aria-disabled',String(!!ticket));
      buttons[1].setAttribute('aria-disabled',String(!!ticket||!attached));
      buttons[1].querySelector('small').textContent=ticket?'Please wait':attached?'Attached':'No manual';
    }
    function request(value){
      if(ticket||!matches()||sheet.children[0]!==page||paused||!ready||locked)return;
      ticket=Date.now()+'-'+(++manualSerial);
      update(value==='choose'?'Choose a PDF for your private offline copy.':
        value==='remove'?'Removing the offline copy…':'Checking for a manual…');
      send('manual',{id:t.id,system:t.system,uri:t.uri||'',value,ticket});
    }
    page.manualReply=result=>{
      if(!ticket||result?.ticket!==ticket||result.id!==t.id||result.system!==t.system||
        !matches()||sheet.hidden||sheet.children[0]!==page||
        typeof result.attached!=='boolean'||typeof result.busy!=='boolean')return;
      attached=result.attached;
      if(!result.busy)ticket='';
      const hint=attached?'Open Quick → Game manual on the lower screen while playing. Choosing another PDF replaces this copy.':
        'Choose a PDF to keep a private offline copy on this device.';
      update(result.busy?(result.message||'Please wait…'):[result.message,hint].filter(Boolean).join(' '));
    };
    request(action);
  }
  show('status');
}
let playerRequest=0;
const routes=Routes.create({
  profile:()=>p,roms:()=>roms,apps:()=>apps,native,menu,field,save,say,
  audit:token=>send('launcherAudit',{value:token}),
  request:(system,callback)=>{
    // Returning to the same console must not consume the previous Android reply.
    const waiting=sheet.children[0],owner=p,token=String(++playerRequest);
    const finish=result=>{
      if(pending!==finish||sheet.children[0]!==waiting||p!==owner)return;
      if(result?.token!=null&&result.token!==token)return;
      if(result&&!Array.isArray(result)&&result.system!==system)return;
      pending=null;
      clearTimeout(timer);
      callback(result);
    };
    const timer=setTimeout(()=>finish(null),5000);
    waiting.onExit=()=>clearTimeout(timer);
    pending=finish;
    try{send('candidates',{system,value:token});}catch(e){finish(null);}
  }
});
const mapping=routes.resolve;
function player(t){routes.system(t.system,details);}
// Observe only wholesale menu replacement. Rebuilding the same panel for
// a toggle must not reparent two WebViews or restart the notification listener.
let panelOnTop=false,topRequest=null,topSerial=0;
const liveMenus=new Set(['Appearance','Change theme','Wallpaper playback','Scene studio','Motion studio','Display studio']);
function menuCoversHome(){
  return !sheet.hidden&&!liveMenus.has(sheet.getAttribute?.('aria-label'));
}
function syncBackdrop(){
  const stop=paused||!!idleClock?.active||menuCoversHome();
  window.pauseHome?.(stop);
  Themes.pause?.(stop);
}
const quickVisible=()=>!sheet.hidden&&!!sheet.querySelector('section.cq,section.cq-inbox,section.cq-keys');
function closeQuick(){
  // The upper screen can be revoked during search. Dismiss every Quick view
  // before returning the original window to the lower display.
  if(quickVisible())close();
  releaseTop();
}
// Confirm the matching DOM state before Android requests its compositor fence.
// A pending close can run one JS frame before the native bridge hides the view.
window.confirmQuickFrame=ticket=>{
  if(ticket){
    if(topRequest?.ticket!==ticket||!topRequest.attached||!quickVisible())return false;
    topRequest.masked=true;
  }else if(topRequest||quickVisible())return false;
  document.documentElement.removeAttribute('data-quick-transfer');
  return true;
};
function releaseTop(){
  const req=topRequest;
  if(!req)return;
  if(req.masked)document.documentElement.setAttribute('data-quick-transfer','');
  topRequest=null;
  clearTimeout(req.timer);
  send('quickSurface',{open:false,ticket:req.ticket});
}
function requestTop(index,state){
  if(topRequest)return topRequest.attached;
  if(paused||handoff||locked||insertion)return false;
  const ticket=String(++topSerial);
  const req=topRequest={ticket,index,state,attached:false,moves:[]};
  req.timer=setTimeout(()=>finishTop(ticket,false),2000);
  send('quickSurface',{open:true,ticket});
  return false;
}
function finishTop(ticket,ok){
  const req=topRequest;
  if(!req||req.ticket!==ticket)return;
  if(!ok||paused||handoff||locked||insertion){
    if(req.attached)closeQuick();else releaseTop();
    if(!paused&&!handoff&&!locked)say('Quick panel needs the top display');
    return;
  }
  if(req.attached)return;
  clearTimeout(req.timer);
  req.attached=true;
  hub.quick(req.index,req.state);
  // Only this ticket owns the queued moves. Use the same rail and grid
  // navigation as a live press, without dispatching through Home again.
  const panel=sheet.children[0];
  if(topRequest!==req||!panel?.showKey)return;
  for(const key of req.moves){
    if(!panel.pad(key,focus))hub.navigate(key,focus);
  }
  req.moves.length=0;
}
if(typeof MutationObserver!=='undefined'){
  let previousPreview='[null,null]', covered=false;
  new MutationObserver(()=>{
    if(!paused)updateMusic();
    const open=quickVisible();
    // A menu replacement produces multiple mutations. Only pause or wake
    // the underlying scene once, after the final surface has settled.
    const next=menuCoversHome();
    if(covered!==next){covered=next;syncBackdrop();}
    const nextPreview=JSON.stringify([loungePreview(),tourSession&&!sheet.hidden?sheet.children[0]?.dataset?.step:null]);
    const quickChanged=open!==panelOnTop,previewChanged=nextPreview!==previousPreview;
    if(!quickChanged&&!previewChanged)return;
    previousPreview=nextPreview;
    panelOnTop=open;
    if(native&&quickChanged&&!open)releaseTop();
    if(simulator&&quickChanged)window.parent.quickSurface?.(open);
    if(paired()&&groups.length&&!paused&&!insertion){
      if(native)send('scene',heroData());
      else if(simulator&&previewChanged)window.parent.showPanel?.(heroData(),true,p.swapped,false,p.display);
    }
  }).observe(sheet,{childList:true,attributes:true,attributeFilter:['hidden']});
}
function standby(back){
  Standby.show({menu,send,back,focus:()=>focus});
}
function consoleControls(back,i=0){
  menu('Console controls',[
    ['Sleep & standby',n=>standby(()=>consoleControls(back,n)),Standby.label()],
    ['Audio DSP',n=>Tones.show({menu,send,say,back:()=>consoleControls(back,n),focus:()=>focus}),Tones.label()],
    ['Volume in other apps',n=>volumeOptions(()=>consoleControls(back,n)),volumeLabel()],
    ['Joystick lighting',n=>lightMenu(0,()=>consoleControls(back,n)),p.lights?'On':'Off'],
    ['Android settings',()=>{close();send('settings');},'System'],
    ...startupRow()
  ],back,i);
}
const hub=Hub.create({
  standby,
  saveMusic:()=>{updateMusic(true);save();},
  quickMotion:()=>!paused&&!document.hidden&&p.animated&&transitionMode()!=='Off'&&canAnimateLaunch(),
  consoleControls,field,searchLibrary,games:()=>roms.concat(apps),playTitle:launch,quickFolders:()=>moving?null:{items:groups,key:group()?.key},musicRoom,requestTop,tv,paired,docked:()=>docked,highlight,profile:()=>p,apps:()=>apps,menu,send,close,preferences,native,say,settings:(key,parent)=>settings(({1:"Appearance",7:"Device setup"})[key],parent),service,lounge,library});
function recent(id){
  p.plays[id]=(Number(p.plays[id])||0)+1;p.recent=[id,...p.recent.filter(x=>x!==id)].slice(0,50);save();rebuild();
  if(native)clearTimeout(cardTimer);
}
async function boot(){
  if(virtualRenderer||p.eco||display19Read().still||p.boot==='Off')return;
  locked=true;
  const name=p.boot==='Shuffle'?Motion.boots[Math.floor(Math.random()*(Motion.boots.length-2))]:p.boot;
  opening={name,at:Date.now()};
  try{
    syncOpening();
    Sound.play('boot');
    await Motion.boot(name,opening.at,screenRole());
  }finally{
    locked=false;
    opening=null;
    syncOpening();
  }
}
function syncOpening(){
  if(!groups.length||!p.panel||tv())return;
  if(simulator)window.parent.showPanel?.(heroData(),true,p.swapped,tv(),p.display);
  if(native&&!paused)send('scene',heroData());
}
// The live stage chooses when its artwork is ready. Match its clock even if
// the Android UI thread delivered this message a few frames late.
let receiver=null;
function hideReceiver(){
  if(!receiver)return;
  receiver.remove();
  receiver=null;
}
function showReceiver(data){
  if(!seat||receiver||!paired()||paused||document.hidden||!canAnimateLaunch())return;
  const [token,width,at]=JSON.parse(data);
  if(!token||token!==insertion||!Number.isSafeInteger(width)||width<1||width>8192||
      !Number.isSafeInteger(at))return;
  const elapsed=Date.now()-at;
  if(elapsed<0||elapsed>=1100)return;
  const panel=document.createElement('div');
  panel.className='slot-receiver';
  panel.setAttribute('aria-hidden','true');
  Motion.seatLight(panel,width,!p.swapped,(el,frames)=>
    el.animate(frames,{duration:1100,delay:-elapsed,fill:'forwards'}));
  document.body.append(panel);
  receiver=panel;
}
window.addEventListener?.('resize',hideReceiver);
document.addEventListener?.('visibilitychange',hideReceiver);
matchMedia('(prefers-reduced-motion:reduce)').addEventListener?.('change',hideReceiver);
async function insert(t){
  if(!paired()||matchMedia('(prefers-reduced-motion:reduce)').matches)return Motion.launch({...t,style:p.style});
  clearTimeout(cardTimer);
  insertion='slot-'+Date.now()+'-'+(++launchCount);
  return new Promise(resolve=>{
    seat?.(false);
    const finish=done=>{
      if(seat!==finish)return;
      hideReceiver();clearTimeout(timer);seat=null;resolve(done);
    };
    const timer=setTimeout(()=>finish(false),2600);
    seat=finish;
    syncOpening();
  });
}
function canAnimateLaunch(){
  return !virtualRenderer&&p.motion&&!p.eco&&!display19Read().still&&!matchMedia('(prefers-reduced-motion:reduce)').matches;
}
async function launch(t,trial=null,confirmPlayer=null,peanut=null){
  if(wakeClock())return;
  if(locked||paused||handoff)return;
  if(!t)return library();
  const owner=p;
  const issue=!peanut&&routes.launchIssue(t,trial);
  if(issue)return say(issue);
  Motion.clear();
  const revision=displayRevision;
  const origin=t!==current()?{home,query,key:group()?.key,id:current()?.id,profile:p}:null;
  // Player lounge and pinned shortcuts need the same folder policy in every motion mode.
  const source=origin?groups.findIndex(g=>g.titles.includes(t)):folder;
  if(source<0)return say('Library changed · select the game again');
  const screen=p.folders[groups[source].key]?.screen;
  let submitted=false;
  locked=true;Sound.play('launch');
  try{
    if(origin)go(source,t.id);
    if(canAnimateLaunch()){
      if(origin)await new Promise(resolve=>setTimeout(resolve,270));
      if(revision!==displayRevision)return;
      if(t===current()&&!matchMedia('(prefers-reduced-motion:reduce)').matches){
        const seated=await insert(t);
        if(revision!==displayRevision||seated===false){
          insertion='';
          if(!paused){draw();say('Launch interrupted · try again');}
          return;
        }
      }
    }
    if(paused||document.hidden||p!==owner)return;
    if(!sameTitleTarget(t,current()))return say('Library changed · select the game again');
    // The selected player may have disappeared during cartridge insertion.
    if(confirmPlayer&&!confirmPlayer())return;
    if(native){
      clearTimeout(cardTimer);
      send('card',{id:t.id,title:t.title,system:t.system});
      const options=peanut?{pkg:peanut.pkg,dual:mapping(peanut.entry||{system:'Peanuts Native'}).dual}:
        {...mapping(t),...trial};
      if(screen==='Cover'||screen==='Release')options.dual=screen==='Release';
      if(typeof p.dual[t.id]==='boolean')options.dual=p.dual[t.id];
      if(!options.dual&&(p.companionTitles[t.id]||p.companionSystems[t.system]))
        options.companion=companionForTitle(t.id,t.system);
      if(peanut&&!peanut.entry)send('launchPeanut',{id:t.id,titleId:peanut.titleId,...options},origin);
      else {
        const target=peanut?.entry||t;
        send('launch',{id:t.id,uri:target.uri,system:target.system,...options},origin);
      }
    }
    else {if(insertion)await new Promise(resolve=>setTimeout(resolve,320));if(revision!==displayRevision)return;recent(t.id);say('Preview only  ·  '+t.title);}
    submitted=true;
  }finally{
    if(!submitted||!native||paused||document.hidden){
      insertion='';
      if(!submitted&&origin)restoreLaunch(origin);
      else if(!paused)draw();
    }
    locked=!!handoff;
  }
}
// Preserve the grid position across pages and clamp only on a short final page.
function jumpPage(page,folders){
  if(home!==folders||!paired()||!sheet.hidden||moving||tourSession)return;
  if(carousel()||view()==='shelf')return;
  const {size}=Catalog.layout(p,tv(),home);
  const position=home?folder:selected;
  const length=home?groups.length:items.length;
  const old=Math.floor(position/size);
  if(!Number.isInteger(page)||page<0||page*size>=length||page===old)return;
  const next=Math.min(page*size+position%size,length-1);
  if(home){
    folder=next;
    items=group().titles;
    selected=0;
  }else selected=next;
  Sound.play('page');
  draw(page>old?'next':'prev');
}
window.act=(action,i)=>{
  if(wakeClock())return;
  if(topRequest&&!topRequest.attached){
    if(action==='quick')releaseTop();
    return;
  }
  leaveDock();
  if(handoff||paused)return;
  if(action==='swap'&&!locked){if(!tv())Sound.play('page');return swapScreens();}
  Sound.unlock();
  if(locked){Motion.skip();return;}
  const t=current();
  if(action==='folderPage'||action==='gamePage')return jumpPage(i,action==='folderPage');
  if(moving){
    if(action==='folder'||action==='open')return endMove(i??folder,true);
    if(action==='prev'||action==='next')return navigate(action);
    return endMove(folder,false);
  }
  if(action==='open'&&!home)return launch(t);
  if(action==='pin')return launch(pinned[i]);
  if(['prev','next'].includes(action))return navigate(action);
  const pocket=home&&(action==='folder'||action==='open')&&
    isGridFolder(groups[wrap(i??folder,groups.length)]);
  const animate=(pocket||action==='home'&&!query&&!home)&&unfolds();
  if(pocket)Sound.play(animate?'unfold':'folder');
  else if(action==='home')Sound.play(animate?'fold':'back','close');
  else Sound.play(({quick:'quickOpen',select:'move',folder:'folder',favorite:'favorite',pinFolder:'favorite'})[action]||'open');
  switch(action){
    case 'select':selected=wrap(i,items.length);draw(null,true);break;
    case 'home':root();break;
    case 'folder':case 'open':go(i??folder);break;
    case 'editFolder':
      folder=wrap(i,groups.length);items=group().titles;selected=0;draw();customize();break;
    case 'custom':customize();break;
    case 'pinFolder':pinFolder();break;
    case 'view':
      if(home)layoutMenu(tv(),0,close);
      else{setFolder({view:view()==='shelf'?'grid':'shelf'});Motion.transition(transitionMode(),'open');}
      break;
    case 'favorite':
      if(!t)break;
      p.favorites=t.favorite?p.favorites.filter(x=>x!==t.id):p.favorites.concat(t.id);
      save();rebuild();break;
    case 'details':details();break;
    case 'settings':settings();break;
    case 'ribbon':{
      const id=Ribbon.ids(p)[i];
      if(id&&home&&paired()&&sheet.hidden&&p.ribbonOn&&!tourSession)toolActions[id](close);
      break;
    }
    case 'quick':hub.quick();break;
    case 'media':hub.media();break;
    case 'connectLibrary':if(native&&home&&!roms.length&&sheet.hidden)scrapeMenu();break;
    case 'library':library();break;
    case 'search':searchLibrary();break;
    case 'android':close();go(groups.findIndex(g=>g.key==='android'));if(!native)say('Installed apps appear on Android');break;
  }
};
// The lower WebView can be in a non-focusable Presentation. Keep a logical
// selection there and mirror it to DOM focus when the platform allows it.
let dockCursor=null;
const dockSelector={ribbon:'.home-ribbon',pin:'.ld-pins'};
const dockTarget=node=>node?.closest?.('#home .home-ribbon button,#home .ld-pins button');
function restoreDock(){
  if(!dockCursor)return;
  const {kind,index,pin,tool}=dockCursor;
  const ribbon=kind==='ribbon';
  if(!sheet.hidden||moving||(ribbon&&(!home||!paired()||!p.ribbonOn)))return leaveDock();
  // A refreshed library or reordered ribbon can put a different action
  // under the same DOM node. Follow the chosen shortcut, never its slot.
  const next=ribbon?Ribbon.ids(p).indexOf(tool):pinned.findIndex(t=>sameTitleTarget(pin,t));
  if(next<0){
    menu('Shortcut changed',[],close,0,ribbon?'Choose a tool again from your shortcuts.':'Choose a game again from your updated library.');
    return;
  }
  markDock(kind,next,next!==index);
}
function dockLabel(label){
  const sr=document.querySelector('#home .ld-sr');
  if(sr&&sr.textContent!==label)sr.textContent=label;
}
function leaveDock(blur=true){
  const prior=dockCursor;
  dockCursor=null;
  if(prior){
    prior.row.removeAttribute('data-dock-focus');
    prior.row.removeAttribute('data-pin-title');
    prior.target.removeAttribute('data-dock-key');
    document.getElementById('home').removeAttribute('data-dock-active');
    if(blur)dockLabel(home?group()?.label||'':current()?.title||'Empty folder');
  }
  if(blur)dockTarget(document.activeElement)?.blur();
}
function markDock(kind,index,focusKey){
  const row=document.querySelector(dockSelector[kind]);
  const target=row?.querySelectorAll('button')[index];
  if(!target||!target.getClientRects().length){leaveDock();return false;}
  const pin=kind==='pin'?pinned[index]:null;
  const tool=kind==='ribbon'?Ribbon.ids(p)[index]:null;
  // Expand pins only for controller navigation. A touch must not shift
  // its own hit target between pointerdown and click.
  const caption=!!pin&&(focusKey||!!dockCursor?.caption);
  const scroll=pin&&focusKey&&(tv()||window.innerWidth<300);
  if(row!==dockCursor?.row){
    leaveDock(false);
    document.getElementById('home').setAttribute('data-dock-active',kind);
  }else if(dockCursor.target!==target){
    dockCursor.target.removeAttribute('data-dock-key');
  }
  // The home renderer can reuse this row after clearing its attributes.
  if(!row.hasAttribute('data-dock-focus'))row.setAttribute('data-dock-focus','');
  dockCursor={kind,index,pin,tool,row,target,caption};
  if(caption)row.setAttribute('data-pin-title',pin.title);
  const animate=focusKey&&transitionMode()!=='Off'&&canAnimateLaunch();
  target.setAttribute('data-dock-key',animate?'motion':'');
  if(focusKey){
    const previous=dockTarget(document.activeElement);
    if(previous&&previous!==target)previous.blur();
    target.focus({preventScroll:true});
    if(scroll)target.scrollIntoView({block:'nearest',inline:'nearest'});
  }
  dockLabel(target.getAttribute('aria-label'));
  return true;
}
document.addEventListener('focusin',e=>{
  const target=dockTarget(e.target);
  if(target&&sheet.hidden){
    // focus() fires synchronously. Avoid measuring and painting the row twice.
    if(target!==dockCursor?.target)markDock(target.dataset.act,Number(target.dataset.index),false);
  }else if(dockCursor)leaveDock(false);
});
document.addEventListener('pointerdown',e=>{
  if(dockCursor&&!dockTarget(e.target))leaveDock();
},true);
function dockPad(key){
  if(dockCursor){
    const {kind,index}=dockCursor;
    const top=kind==='ribbon';
    if(key==='left'||key==='right'){
      const count=document.querySelector(dockSelector[kind])?.querySelectorAll('button').length;
      if(count&&markDock(kind,wrap(index+(key==='left'?-1:1),count),true))Sound.play('move');
      return true;
    }
    // Holding a stick against the edge must not repeat into the opposite row.
    if(key===(top?'up':'down'))return true;
    leaveDock();
    if(key==='a'){act(kind,index);return true;}
    if(key==='b'||key===(top?'down':'up')){Sound.play('back');return true;}
    return false;
  }
  const top=key==='up';
  if(top?!(home&&paired()&&p.ribbonOn):key!=='down'||!pinned.length)return false;
  const {cols,size}=Catalog.layout(p,tv(),home);
  const pos=home?folder:selected, total=home?groups.length:items.length;
  const strip=carousel()||view()==='shelf';
  const last=Math.min(size-1,total-1-(pos-pos%size));
  if(!strip&&(top?pos%size>=cols:Math.floor(pos%size/cols)<Math.floor(last/cols)))return false;
  const count=top?Ribbon.ids(p).length:pinned.length;
  const index=Math.round((strip ? .5 : pos%cols/(cols-1))*(count-1));
  if(!markDock(top?'ribbon':'pin',index,true))return false;
  Sound.play('move');
  return true;
}

function input(key){
  if(wakeClock())return;
  if(!ready)return;
  activatePlayback();
  PocketPull.stop();
  if(topRequest&&!topRequest.attached){
    // Until Android attaches Quick, Home or Settings is still underneath.
    // Never pass confirm through to an app, or replay it on an unseen tile.
    if(key==='quick'||key==='b')releaseTop();
    else if(key==='mappingChanged')save();
    else if(['up','down','left','right','l','r'].includes(key)&&topRequest.moves.length<4){
      topRequest.moves.push(key);
    }
    return;
  }
  if(handoff||paused)return;
  if(keyProbe){
    if(!native&&key==='quick')finishKeyTest('simulated');
    else if(['a','start','b'].includes(key))finishKeyTest('cancelled',true);
    return;
  }
  if(simulator&&window.parent.handleAynInput?.(key))return;
  if(Duo.handle(key))return;
  if(key==='swap'&&!locked){leaveDock();return swapScreens();}
  if(key==='mappingChanged'){save();return;}
  Sound.unlock();
  if(locked){Motion.skip();return;}
  if(sheet.hidden&&!moving&&!tourSession&&dockPad(key))return;
  if(/^ribbon[1-4]$/.test(key)){
    if(sheet.hidden&&home&&paired()&&!moving&&p.ribbonOn)act('ribbon',Number(key.at(-1))-1);
    return;
  }
  if(key==='hub'){
    if(!moving&&sheet.hidden&&!tourSession){Sound.play('open');consoleHub();}
    else if(sheet.children[0]?.classList?.contains?.('deck20'))back();
    return;
  }
  if(key==='tour'&&simulator){
    if(!sheet.hidden||moving||opening||handoff||paused||insertion)return;
    Sound.play('open');tour();return;
  }
  if(key==='scenes'&&simulator){
    if(tourSession&&!sheet.hidden)return say('Finish setup to open Scene studio');
    if(moving)return say('Finish arranging your folders first');
    if(sheet.hidden){Sound.play('open');sceneStudio(close);}
    else if(sheet.querySelector('h2')?.textContent==='Scene studio')close();
    else say('Go back to your library to open scenes');
    return;
  }
  if(key==='quick'){
    if(tourSession&&!sheet.hidden)return;
    if(!sheet.hidden){
      Sound.play('back');
      (sheet.children[0]?.dismissQuick||close)();
    }else{Sound.play('quickOpen');hub.quick();}
    return;
  }
  if(!sheet.hidden){
    if(calibration&&focus===0&&(key==='left'||key==='right')){
      Sound.play('move');adjustInset(key==='left'?-1:1);return;
    }
    if(ThorKeys.handle(key))return;
    if(sheet.children[0]?.pad?.(key,focus))return;
    if(hub.navigate?.(key,focus,highlight))return;
    if(Social.navigate?.(key,focus,highlight))return;
    if(sheet.children[0]?.classList.contains?.('studio-grid')&&(key==='l'||key==='r')){
      sheet.querySelector('.studio-next')?.click();return;
    }
    if(sheet.children[0]?.classList.contains?.('studio-grid')&&(key==='down'||key==='up')){
      const col=focus<4?focus%2:Math.min(1,focus-4);
      const row=(focus<2?0:focus<4?1:2)+(key==='down'?1:-1);
      Sound.play('move');highlight(2*wrap(row,3)+col);return;
    }
    if(key==='b'){Sound.play('back');back();}
    else if(key==='a'||key==='start')buttons[focus]?.click();
    else if(['up','down','left','right','l','r'].includes(key)){
      if(groupStarts.length && (key==='l'||key==='r')){
        const to=key==='r'?groupStarts.find(n=>n>focus)??groupStarts[0]:
          [...groupStarts].reverse().find(n=>n<focus)??groupStarts.at(-1);
        Sound.play('move');highlight(to);return;
      }
      const step=sheet.children[0]?.classList.contains?.('hub')&&matchMedia('(min-aspect-ratio:1/1)').matches?2:1;
      Sound.play('move');highlight(focus+({up:-step,down:step,left:-1,right:1,l:-5,r:5}[key]));
    }
    return;
  }
  if(['up','down','left','right'].includes(key))return navigate(key);
  if(key==='l'||key==='r')return navigate(key==='l'?'prev':'next');
  if(moving){if(key==='a'||key==='b')endMove(folder,key==='a');return;}
  if(key==='l2'||key==='r2'){
    const by=key==='l2'?-1:1;
    if(home)return navigate(by<0?'prev':'next');
    // Panel shortcuts open from Home. In a grid, skip them in both directions
    // so returning from a panel cannot strand the user in the previous folder.
    for(let step=1;step<groups.length;step++){
      const target=wrap(folder+step*by,groups.length);
      if(isGridFolder(groups[target]))return act('folder',target);
    }
    return;
  }
  if(key==='b'){if(!home)act('home');return;}
  const action={a:home?'folder':'open',x:home?'pinFolder':'favorite',y:home?'custom':'details',start:'settings',select:'search',l3:'android',r3:'view'}[key];
  if(action)act(action);
}
window.receive=(type,data,session)=>{
  // Imported artwork and game details belong to the profile that requested
  // them, even if the new profile has the same ROM IDs.
  if(session!=null&&session!==profileSession&&
     (type==='playtime'||type==='departed'||type==='launchFailed'||
      type==='metadata'||type==='artSaved'||type==='scrapeRun'||type==='wallpaper'))return;
  try{
    switch(type){
      case 'scrapeRun':if(native)scrapeUpdate(data);break;
      case 'updates':{
        if(!native)break;
        const state=JSON.parse(data);
        if(!state||typeof state!=='object'||Array.isArray(state))break;
        updateInfo=state;
        const screen=sheet.children[0];
        if(!sheet.hidden&&screen?.refreshUpdates)screen.refreshUpdates();
        else if(updateInfo.notify&&updateInfo.ready&&!paused&&!insertion)say('Cartigan '+updateInfo.ready+' ready · Settings → System');
        break;
      }
      case 'quickReady':if(native)finishTop(data,true);break;
      case 'quickDenied':if(native)finishTop(data,false);break;
      case 'aynState':
        if(native&&(data==='on'||data==='off')&&aynActive!==(data==='on')){
          aynActive=data==='on';
          if(!sheet.hidden)sheet.children[0]?.onAynState?.();
        }
        break;
      case 'sleepState':
        if(native&&Standby.accept(data)&&!sheet.hidden)sheet.children[0]?.onStandby?.();
        break;
      case 'audioDsp':
        if(native&&Tones.accept(data)&&!sheet.hidden)sheet.children[0]?.onDsp?.();
        break;
      case 'volumeScope':
        if(native&&['off','pending','on'].includes(data)&&volumeScope!==data){
          volumeScope=data;
          if(!sheet.hidden)sheet.children[0]?.onVolumeScope?.();
        }
        break;
      case 'keyboardState':{
        const match=native&&/^(missing|unknown|off|enabled|selected):([01])$/.exec(data);
        if(!match)break;
        const lower=match[2]==='1';
        if(keyboardState===match[1]&&keyboardLower===lower)break;
        keyboardState=match[1];
        keyboardLower=lower;
        if(!sheet.hidden)sheet.children[0]?.onKeyboardState?.();
        break;
      }
      case 'keyTest':if(native)finishKeyTest(data);break;
      case 'homePressed':if(!wakeClock())homePressed();break;
      case 'homeState':{
        const changed=homeState!==data;
        homeState=data;
        if(changed && !sheet.hidden)homeStatus?.();
        break;
      }
      case 'alertCount':hub.alertCount(data);break;
      case 'tileStates':hub.states?.(data);break;
      case 'stageHub':
        if(data&&paired()&&home&&!moving&&!locked&&!paused&&!handoff&&!opening&&sheet.hidden&&!tourSession&&data===group()?.key)input('hub');
        break;
      case 'stageTurn':{
        const page=sheet.children[0];
        if(!sheet.hidden&&page?.inspectKey&&page.inspectKey===data)page.pad('x');
        break;
      }
      case 'stageTap':if(paired()&&!moving&&!locked&&!paused&&sheet.hidden&&current()?.id===data)act('open');break;
      case 'stageSkip':if(!wakeClock()&&opening)Motion.skip();break;
      case 'stageSlot':showReceiver(data);break;
      case 'stageSeated':if(data===insertion&&seat){seat(true);Sound.play('seat');};break;
      case 'metadata':{
        const m=JSON.parse(data);
        if(typeof m.title==='string'&&romIndex.has(m.id)&&!p.metadata[m.id]?.manual){
          p.metadata[m.id]=m;queueImport();
        }
        break;
      }
      case 'dual':case 'dock':displayChanged(type,data==='true');break;
      case 'input':input(data);break;
      case 'roomReady':{
        if(locked||paused||handoff)break;
        const t=roms.find(g=>g.id===data);
        if(t){close();launch(t);}else say('Select the game again');
        break;
      }
      case 'lightStatus':
        if(native&&typeof data==='string'&&data!==lightStatus){
          lightStatus=data;
          if(!sheet.hidden)sheet.children[0]?.onLightStatus?.();
        }
        break;
      case 'palette':{
        if(!native||!/^#[0-9a-f]{6},#[0-9a-f]{6}$/i.test(data))break;
        const [left,right]=data.split(',');
        say((p.lightSingle?'One color':'Left  ·  Right')+'   ·   '+(p.lights?lightStatus:'Preview only'));
        const swatches=document.createElement('div');
        swatches.style.cssText='height:1.2em;border-radius:1em;margin:.4em;background:linear-gradient(90deg,'+left+' 49%,white 49%,white 51%,'+right+' 51%)';
        toast.append(swatches);break;
      }
      case 'profile':{
        wakeClock();
        // Android has already switched storage. Block writes from both the old
        // profile and any partially applied replacement until the grid is ready.
        ready=false;
        clearTimeout(cardTimer);
        clearTimeout(importBatch?.timer);
        importBatch=null;
        close();
        // Android sends the index separately. Never draw the old library
        // under new settings while it is being read. Same-session refreshes
        // and the portable preview keep their current library and art index.
        if(native&&(session==null||session!==profileSession)){
          profileSession=session??0;
          profileInfo={};
          roms=[];
          peanutFiles.clear();
          romIndex.clear();
          pending=null;
          if(handoff){handoff=null;insertion='';locked=false;}
        }
        coverEpoch++;
        failedCovers.clear();
        const profile=JSON.parse(data);
        if(!profile||typeof profile!=='object'||Array.isArray(profile))throw new Error('Invalid profile');
        load(profile);
        return true;
      }
      case 'profileInfo':{
        if(!native||session!==profileSession)break;
        const match=/^(local|external|fallback)\|([01])\|([01])\|([01])(?:\|([1-9][0-9]{0,18}))?$/.exec(data);
        if(!match)break;
        profileInfo={location:match[1],blocked:match[2]==='1',indexBlocked:match[3]==='1',linked:match[4]==='1',previous:match[5]};
        if(!sheet.hidden)sheet.children[0]?.onProfileInfo?.();
        break;
      }
      case 'roms':case 'apps':{
        if(type==='roms'&&session!=null&&session!==profileSession)break;
        const list=JSON.parse(data).filter(x=>typeof x?.title==='string'&&typeof x.system==='string'&&typeof x.id==='string'&&typeof x.uri==='string');
        if(type==='roms'){
          roms=list.filter(t=>t.system!=='Android');
          // A rescan can replace an adjacent image without changing the ROM ID.
          coverEpoch++;
          failedCovers.clear();
          romIndex.clear();
          peanutFiles.clear();
          for(const t of roms){
            if(t.system==='Peanuts Native'){
              const id=Routes.switchId(t);
              if(id)peanutFiles.set(id,peanutFiles.has(id)?null:t);
            }
            romIndex.set(t.id,t);
            if(native&&!t.hasArt)delete p.covers[t.id];
          }
        }else{
          peanutBuilds=list.filter(t=>t.system==='Android'&&t.id===t.uri&&Routes.peanutFamily(t.id)&&
            (t.peanuts===true||Routes.peanuts().slice(0,2).includes(t.id)));
          apps=list.filter(t=>!t.shortcutOnly);
        }
        // Installed apps can arrive before the SD profile. Keep the list
        // for the first rebuild without drawing a provisional game shelf.
        if(!ready)break;
        flushImport(importBatch,'rescan');
        rebuild();
        if(type==='roms')Tour.refresh('scan');
        sheet.children[0]?.libraryChanged?.();break;
      }
      case 'manual':if(native&&session===profileSession)sheet.children[0]?.manualReply?.(JSON.parse(data));break;
      case 'peanutFolder':if(native)sheet.children[0]?.folderReady?.(JSON.parse(data));break;
      case 'launcherAudit':sheet.children[0]?.auditReady?.(JSON.parse(data));break;
      case 'candidates':if(pending)pending(JSON.parse(data));break;
      case 'battery':{
        // Accept the old numeric event as well as the Android snapshot.
        const state=JSON.parse(data);
        const level=typeof state==='number'?state:state?.level;
        const next=Number.isInteger(level)&&level>=0&&level<=100?level:-1;
        const active=next>=0&&state?.charging===true;
        if(next===battery&&active===charging)break;
        battery=next;
        charging=active;
        if(!ready||paused||insertion||!p.widgets.includes('Battery'))break;
        if(paired())syncOpening();
        else updatePower(document.querySelector('.ld-power'),battery,charging,
          !!p.motion&&!p.eco&&!display19Read().still);
        break;
      }
      case 'wallpaper':p.wallStamp=String(data);p.wallpaper='Custom';preferences();appearance(2);break;
      case 'artSaved':{
        if(data==='wallpaper'){window.receive('wallpaper',String(Date.now()));break;}
        const game=romIndex.get(data)||apps.find(app=>app.id===data);
        if(!game)break;
        game.hasArt=true;
        failedCovers.delete(game);
        const previous=p.covers[data];
        p.covers[data]=Math.max(Date.now(),Number.isSafeInteger(previous)?previous+1:0);
        queueImport(game);
        break;
      }
      case 'playtime':{
        const {id,seconds}=JSON.parse(data);
        if(typeof id==='string'&&Number.isFinite(seconds)&&seconds>0){
          const previous=Number(p.playtime[id])||0;
          p.playtime[id]=previous+seconds;save();
          if(!previous&&Object.keys(p.shelfSpecs).length)rebuild();
        }
        break;
      }
      case 'departed':{
        if(handoff&&handoff.token===data){
          const id=handoff.id;
          handoff=null;
          paused=true;
          if(id)recent(id);
        }
        break;
      }
      case 'launchFailed':{
        const [token,message]=JSON.parse(data);
        if(handoff&&handoff.token===token)recoverLaunch(message);
        break;
      }
      case 'pause':leaveDock();PocketPull.stop();if(topRequest)closeQuick();if(keyProbe)finishKeyTest('cancelled',true);seat?.(false);clearTimeout(cardTimer);paused=true;wakeClock();Sound.setPaused?.(true);flushImport(importBatch);Sound.cancelFolder();window.pauseHome?.(true);Themes.pause?.(true);Sound.configure({music:false},true);Motion.skip();break;
      case 'resume':{
        const abandoned=handoff?.origin;
        handoff=null;paused=false;syncBackdrop();insertion='';locked=false;
        armClock();updateMusic(true);Sound.setPaused?.(false);
        if(ready){restoreLaunch(abandoned);flushImport(importBatch);}
        break;
      }
      case 'error':if(insertion&&!handoff){seat?.(false);insertion='';locked=false;draw();}Sound.play('error');say(data);break;
      case 'storageWarning':{
        const alert=document.getElementById('save-alert');
        if(native&&alert){alert.textContent=data;alert.hidden=!data;}
        break;
      }
      case 'status':say(data);break;
    }
  }catch(e){
    if(type==='profile'){
      // Parser or display exceptions may include private profile values.
      ready=false;
      say('Could not load the profile. Changes will not be saved.');
      return false;
    }
    console.error(e);say('Could not read '+type);
  }
};
document.addEventListener('keydown',e=>{
  if(Duo.active||ThorKeys.physical(e))return;
  if(e.ctrlKey||e.metaKey||e.altKey||e.isComposing)return;
  if(e.target.type==='range'&&e.target.closest('.page-strip')&&e.key==='Enter'){
    e.preventDefault();e.target.blur();return;
  }
  if(e.target.type==='range'&&e.target.closest('.page-strip')){
    if(['ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Home','End','PageUp','PageDown'].includes(e.key))return;
  }else if(e.target.tagName==='INPUT'&&!['Enter','Escape'].includes(e.key))return;
  // Tab can reach independent controls outside the controller focus array.
  if(e.key==='Enter'&&e.target.closest?.('.deck-bank,.cq-banks button,.cq-recent-key,.cq-folder-key,.settings-header button,.home-ribbon button,.folder-pages button,.ld-tools button,.ld-pins button,.drawer-rail')){
    if(e.repeat)e.preventDefault();
    return;
  }
  const key=/^[1-4]$/.test(e.key)?'ribbon'+e.key:({h:'hub',w:'swap',m:'quick',arrowup:'up',arrowdown:'down',arrowleft:'left',arrowright:'right',enter:'a',escape:'b',x:'x',y:'y',s:'start','/':'select',q:'l',e:'r',v:'r3','[':'l2',']':'r2'})[e.key.toLowerCase()];
  if(key){e.preventDefault();if(!e.repeat||['up','down','left','right'].includes(key))input(key);}
});
// Long press or secondary click to edit an unselected folder with touch or a mouse.
const surface=document.getElementById('home');
PocketPull.bind({
  canStart:opening=>paired()&&home===opening&&!moving&&sheet.hidden&&!locked&&!handoff&&!paused&&!tourSession,
  clearHold,open:index=>act('folder',index),
  motion:()=>transitionMode()!=='Off'&&canAnimateLaunch(),
  close:()=>act('home')
});
let hold,origin,blockClickUntil=0;
function clearHold(){clearTimeout(hold);origin=null;}
function editTile(target){
  if(!home||moving||locked||!sheet.hidden)return false;
  const tile=target.closest('.ld-folder');
  if(!tile?.isConnected||!surface.contains(tile)||tile.closest('.flight-outgoing'))return false;
  PocketPull.stop();
  blockClickUntil=performance.now()+550;
  act('editFolder',Number(tile.dataset.index));
  return true;
}
document.addEventListener('pointerdown',e=>{
  clearHold();
  if(!e.isPrimary||e.button!==0)return;
  blockClickUntil=0;
  if(!home||!e.target.closest('.ld-folder'))return;
  origin=[e.clientX,e.clientY];
  hold=setTimeout(()=>editTile(e.target),520);
});
document.addEventListener('pointermove',e=>{
  if(origin&&Math.hypot(e.clientX-origin[0],e.clientY-origin[1])>10)clearHold();
});
for(const event of ['pointerup','pointercancel','visibilitychange'])document.addEventListener(event,clearHold);
document.addEventListener('contextmenu',e=>{if(editTile(e.target)||e.target.closest('.ld-folder'))e.preventDefault();});
document.addEventListener('click',e=>{
  if(e.detail&&surface.contains(e.target)&&performance.now()<blockClickUntil){e.preventDefault();e.stopImmediatePropagation();}
},true);
let touch;
document.addEventListener('touchstart',e=>{touch=e.touches[0];},{passive:true});
document.addEventListener('touchend',e=>{
  if(!touch||!sheet.hidden||!e.target.closest('.ld-tray'))return;
  const d=e.changedTouches[0].clientX-touch.clientX;
  const dy=e.changedTouches[0].clientY-touch.clientY;
  touch=null;
  if(Math.abs(d)>40&&Math.abs(d)>Math.abs(dy)){blockClickUntil=performance.now()+240;e.preventDefault();input(view()==='shelf'?(d>0?'left':'right'):(d>0?'l':'r'));}
},{passive:false});
if(!native && typeof navigator!=='undefined' && navigator.getGamepads){
  let last='',next=0,frame=null;
  const gamepad=()=>{
    // Embedded previews can expose the API but deny access.
    try{return Array.from(navigator.getGamepads()).find(g=>g?.mapping==='standard'&&g.connected!==false);}
    catch{return null;}
  };
  const controls=['b','a','y','x','l','r','l2','r2','select','start','l3','r3','up','down','left','right'];
  function stick(axes,offset){
    const x=axes[offset]||0,y=axes[offset+1]||0;
    if(Math.max(Math.abs(x),Math.abs(y))<=.6)return '';
    return Math.abs(x)>Math.abs(y)?(x>0?'right':'left'):(y>0?'down':'up');
  }
  const poll=time=>{
    frame=null;
    const pad=!document.hidden&&gamepad();
    if(pad){
      const axis=pad?.axes||[];
      const key=controls[pad?.buttons.findIndex(b=>b.pressed)]||
        stick(axis,0)||stick(axis,2);
      if(key&&(last!==key||time>next&&['up','down','left','right'].includes(key))){
        input(key);next=time+(key===last?125:360);
      }
      last=key;
      frame=requestAnimationFrame(poll);
    }
  };
  function syncPad(){
    if(frame!==null)cancelAnimationFrame(frame);
    last='';next=0;
    frame=!document.hidden&&gamepad()?requestAnimationFrame(poll):null;
  }
  window.addEventListener('gamepadconnected',syncPad);
  window.addEventListener('gamepaddisconnected',syncPad);
  document.addEventListener('visibilitychange',syncPad);
  syncPad();
}
if(simulator)window.playmatSettings=(id,system)=>{
  system=system||roms.find(t=>t.id===id)?.system||apps.find(t=>t.id===id)?.system;
  const style=companionForTitle(id,system);
  return {startBlack:style.startBlack===true,face:style.face,spinRate:style.spinRate??100,motion:!style.still&&p.companionSpin&&canAnimateLaunch(),delay:style.delay??p.idleDelay,level:style.level??p.idleLevel,blackAfter:style.blackAfter??p.blackAfter};
};
// Android already presents the loading panel. Do not configure system
// services or start music using an unconfirmed factory profile.
if(native)send('ready');
else {
  let profile={favorites:['demo2','demo5'],recent:['demo3','demo7']};
  try{
    let raw=localStorage.getItem('thorbit-r3');
    // In some browsers a file URL has a fresh storage area on reload.
    // Restore this tab's own saved copy for that exact file only.
    if(!raw&&typeof document.baseURI==='string'&&document.baseURI.startsWith('file:')){
      try{
        raw=sessionStorage.getItem('cartigan-reload:'+document.baseURI);
        if(raw&&typeof JSON.parse(raw)==='object')localStorage.setItem('thorbit-r3',raw);
      }catch{}
    }
    profile=JSON.parse(raw||localStorage.getItem('luma-r2'))||profile;
  }catch{}
  load(profile);
}
})();
