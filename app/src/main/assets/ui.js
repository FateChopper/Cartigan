(() => {
  const paths={
    edit:"M4 20l1-5L17 3l4 4L9 19l-5 1ZM14 6l4 4",
    more:"M5 12h.5m6.3 0h.5m6.2 0h.5",
    back:"M10 5l-7 7 7 7M3 12h18",
    shelf:"M3 8h3v8H3zM9 5h6v14H9zM18 8h3v8h-3z",
    cancel:"M5 5l14 14M19 5 5 19",
    place:"M4 12l6 6L21 6",
    media:'M3 5h18v14H3ZM10 9l5 3-5 3Z',
    quick:'M3 7h4m4 0h10M3 17h10m4 0h4M7 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0m6 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
    prev:"M15 5l-7 7 7 7",next:"M9 5l7 7-7 7",gamepad:"M8 6h8q4 0 5 5l1 6q-1 5-6-1H8q-5 6-6 1l1-6q1-5 5-5ZM6 11h4M8 9v4m7-1h.1m2-2h.1",
    keyboard:'M2 5h20v14H2zM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
    search:'M15.5 15.5 21 21M17.5 10.25a7.25 7.25 0 1 1-14.5 0 7.25 7.25 0 1 1 14.5 0',
    settings:'M10 2h4l.8 2.8 2.2 1 2.6-.9 2 3.5-2 2v3.2l2 2-2 3.5-2.6-.9-2.2 1L14 22h-4l-.8-2.8-2.2-1-2.6.9-2-3.5 2-2v-3.2l-2-2 2-3.5 2.6.9 2.2-1ZM15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0',
    android:'M3 4h7v7H3ZM14 4h7v7h-7ZM3 15h7v6H3ZM14 15h7v6h-7Z',
    folder:'M2 6q0-2 2-2h5l3 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2Z',
    all:'M3 6h18v12H3ZM6 3h12M6 21h12',
    favorite:'M12 21 3 12C-3 3 8 0 12 7c4-7 15-4 9 5Z',
    recent:'M3 12a9 9 0 1 0 3-6L3 9m0-5v5h5m4-2v6l4 2',
    play:'M7 4v16l13-8Z',tv:'M2 4h20v14H2ZM9 21h6'
  };
  const icon=(id,fill='none')=>`<svg aria-hidden="true" viewBox="0 0 24 24" fill="${fill}" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round" stroke-linecap="round"><path d="${paths[id]}"/></svg>`;
  const escape=v=>String(v??'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
  const mod=(i,n)=>(i%n+n)%n;
  const chips=(i,n)=>Array.from({length:Math.min(n,9)},(_,j)=>`<i class="${j===i-Math.max(0,Math.min(i-4,n-9))?'current':''}"></i>`).join('');
  const palette=['#2998f6','#ff507f','#a078ff','#12bda3','#e06c38','#5380e9','#e74a64','#21aec8','#8873ea','#579b55','#cd64aa','#158bb6'];
  window.folderTint=(color,index)=>/^#[a-f0-9]{6}$/i.test(color)?color:palette[index%palette.length];
  const mark='<img class="ld-orbit" src="brand.webp" alt="">';
  const printSeed=title=>{
    // Mix the suffix as well. Consecutive sequels should be recognizable
    // before a scraper has downloaded any cover images.
    let seed=17;
    for(const c of title) seed=(Math.imul(seed,31)+c.codePointAt(0))>>>0;
    return Math.imul(seed^(seed>>>16),0x9e3779b1)>>>0;
  };
  const hueOf = title => printSeed(title)%360;
  window.coverHue=hueOf;
  const printCode=title=>{
    const words=title.trim().split(/[\s&+\/:_-]+/,2);
    const letters=words.length===2?words.map(w=>Array.from(w)[0]):Array.from(words[0]).slice(0,2);
    return Array.from(letters.join('').toUpperCase()).slice(0,2).join('')||Array.from(title)[0]||'?';
  };
  const image=url=>url?`<img decoding="async" alt="" src="${escape(url)}">`:'';
  const countOf=n=>n.toLocaleString()+' '+(n===1?'title':'titles');
  // One perimeter shared by both displays, the dock and the focused shelf.
  // Units match ui.css's 10 × 11.1 em frame. A clockwise path presents
  // local -Y to the outside so all strips can use the same rolled lips.
  let cachedEdges;
  function packEdges(){
    if(cachedEdges)return cachedEdges;
    const path=[
      [.62,0,'top'],[8.92,0,'key'],[10,1.08,'right'],
      [10,10.48],[9.92,10.79],[9.69,11.02],[9.38,11.1,'base'],
      [.62,11.1],[.31,11.02],[.08,10.79],[0,10.48,'left'],
      [0,.62],[.08,.31],[.31,.08]
    ];
    const outline=path.map(([x,y])=>x+'em '+y+'em').join(',');
    const rails=path.map(([x,y,part],index)=>{
      const [u,v]=path[(index+1)%path.length],dx=u-x,dy=v-y;
      // A slight overlap joins adjacent rails at fractional densities.
      const width=(Math.hypot(dx,dy)+.036).toFixed(5);
      const angle=Math.atan2(dy,dx).toFixed(6);
      return `<span class="pack-edge${part?' pack-'+part:''}" style="left:${x}em;top:${y}em;width:${width}em;transform:rotateZ(${angle}rad) rotateX(90deg) translateX(-.018em)">${part?'<i></i>':''}</span>`;
    }).join('');
    cachedEdges=`<span class="ld-rim" style="clip-path:polygon(${outline})"></span>`+rails;
    return cachedEdges;
  }
  function packSerial(title,system){
    let code=0;
    for(const c of system+'\0'+title)code=(Math.imul(code,31)+c.codePointAt(0))>>>0;
    return 'CG · '+code.toString(16).padStart(8,'0').toUpperCase();
  }
  function sculpture({title,system='',art},solid=true){
    // Keep the front first so a shelf focus change leaves its artwork mounted.
    const strip=platformStrip(system);
    const body=solid?`<span class="ld-reverse">${mark}<span>CARTIGAN</span>
      <span class="ld-pins-gold"></span><small class="pack-code">${packSerial(title,system)}</small></span>${packEdges()}`:'';
    return `<span class="ld-model game-pack" aria-hidden="true" style="--hue:${hueOf(title)}">
      <span class="ld-cart">
        <span class="ld-label" data-system="${escape(system)}" style="--case-ink:${strip.ink}"><b>${strip.print}</b>
          <span class="ld-cover"><strong>${escape(title)}</strong>${image(art)}</span>
        </span><i></i><span class="pack-grip"></span>
      </span>${body}
    </span>`;
  }
  sculpture.serial=packSerial;
  sculpture.relabel=(model,system)=>{
    const label=model.querySelector('.ld-label');
    if(label.dataset.system===system)return;
    const strip=platformStrip(system);
    label.dataset.system=system;
    label.style.setProperty('--case-ink',strip.ink);
    label.querySelector('b').innerHTML=strip.print;
  };
  window.heroModel=sculpture;
  // Reuse the folder's actual cover order. A single game gets a panoramic
  // crop, while folders show the other inserts behind the moving cartridge.
  function showcase(featured,group){
    const extras=group?.key==='media'?window.mediaInserts.slice(1):
      (group?.samples||[]).slice(1,3).map(item=>item.art).filter(Boolean);
    const wings=extras.map(art=>`<i>${image(art)}</i>`).join('');
    return `<div aria-hidden="true" class="tv-scenery">
      <div class="tv-sky">${wings?'':image(featured.art)}</div>
      <svg viewBox="0 0 400 150" preserveAspectRatio="none">
        <path opacity=".35" d="M0 25Q70 115 206 56T400 36V150H0Z"/>
        <path opacity=".62" d="M0 68Q90 29 212 83T400 54V150H0Z"/>
        <path d="M0 69Q100 153 223 86T400 74V150H0Z"/>
        <path d="M0 48Q80 128 218 71T400 46" fill="none" stroke="white" opacity=".85" stroke-width="2"/>
      </svg>
      <div class="tv-inserts">${wings}</div>
    </div>`;
  }
  // Only the presentation name changes. Folder buttons and spoken actions
  // keep the saved name, including any edits made in Folder studio.
  window.collectionTitle=(key,name)=>key==='all'&&name==='All games'?'Game Library':name;
  function collectionCaption(group){
    const title=window.collectionTitle(group.key,group.label);
    const count=group.count;
    return `<div class="ld-collection"><strong dir="auto">${escape(title)}</strong>
      <b role="group" aria-label="${countOf(count)}">${count.toLocaleString()}</b></div>`;
  }
  function hero(item,group,tv=false){
    const title=group?group.label:item.title;
    const caption=group&&group.key!=='media'?collectionCaption(group):
      `<strong>${escape(title)}</strong><span>${group?'Gallery · Music · Video':escape(item.system)}</span>`;
    const featured=item||(tv&&group?.key==='media'
      ? {title,system:'Media',art:window.mediaInserts[0]}
      : {title,system:'Cartigan'});
    const scene=tv?showcase(featured,group):'';
    return `<aside class="ld-hero">
      <div class="ld-stage">${scene}${sculpture(featured)}</div>
      <div class="ld-info">${caption}</div>
      <button class="ld-hero-action" data-act="open" aria-label="${group?'Open':'Launch'} ${escape(title)}"></button>
    </aside>`;
  }
  // Silhouettes match the folder tabs. Unknown consoles retain a stable
  // ink by system and each missing cover has its own two-letter print.
  const caseInks=new Map([
    ['android',157],['three',348],['switch',6],['cast',24],
    ['ps2',222],['ds',194],['gb',275],['gba',248],['psp',216],['cube',259],['wii',194]
  ]);
  // The physical strip is narrow. Keep the original name in captions,
  // library metadata and launch routes. Use familiar abbreviations here.
  const shortNames=new Map([
    ['PlayStation Portable','PSP'],['Sony PlayStation Portable','PSP'],
    ['PlayStation 2','PS2'],['PlayStation 3','PS3'],['PlayStation','PS1'],
    ['Nintendo 3DS','3DS'],['Nintendo DS','NDS'],['Nintendo Switch','Switch'],
    ['Game Boy Advance','GBA'],['Game Boy Color','GBC'],['Nintendo 64','N64'],
    ['Master System','SMS'],['Peanuts Native','Peanuts'],['Virtual Boy','VB'],
    ['Neo Geo Pocket','NGP'],['PC Engine CD','PCE CD'],['ZX Spectrum','ZX'],
    ['Atari Jaguar','Jaguar'],['Amstrad CPC','CPC'],['ColecoVision','Coleco'],
    ['Intellivision','Intv'],['Pokémon Mini','Poké Mini'],['Game & Watch','G&W'],
    ['Sharp X68000','X68000'],['WonderSwan','WS'],['SuperGrafx','SGX'],
    ['Atari 2600','2600'],['Atari 5200','5200'],['Atari 7800','7800']
  ]);
  function platformStrip(system){
    const name=shortNames.get(system)||system;
    const kind=system==='Android'?'android':system==='Peanuts Native'?'switch':
      system==='Cartigan'?'all':pocketKind('system:'+name);
    const ink=caseInks.get(kind)??hueOf(system);
    const badge=name.length<=9&&name?pocketIcon(kind):'';
    return {ink,print:badge+'<span>'+escape(name)+'</span>'};
  }
  function gameCase({title,system='',art,favorite}){
    const strip=platformStrip(system);
    const monogram=printCode(title);
    return `<span class="ld-cart" data-platform="${escape(system)}" style="--case-ink:${strip.ink}" aria-hidden="true">
      <span class="ld-label">
        <b>${strip.print}</b>
        <span class="ld-cover"><strong>${escape(monogram)}</strong>${image(art)}</span>
      </span><i></i>
      <span class="shell-side rim-rear"></span>
      <span class="shell-side rim-t"></span><span class="shell-side rim-b"></span>
      <span class="shell-side rim-l"></span><span class="shell-side rim-r"></span>
      ${favorite?`<em>${icon('favorite','currentColor')}</em>`:''}</span>`;
  }
  function card(item,step,index,active,grid=false){
    const {title}=item;
    const front=grid?gameCase(item):sculpture(item,active);
    return `<button class="ld-slot ${active?'chosen':''}" data-id="${escape(item.id)}" style="--step:${step};--hue:${hueOf(title)}" data-act="${active?'open':'select'}" data-index="${index}" aria-label="${escape(title)}" aria-pressed="${active}">
    ${front}
    ${grid?`<span class="ld-caption"><span>${escape(title)}</span></span>`:''}</button>`;
  }
  // Solid pocket icons keep their silhouettes in narrow grid columns.
  const pocketGlyphs={
    // Screen apertures, buttons and disc trays are punched out of one ink.
    // Each platform keeps its own shape even when the folder is renamed.
    "switch": "M6.5 5H4a3.5 3.5 0 0 0-3.5 3.5v7A3.5 3.5 0 0 0 4 19h2.5Zm-3 3a1.5 1.5 0 1 0 .01 0ZM8 5h8v14H8Zm1.4 2v10h5.2V7Zm8.1-2H20q3.5 0 3.5 3.5v7Q23.5 19 20 19h-2.5Zm3 8a1.5 1.5 0 1 0 .01 0Z",
    "cast": "M5 2h14q1.65 0 2 1.8L23 17H1L3 3.8Q3.35 2 5 2Zm7 2a6.3 5.6 0 1 0 .01 0Zm0 1.85a4.2 3.75 0 1 0 .01 0ZM1 18.4h22v2q0 1.6-2 1.6H3q-2 0-2-1.6Zm3 .8v1.8h2v-1.8Zm4.5 0v1.8h2v-1.8Zm5 0v1.8h2v-1.8Zm4.5 0v1.8h2v-1.8Z",
    "ds": "M4 1h16q1 0 1 1v8.9H3V2q0-1 1-1Zm3.5 2v6h9V3ZM3 13h18v9q0 1-1 1H4q-1 0-1-1Zm4.5 1.8V21h9v-6.2Zm-2.4 1.5a1 1 0 1 0 .01 0Zm13.8.3a1 1 0 1 0 .01 0Z",
    "ps2": "M1 7 6 3h17l-5 4ZM1 8.5h17v6.7H1Zm1.8 1.9v1.7h8v-1.7Zm11.2 0v1.7h2.1v-1.7ZM3 16.5h15v4.2H3Zm1.3 1.2v1.6h3v-1.6Zm4.5 0v1.6h3v-1.6ZM19.4 8l3.6-2.9v8.3l-3.6 3Zm0 9.8 2.5-2v2.8l-2.5 2Z",
    "gba": "M3.6 5.5Q12 3 20.4 5.5 24 6.7 23.6 13l-.7 4.1q-.7 3-4.3 1.8L16 18H8l-2.6.9q-3.6 1.2-4.3-1.8L.4 13Q0 6.7 3.6 5.5Zm4 2V16h8.8V7.5ZM3.2 9v1.5H1.8v1.8h1.4v1.5H5v-1.5h1.4v-1.8H5V9Zm15.9 2.1a1.2 1.2 0 1 0 .01 0Zm2.1-2.6a1.2 1.2 0 1 0 .01 0Z",
    "gb": "M6 1h12q2 0 2 2v14q0 6-6 6H6q-2 0-2-2V3q0-2 2-2Zm.5 2.5v8h11v-8Zm1.1 10v1.6H6v1.8h1.6v1.6h1.8v-1.6H11v-1.8H9.4v-1.6Zm6.3 2a1.3 1.3 0 1 0 .01 0Zm3-1.8a1.3 1.3 0 1 0 .01 0Z",
    "all": "M4 7V5q0-2 2-2h12q2 0 2 2v2H4Zm-1 2h18q1 0 1 2v8q0 2-2 2H4q-2 0-2-2v-8q0-2 1-2Zm6 3v2h6v-2H9Z",
    "favorite": "M12 21C8.8 18.4 2 13.5 2 8.5 2 2.3 9.4 1.1 12 6c2.6-4.9 10-3.7 10 2.5 0 5-6.8 9.9-10 12Z",
    "recent": "M2 3.2 4.2 5.4A10 10 0 1 1 2.6 15l2.6-.9A7.3 7.3 0 1 0 6.1 7.3L8.8 10H2ZM11 7h2.3v4.6l3.3 2.2-1.2 2-4.4-3Z",
    "media": "M4 4h16q3 0 3 3v10q0 3-3 3H4q-3 0-3-3V7q0-3 3-3Zm5.5 3.2v9.6l7.2-4.8Z",
    "android": "M3 2h6q1 0 1 1v6q0 1-1 1H3q-1 0-1-1V3q0-1 1-1Zm12 0h6q1 0 1 1v6q0 1-1 1h-6q-1 0-1-1V3q0-1 1-1ZM3 14h6q1 0 1 1v6q0 1-1 1H3q-1 0-1-1v-6q0-1 1-1Zm12 0h6q1 0 1 1v6q0 1-1 1h-6q-1 0-1-1v-6q0-1 1-1Z",
    "psp": "M4 5h16q3.4 0 3.4 7T20 19H4Q.6 19 .6 12T4 5Zm2.1 2v10h11.8V7Zm-3 2.7v1.5H1.7v1.6h1.4v1.5h1.3v-1.5h1.3v-1.6H4.4V9.7Zm16.6 2a1 1 0 1 0 .01 0Zm1.5-2.4a1 1 0 1 0 .01 0Z",
    "cube": "M1 6 8 1h15l-6.5 5ZM1 7.4h15V22H1Zm2 3a1.1 1.1 0 1 0 .01 0Zm3.6 0a1.1 1.1 0 1 0 .01 0Zm3.6 0a1.1 1.1 0 1 0 .01 0Zm3.6 0a1.1 1.1 0 1 0 .01 0ZM3 16v2.5h4.8V16Zm6.2 0v2.5H14V16Zm8.2-8.8L23 3v14.5l-5.6 4Z",
    "wii": "M4 2h9v18H4Zm2.2 2v12h1.6V4Zm3.3 12v1.5H11V16ZM2 21h13v2H2Zm15-19h4q1 0 1 1v16q0 1-1 1h-4q-1 0-1-1V3q0-1 1-1Zm1.2 2v1.1h-1v1.5h1v1.2h1.5V6.6h1.1V5.1h-1.1V4Zm.8 6a1 1 0 1 0 .01 0Z",
    "gamepad": "M7 5h10c3 0 4 2 5 6l1 5c.8 4.3-3.2 5.4-5.4 2.6L15.5 16h-7l-2.1 2.6C4.2 21.4.2 20.3 1 16l1-5c1-4 2-6 5-6Zm-1 3v2H4v2h2v2h2v-2h2v-2H8V8Zm9 3a1.35 1.35 0 1 0 .01 0Zm3-3a1.35 1.35 0 1 0 .01 0Z"
  };
  const foldersByKey=new Map([['all','all'],['favorites','favorite'],['recent','recent'],['android','android'],['media','media'],['peanut-links','switch']]);
  const silhouettes=[
    ['three',/^(?:new)?(?:2|3)ds(?:xl)?$/],
    ['ds',/^nds(?:i|lite)?$|^ds(?:i|ixl|lite)?$|^ndsroms$/],
    ['switch',/^(?:switch(?:games|2)?|nsw|nx)$/],
    ['cast',/^(?:dc|dreamcast)$/],
    ['ps2',/^(?:ps2|playstation2)$/],
    ['psp',/^(?:psp|playstationportable)$/],
    ['cube',/^(?:gc|ngc|gamecube)$/],
    ['wii',/^wiiu?$/],
    ['gba',/^(?:gba|gameboyadvance)(?:sp)?$/],
    ['gb',/^(?:gbc?|gameboy(?:color)?)$/]
  ];
  function pocketKind(key){
    if(foldersByKey.has(key))return foldersByKey.get(key);
    if(!key.startsWith('system:'))return 'gamepad';
    const platform=key.slice(7).toLowerCase().replace(/[^a-z0-9]+/g,'')
      .replace(/^(?:nintendo|sony|sega)/,'').replace(/^n(?=[23]ds)/,'');
    return silhouettes.find(([,pattern])=>pattern.test(platform))?.[0]||'gamepad';
  }
  function pocketIcon(kind){
    if (kind === 'all' || kind === 'three') {
      return `<svg aria-hidden="true" data-pocket="${kind}" viewBox="0 0 40 40" fill="currentColor" fill-rule="evenodd"><path d="M6 3H34Q38 3 38 7V14Q38 18 34 18H6Q2 18 2 14V7Q2 3 6 3ZM7.5 7Q6 7 6 8.5V12.5Q6 14 7.5 14H32.5Q34 14 34 12.5V8.5Q34 7 32.5 7ZM6 22H34Q38 22 38 26V33Q38 37 34 37H6Q2 37 2 33V26Q2 22 6 22ZM12.5 26Q11 26 11 27.5V31.5Q11 33 12.5 33H27.5Q29 33 29 31.5V27.5Q29 26 27.5 26Z"/></svg>`;
    }
    return `<svg aria-hidden="true" data-pocket="${kind}" viewBox="0 0 24 24" fill="currentColor" fill-rule="evenodd"><path d="${pocketGlyphs[kind]}"/></svg>`;
  }
  // Use only internal, fixed silhouettes on both displays. A folder key is
  // never interpolated into SVG. The rear stamp always keeps the brand.
  window.folderEmblem=key=>{
    const kind=pocketKind(key||'all');
    return kind==='all'||kind==='three'?'':pocketIcon(kind);
  };
  window.folderPrint=game=>({code:printCode(game.title),hue:hueOf(game.title)});
  // The same three original covers are shared with the upper display. No
  // thumbnail requests or private library content are required for Media.
  const mediaArt=body=>'data:image/svg+xml;charset=utf-8,'+encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'+body+'</svg>');
  window.mediaInserts=Object.freeze([
    mediaArt('<rect width="64" height="64" fill="#ffbf72"/><circle cx="42" cy="18" r="10" fill="#fff9cb"/><path fill="#ff8353" d="M0 35 19 16 38 36 54 28 64 42H0Z"/><path fill="#117e88" d="M0 36 17 24 30 33 43 29 64 44v20H0Z"/><path fill="#63e5d1" d="M0 42h64v22H0Z"/><path fill="#fff7df" d="M0 46h20l-9 3H0Zm28 4 24-3-7 3Zm-8 6h18l-10 2Z"/>'),
    mediaArt('<rect width="64" height="64" fill="#ae98fb"/><circle cx="29" cy="31" r="26" fill="#21264e"/><path d="M9 30a20 20 0 0 1 17-19m23 21a20 20 0 0 1-17 19M15 28a15 15 0 0 1 9-11m19 17a15 15 0 0 1-9 11" stroke="#7480b4" stroke-width="2" fill="none"/><circle cx="29" cy="31" r="10" fill="#ff698e"/><circle cx="29" cy="31" r="3" fill="white"/>'),
    mediaArt('<rect width="64" height="64" fill="#339bfd"/><path fill="#165193" d="M0 6h64v13H0Z"/><path d="M0 17 8 8m6 9 8-9m6 9 8-9m6 9 8-9m6 9 8-9" stroke="white" stroke-width="6"/><path d="M27 24v28l23-14Z" fill="white"/>')
  ]);
  // Send generic art to the upper display, never the link ID or file paths.
  window.peanutInserts=['#098579','#2c78ce','#8059bd'].map(color=>({
    title:'Peanuts links',system:'Peanuts Native',
    art:mediaArt(`<rect width="64" height="64" fill="${color}"/>
      <circle cx="51" cy="53" r="36" fill="#fff" opacity=".12"/>
      <path d="M25 33l-4 4a9 9 0 0 0 13 13l9-9a9 9 0 0 0-2-14M39 31l4-4a9 9 0 0 0-13-13l-9 9a9 9 0 0 0 2 14M27 38l10-12"
        fill="none" stroke="white" stroke-width="5" stroke-linecap="round"/>`)
  }));
  const [photo,record,video]=window.mediaInserts;
  const mediaCover='<i class="ld-media-print" style="--tilt:0">'+image(photo)+'</i>';
  const mediaFan=[record,photo,video].map((art,i)=>
    `<i class="ld-media-print" style="--tilt:${i-1}">${image(art)}</i>`).join('');
  function folderTile({key,label,count,samples=[],color,pinned},index,active,step=0){
    
    const tint=/^#[a-f0-9]{6}$/i.test(color)?color:palette[index%palette.length];
    const kind=pocketKind(key);
    const artMode=document.documentElement.dataset.folderArt;
    if(artMode==='Cover')samples=samples.slice(0,1);
    // The hero draws the first game on top, in the centre of a three-card fan.
    const fan=samples.length>=3?[samples[1],samples[0],samples[2]]:samples;
    const media=artMode==='Cover'?mediaCover:mediaFan;
    const cards=artMode==='Off'?'':key==='media'?media:fan.map((game,k)=>{
      const offset=k-(Math.min(3,samples.length)-1)/2;
      return `<i style="--tilt:${offset};--hue:${hueOf(game.title)}">${escape(printCode(game.title))}${image(game.art)}</i>`;
    }).join('');
    return `<button class="ld-folder ${active?'chosen':''}" data-act="folder" data-id="${escape(key)}" data-index="${index}" style="--tint:${tint};--step:${step};--distance:${Math.abs(step)}"
      aria-label="${escape(label)}, ${key==="media"?"Gallery, Music and Video":countOf(count)}" aria-pressed="${active}">
      <span class="ld-file" aria-hidden="true"><span class="ld-back"></span><span class="ld-samples">${cards}</span>
      <span class="ld-pocket"><span class="ld-badge">${pocketIcon(kind)}</span><b>${count>=1000?(count/1000).toFixed(count<10000?1:0)+'k':count.toLocaleString()}</b></span>
      ${pinned?'<span class="ld-star">★</span>':''}</span>
      <span class="ld-caption">${escape(label)}</span>
    </button>`;
  }
  window.folderPreviewTile=(group,index)=>folderTile(group,index,false,0);
  function clock(){
    const d=new Date();
    const el=document.getElementById('ld-time');
    if(el) el.textContent=d.toLocaleTimeString([], {hour:'numeric',minute:'2-digit'});
    const date=document.getElementById('ld-date');
    if(date) date.textContent=d.toLocaleDateString([],{weekday:'short',month:'short',day:'numeric'});
  }
  // In dual mode the companion owns the clock and the model. The shared
  // drawing helpers must never start a second timer or alter its spin.
  let clockTimer=null,spinEnabled=false,suspended=false;
  function syncClock(){
    if(suspended||document.hidden||!(document.getElementById('ld-time')||document.getElementById('ld-date'))){
      if(clockTimer!==null)clearInterval(clockTimer);
      clockTimer=null;
      return;
    }
    clock();
    if(clockTimer===null)clockTimer=setInterval(clock,30000);
  }
  function syncHome(){
    const scene=document.querySelector('#home .ld[data-spin]');
    if(scene)scene.dataset.spin=String(!suspended&&!document.hidden&&spinEnabled);
    syncClock();
  }
  if(document.getElementById('home')){
    document.addEventListener('visibilitychange',syncHome);
    window.pauseHome=value=>{suspended=!!value;syncHome();};
  }
  const tool=(slot,action,name,label,shortcut='')=>`<button class="ld-tool ${slot}" data-act="${action}" aria-label="${name}" title="${name}${shortcut?' ('+shortcut+')':''}">${icon(label)}${shortcut?`<kbd>${shortcut}</kbd>`:''}</button>`;
  // Read-only hints mirror input(). The existing grid and pin buttons are the
  // only activation targets, so the guide never adds a second focus path.
  function tvFooter(shortcuts,group,game,moving){
    let keys;
    if(moving)keys=[['B','Cancel'],['A','Place']];
    else if(group)keys=[['Y','Customize'],['X',group.pinned?'Unpin':'Pin'],['A','Open']];
    else if(!game)keys=[['B','Back'],['A','Library']];
    else keys=[['Y','Details'],['X',game.favorite?'Unfavorite':'Favorite'],
      ['B','Back'],['A',game.system==='Android'?'Launch':'Play']];
    const legend=keys.map(([key,name])=>
      `<span data-key="${key}"><kbd>${key}</kbd>${name}</span>`).join('');
    return `<div class="tv-footer">${shortcuts}<div class="tv-guide" role="group"
      aria-label="Controller guide">${legend}</div></div>`;
  }
  function edges(top,game,moving,shelf,page,pages){
    const pager=pages>1?tool('west','prev','Previous page','prev','L')+
      tool('east','next','Next page','next','R')+`<span class="ld-page-counter">${page+1} / ${pages}</span>`:'';
    if(moving)return pager+tool('nw','home','Cancel move','cancel','B')+tool('se','folder','Place here','place','A');
    if(top)return pager+tool('nw','quick','Quick menu','quick')+tool('ne','search','Search with keyboard','keyboard','SEL')+
       tool('sw','settings','Settings','settings','START')+tool('se','custom','Customize','edit','Y');
    return pager+tool('nw','home','Back to folders','back','B')+tool('ne','quick','Quick menu','quick')+
      tool('sw','view',shelf?'Grid':'Shelf',shelf?'android':'shelf','R3')+
      (game?tool('se','details','Details','more','Y'):tool('se','library','Library settings','folder'));
  }

  // Never detach a visible tile or restart its CSS timeline when only focus changes.
  // Inert templates leave image loading to inserted nodes. For a changed source on
  // a retained node, swap the loaded bitmap only after the newest request decodes.
  const replacements=new WeakMap();
  function swapArt(el,url){
    const old=replacements.get(el);
    if(el.getAttribute('src')===url){if(old)replacements.delete(el);return;}
    if(old?.getAttribute('src')===url)return;
    const next=new Image();
    next.src=url;
    replacements.set(el,next);
    const commit=ok=>{
      if(replacements.get(el)!==next)return;
      replacements.delete(el);
      if(!el.isConnected)return;
      if(ok)el.setAttribute('src',url);
      else {window.coverResult?.(url,false);el.remove();}
    };
    next.decode().then(()=>commit(true),()=>commit(false));
  }
  function sync(el,src){
    if(el.nodeType===3){if(el.data!==src.data)el.data=src.data;return;}
    if(el.nodeType!==1)return;
    if(el.localName==='img'){
      swapArt(el,src.getAttribute('src'));
      return;
    }
    if(el.isEqualNode(src)&&!el.querySelector('img'))return;
    for(const a of Array.from(el.attributes))if(!src.hasAttribute(a.name))el.removeAttribute(a.name);
    for(const a of src.attributes)if(el.getAttribute(a.name)!==a.value)el.setAttribute(a.name,a.value);
    if(el.classList.contains('ld-tray')){
      const keep=new Map([...el.children].map(c=>[c.dataset.id,c]));
      let position=0;
      for(const tile of [...src.children]){
        const k=tile.dataset.id,prior=keep.get(k);
        if(prior){
          keep.delete(k);sync(prior,tile);
        }else el.append(tile);
        // Reorder only when grid contents changed. Shelves position cards by step.
        const target=prior||tile;
        if(el.classList.contains('ld-grid')&&el.children[position]!==target)el.insertBefore(target,el.children[position]);
        position++;
      }
      for(const tile of keep.values())tile.remove();
      return;
    }
    const before=[...el.childNodes], after=[...src.childNodes];
    for(let i=0;i<Math.max(before.length,after.length);i++){
      const a=before[i],b=after[i];
      if(!a)el.append(b);
      else if(!b)a.remove();
      else if(a.nodeName!==b.nodeName || (a.classList?.contains('ld-tray')!==b.classList?.contains('ld-tray')))a.replaceWith(b);
      else sync(a,b);
    }
  }
  function paint(host,markup){
    if(!host.firstElementChild){
      host.innerHTML=markup;
      const report=e=>{
        if(e.target.localName!=='img')return;
        window.coverResult?.(e.target.src,e.type==='load');
        if(e.type==='error')e.target.remove();
      };
      host.addEventListener?.('load',report,true);
      host.addEventListener?.('error',report,true);
      return;
    }
    const t=document.createElement('template');
    t.innerHTML=markup;
    const fresh=t.content.firstElementChild, old=host.firstElementChild;
    if(old.dataset.mode!==fresh.dataset.mode)old.replaceWith(fresh);
    else sync(old,fresh);
  }
  // A sliding window keeps the dots large even with hundreds of collections.
  function pageDots(page,pages,games=false){
    const noun=games?'Game':'Folder';
    const count=Math.min(5,pages);
    const start=Math.max(0,Math.min(page-2,pages-count));
    const dots=Array.from({length:count},(_,offset)=>{
      const index=start+offset;
      const label=`${noun} page ${index+1} of ${pages}`;
      return `<button data-act="${games?'gamePage':'folderPage'}" data-index="${index}" aria-label="${label}"
        title="${label}"${index===page?' aria-current="page"':''}></button>`;
    });
    return `<div role="group" class="folder-pages" aria-label="${noun} pages">${dots.join('')}</div>`;
  }
  // Full values remain in Shortcuts & widgets. Reserve room for device
  // indicators on a single screen before adding optional status text.
  function visibleWidgets(widgets,dual){
    const budget=typeof innerWidth==='number'?Math.max(1,Math.floor((innerWidth-100)/140)):4;
    let count=0;
    return widgets.filter(w=>['Battery','Clock','Date'].includes(w)?!dual:++count<=budget);
  }
  function refreshPairedWidgets(home,widgets,extras){
    if(!Object.keys(extras).length)return true;
    const names=visibleWidgets(widgets,true),row=home.querySelector('.ld-status');
    if(row?.childElementCount!==names.length)return false; // Width changed the layout.
    for(let i=0;i<names.length;i++){
      const name=names[i];
      if(name==='Count')continue; // The folder or title count is fixed within a grid.
      const node=row.children[i],text=String(extras[name]??'');
      if(node.textContent!==text)node.textContent=text;
    }
    return true;
  }
  // Paired artwork lives in the other WebView. Keep the rendered tiles
  // and their animations alive while the selection stays on this page.
  function moveFocus(home, top, focus, cols, rows, title, tint) {
    const grid = home.firstElementChild?.querySelector('.ld-grid');
    if (!grid || +grid.dataset.cols !== cols || +grid.dataset.rows !== rows) return false;
    const previous = grid.querySelector('.chosen');
    const next = grid.querySelector('[data-index="'+focus+'"]');
    if (!previous || !next) return false;
    for (const tile of [previous, next]) {
      const active = tile === next;
      tile.classList.toggle('chosen', active);
      tile.setAttribute('aria-pressed', String(active));
      if (!top) tile.dataset.act = active ? 'open' : 'select';
    }
    if (top) grid.closest('.ld-workspace').style.setProperty('--tint', tint);
    home.querySelector('.ld-sr').textContent = title;
    return true;
  }
  // Small sets use discrete targets. A long catalogue is always one scrub away.
  function pageStrip(page,pages){
    return `<div class="page-strip">
      <input type="range" min="1" max="${pages}" step="1" value="${page+1}" aria-label="Game page">
      <output>${page+1} / ${pages}</output>
    </div>`;
  }

  function bindStrip(home,items,size,page,pages){
    const slider=home.querySelector('.page-strip input');
    if(!slider)return;
    const output=slider.nextElementSibling;
    slider.value=String(page+1);
    slider.oninput=()=>{
      const active=home.querySelector('.ld-grid .ld-slot.chosen');
      const offset=(Number(active?.dataset.index)||0)%size;
      const first=items[Math.min(items.length-1,(slider.valueAsNumber-1)*size+offset)];
      output.textContent=slider.value+' / '+pages;
      output.dataset.preview=first?.title||'';
    };
    slider.onchange=()=>{
      delete output.dataset.preview;
      if(slider.isConnected)window.act('gamePage',slider.valueAsNumber-1);
    };
    slider.onpointercancel=()=>{
      delete output.dataset.preview;
      slider.value=String(page+1);
      output.textContent=(page+1)+' / '+pages;
    };
  }
  // moveFocus can keep a cartridge button alive while changing select into open.
  // Keep the original pointer action across renders. Keyboard and accessibility
  // clicks have detail 0 and do not have a preceding pointer gesture.
  let heldHomeAction = null;
  // One short cue per power transition. It lives outside the grid so
  // selecting a cartridge cannot restart it or move the focused button.
  let powerCue=null, powerPulse=null;
  function clearPowerCue(){
    powerCue?.remove();
    powerPulse?.cancel();
    powerCue=powerPulse=null;
  }
  document.addEventListener('visibilitychange',()=>{
    if(document.hidden)clearPowerCue();
  });
  function showPowerCue(node,level,charging){
    powerPulse=node.animate([{transform:'scale(1)'},{transform:charging?'scale(1.09)':'scale(.94)'},
      {transform:'scale(1)'}],{duration:340,easing:'ease-in-out'});
    const cue=document.createElement('div');
    cue.className='power-cue';
    cue.dataset.power=charging?'in':level===100?'full':'out';
    cue.setAttribute('aria-hidden','true');
    cue.innerHTML='<i class="power-shell"><i></i></i><strong></strong><b></b>';
    cue.querySelector('strong').textContent=charging?'Charging':level===100?'Fully charged':'On battery';
    cue.querySelector('b').textContent=level+'%';
    cue.style.setProperty('--power-fraction',String(level/100));
    document.body.append(cue);
    powerCue=cue;
    const slide=cue.animate([
      {opacity:0,transform:'translateY(-55%) scale(.94)'},
      {offset:.14,opacity:1,transform:'translateY(5%) scale(1.02)'},
      {offset:.23,opacity:1,transform:'translateY(0) scale(1)'},
      {offset:.82,opacity:1,transform:'translateY(0) scale(1)'},
      {opacity:0,transform:'translateY(-28%) scale(.98)'}
    ],{duration:charging?1650:1240,easing:'cubic-bezier(.22,.82,.34,1)',fill:'both'});
    slide.onfinish=slide.oncancel=()=>{
      cue.remove();
      if(powerCue===cue)powerCue=powerPulse=null;
    };
  }
  // Shared by the paired showcase and single-screen status bar.
  window.updatePower=(node,level,active,motion)=>{
    if(!node)return;
    const previous=node.dataset.charging;
    const known=Number.isInteger(level)&&level>=0&&level<=100;
    node.hidden=!known;
    if(!known){
      clearPowerCue();
      delete node.dataset.charging;
      node.querySelector('.ld-bolt')?.remove();
      node.removeAttribute('aria-label');
      return;
    }
    const charging=active===true;
    node.dataset.charging=String(charging);
    node.setAttribute('aria-label',(charging?'Charging, ':'Battery, ')+level+'%');
    node.style.setProperty('--level',level+'%');
    node.style.setProperty('--fill',level<=15?'#d34735':'#16ad76');
    if(node.id==='charge')node.textContent=level+'%';
    else node.querySelector('b').textContent=level+'%';
    if(charging){
      let bolt=node.querySelector('.ld-bolt');
      if(!bolt){
        bolt=document.createElement('i');
        bolt.className='ld-bolt';
        bolt.setAttribute('aria-hidden','true');
        node.append(bolt);
      }
    }else node.querySelector('.ld-bolt')?.remove();
    if(previous===undefined||previous===node.dataset.charging)return;
    clearPowerCue();
    if(motion&&!document.hidden&&node.animate&&!matchMedia('(prefers-reduced-motion: reduce)').matches)
      showPowerCue(node,level,charging);
  };
  window.renderHome=({dual=false,focusOnly=false,ribbon='',spin=true,carousel=false,pinned=[],moving=null,extras={},items,selected,folders,folder,tv,tvGuide=true,widgets=[],battery,charging=false,groups=[],view='shelf',cols=4,rows=2,shell='Pearl'})=>{
    const home=document.getElementById('home'),n=items.length,game=items[selected];
    const top=view==='folders',shelf=view==='shelf',source=top?groups:items,focus=top?folder:selected;
    function homeAction(target){
      const button=target.closest('[data-act]');
      if(!button)return null;
      const act=button.dataset.act;
      const index=button.hasAttribute('data-index')?Number(button.dataset.index):focus;
      const item=act==='pin'?pinned[index]:source[index];
      return {button,act,index,id:item?.id??item?.key,uri:item?.uri,system:item?.system};
    }
    home.onpointerdown=e=>{
      heldHomeAction=e.isPrimary&&e.button===0?homeAction(e.target):null;
    };
    home.onpointercancel=()=>{heldHomeAction=null;};
    home.onclick=e=>{
      const next=homeAction(e.target);
      if(e.detail){
        const held=heldHomeAction;
        heldHomeAction=null;
        if(!held||!next||held.button!==next.button||held.act!==next.act||
            held.index!==next.index||held.id!==next.id||held.uri!==next.uri||
            held.system!==next.system)return;
      }
      if(next)window.act(next.act,next.index);
    };
    // Changing a layout, a profile or the library still renders the full grid.
    if (focusOnly && dual && !moving && !carousel && !shelf) {
      const title = top ? groups[folder]?.label || folders[folder] : game?.title;
      const tint = window.folderTint(groups[folder]?.color,folder);
      if (title && refreshPairedWidgets(home,widgets,extras) &&
          moveFocus(home,top,focus,cols,rows,title,tint)) return;
    }
    const size=cols*rows,page=Math.floor(focus/size),pages=Math.ceil(source.length/size);
    const stats={
      ...Object.fromEntries(Object.entries(extras).map(([k,v])=>[k,'<span>'+escape(v)+'</span>'])),
      Clock:'<time id="ld-time"></time>',Date:'<span id="ld-date"></span>',
      Battery:'<span class="ld-power" hidden><i><u></u></i><b></b></span>',
      Count:`<span>${top?groups.length+' folders':countOf(n)}</span>`
    };
    const current=escape(groups[folder]?.label||folders[folder]);
    const displayName=escape(window.collectionTitle(groups[folder]?.key,groups[folder]?.label||folders[folder]));
    const badge=moving?'Move '+escape(moving.label):top?'':current;
    const tab=dual&&!top?`<button class="drawer-rail" data-act="home" aria-label="Close ${current}" title="Tap or pull down to close">
      <span class="ld-folder-name">${pocketIcon(pocketKind(groups[folder].key))}<span>${displayName}</span></span>
      <small>${countOf(n)}</small></button>`:`<div class="ld-folder-name">${badge}</div>`;
    const status=visibleWidgets(widgets,dual).map(w=>stats[w]||'').join('');
    const pins=pinned.map((t,i)=>`<button aria-label="Launch ${escape(t.title)}" data-act="pin" data-index="${i}">${escape(t.title.slice(0,2))}${image(t.art)}</button>`).join('');
    const shortcuts=`<div class="ld-pins">${pins}</div>`;
    const guided=tv&&tvGuide;
    const footer=guided?tvFooter(shortcuts,top?groups[folder]:null,game,moving):shortcuts;
    const statusLine=`<div class="ld-status">${tv?icon('tv'):''}${status}</div>${footer}`;
    const controls=edges(top,game,moving,shelf,top&&carousel?folder:page,top&&carousel?groups.length:pages);
    let content='';
    if(!top&&!game){
      content=`<div class="ld-empty">${icon('folder')}<strong>No titles here yet</strong><button data-act="library">Library settings</button></div>`;
    }else if(top&&carousel){
      const count=Math.min(groups.length,5);
      const tiles=Array.from({length:count},(_,i)=>{
        const step=i-Math.floor((count-1)/2),idx=mod(folder+step,groups.length);
        return folderTile(groups[idx],idx,step===0,step);
      });
      const active=groups[folder],media=active.key==='media';
      const caption=dual||media?`<strong>${current}</strong><span>${media?'Gallery · Music · Video':countOf(active.count)}</span>`
        :collectionCaption(active);
      content=`<div class="ld-tray ld-reel" data-count="${count}">${tiles.join('')}</div>
        <div class="ld-title">${caption}<div class="ld-dots">${chips(folder,groups.length)}</div></div>`;
    }else if(shelf){
      const count=Math.min(n,tv ? 3 : 5),first=-Math.floor((count-1)/2);
      const cards=Array.from({length:count},(_,i)=>{
        const step=first+i,idx=mod(selected+step,n);
        return card(items[idx],step-(count%2===0 ? .5 : 0),idx,step===0);
      });
      content=`<div class="ld-tray">${cards.join('')}</div>
        <div class="ld-title"><strong>${game.favorite?'♥ ':''}${escape(game.title)}</strong><span>${escape(game.system)}</span><div class="ld-dots">${chips(selected,n)}</div></div>`;
    }else{
      const offset=page*size;
      const tiles=source.slice(offset,offset+size).map((item,k)=>{
        const i=k+offset;
        return top?folderTile(item,i,i===focus):card(item,0,i,i===focus,true);
      });
      // Offer the same Scrape screen as Start. Keep empty grid slots free
      // for large text, custom layouts, active searches and extra folders.
      if(dual && top && !moving && cols===4 && rows===3 && source.length<=8 &&
          source[0]?.key==='all' && !source[0].count && window.Thor){
        tiles.push(`<button type="button" class="connect-library" data-act="connectLibrary">
          ${icon('folder')}<span><strong>Add your games</strong>
          <small>Choose a ROM folder</small></span>${icon('next')}</button>`);
      }
      const detail=dual?'':top?hero(groups[folder]?.samples?.[0],groups[folder],tv):hero(game,null,tv);
      content=`<div class="ld-split">${detail}<div class="ld-tray ld-grid" data-cols="${cols}" data-rows="${rows}" style="--cols:${cols};--rows:${rows}">${tiles.join('')}</div></div>`;
    }
    if(dual&&top&&!carousel&&!moving&&pages>1)content+=pageDots(page,pages);
    if(dual&&!top&&!shelf&&pages>1){
      content+=pages<=5?pageDots(page,pages,true):pageStrip(page,pages);
    }
    // Materialize shortcuts only after an in-place focus move has been ruled out.
    if(typeof ribbon==='function')ribbon=ribbon();
    const strip = ribbon ? 'has-ribbon ' + (status ? 'with-status ' : '') : '';
    const mode=[view,!!dual,!!carousel,!source.length].join('-');
    spinEnabled=!!spin&&!moving;
    paint(home,`<div class="ld ${guided?'has-tv-guide ':''}${strip}${dual?'ld-dual ':''}ld-${view==="grid"?"games":escape(view)} ${tv?'ld-tv':''}" data-mode="${mode}" data-shell="${escape(shell)}" data-spin="${spinEnabled&&!suspended&&!document.hidden}">
      <div class="ld-workspace${!top?' is-open':''}" style="--tint:${window.folderTint(groups[folder]?.color,folder)}">
        ${tab}
        ${content}
      </div>
      <div class="ld-tools">${controls}</div>${statusLine}${ribbon}
      <span class="ld-sr" aria-live="polite" aria-atomic="true">${top?current:escape(game?.title||'Empty folder')}</span>
    </div>`);
    if(!dual)updatePower(home.querySelector('.ld-power'),battery,charging,false);
    if(dual&&!top&&!shelf&&pages>5)bindStrip(home,items,size,page,pages);
    syncClock();
  };
})();
