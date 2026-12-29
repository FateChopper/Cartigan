'use strict';
// Run sh cartigan-web/build.sh, then node cartigan-web/offline.cjs.
// The offline website is a separate output and never writes the public site.
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { gzipSync } = require('node:zlib');
const read = name => fs.readFileSync(path.resolve(__dirname, name), 'utf8');
const built = '../target/web';
const page = read(built + '/index.html');
const bindgen = read(built + '/pkg/cartigan_web.js');
const binary = fs.readFileSync(path.join(__dirname, built, 'pkg/cartigan_web_bg.wasm'));
const output = path.resolve(__dirname, built, 'Cartigan-Preview.html');
// A valid module may still belong to a different preview. Check both halves
// before replacing a working file, including methods first used on a tab switch.
const methods = new Set(WebAssembly.Module.exports(new WebAssembly.Module(binary))
  .filter(entry => entry.kind === 'function').map(entry => entry.name));
for (const name of ['prepare_scene', 'button_deadline', 'display_context', 'in_guestbook', 'resume_shelf', 'player_presented', 'book_presented']) {
  if (!bindgen.includes('wasm.preview_' + name + '(') || !methods.has('preview_' + name)) {
    throw Error('Missing Preview.' + name + '. Rebuild with sh cartigan-web/build.sh');
  }
}
const end = bindgen.indexOf('async function __wbg_load(');
if (end < 0 || !bindgen.includes('function __wbg_finalize_init(')) throw Error('Unexpected bindgen glue');
const glue = bindgen.slice(0, end).replace(/^export (?=class |function )/gm, '');
const sound = page.slice(page.indexOf('  let audio;'), page.indexOf('  const wake ='));
if (!sound.includes('function play(')) throw Error('Check the audio interface in index.html');
const buttonsSource = page.slice(page.indexOf('  // Shared with the standalone demo.'), page.indexOf('  const keys ='));
if (!buttonsSource.includes('function watchButton()')) throw Error('Missing round button timer');
const wasm = '<script id="wasm" type="application/octet-stream">' +
  gzipSync(binary, { level: 9 }).toString('base64') + '</script>';

const demos = {
  guestbook: {name:'Guestbook', title:'Pass it on.', text:'Recommend a game to the next person who picks up the console.', hint:['Tap ', 'Leave a pick', '. Choose a game, a look and a note, then tap ', 'Save pick', '.'], path:[1,'X','Right','Right','A',1,'Down','Down','Down','Down','Down','A',1]},
  library: {name:'Library', title:'Pick a game.', text:'Flip through a shelf of games and see each cartridge slot into its own machine.', hint:['Open a folder with ', 'A', '. Press ', 'Y', ' to inspect a game, or ', 'A', ' to try its loading animation.'], path:[1]},
  player: {name:'Player',title:'Meet your player.', text:'Give your little companion a new look, a favorite pose and a name.',hint:['Try ', 'Y', ' for a gesture. Tap the character, or use the arrows to explore your profile.'],path:[1,'X','Right','Right','A',1]}
};
function playDemo() {
  const scenes = /* SCENES */ {};
  const $ = id => document.getElementById(id);
  const dialog = $('keys'), speaker = $('sound');
  const detail = $('detail');
  let active, app, start, audioOn=false, switching=false, hadLiveFrame=false;
  const storage = 'cartigan.offline.preview.1';
  const games = Number(new URLSearchParams(location.search).get('games'));
  const now = () => performance.now()/1000 - start;
  const press = (key,t) => { app.button(key,true,t); app.button(key,false,t); };
  const held = new Set(), gameKeys = new Set();
  const buttons = new Map();
  const tabs = [...document.querySelectorAll('[data-mode]')];
  let storageSnapshot = null, inMemory = null, notice = "";
  let prefs = {guided:true, lookVersion:5, reducedMotion:matchMedia('(prefers-reduced-motion: reduce)').matches};
  try {
    storageSnapshot = localStorage.getItem(storage);
    if (storageSnapshot) prefs.guestbook = JSON.parse(storageSnapshot);
  } catch {}
  function librarySize() {
    if (Number.isInteger(games) && games > 0 && games <= 140) return games;
    // A friend may have signed a pick in the larger demo. Restore the shelf
    // from the cards Rust accepted, even when the file reopens without ?games.
    if (!prefs.guestbook) return 12;
    const saved = JSON.parse(app.prefs()).guestbook || [];
    const beyondShelf = pick => {
      const match = /^demo-([1-9]\d{1,2})$/.exec(pick.id);
      return match && Number(match[1]) >= 12 && Number(match[1]) < 140;
    };
    return saved.some(beyondShelf) ? 140 : 12;
  }
  const cards = () => JSON.stringify(prefs.guestbook || []);
  function showHint() {
    const hint = $('hint');
    const picks = prefs.guestbook || [];
    const label = name => {
      const key = document.createElement('b');
      key.textContent = name;
      return key;
    };
    if (active === 'guestbook' && notice) {
      hint.textContent = notice;
    } else if (active !== 'guestbook' || !picks.length) {
      // Every second segment of a scene hint is a control label.
      hint.replaceChildren(...scenes[active].hint.map((part,i)=>i % 2 ? label(part) : part));
    } else if (picks.length === 1) {
      // A local signature is literal text with its own writing direction.
      const who = document.createElement('bdi');
      who.textContent = picks[0].name || 'A guest';
      hint.replaceChildren(who, ' left you a pick. Choose ', label('Find game'),
        ' to see it on your shelf, or ', label('Leave a pick'), ' for someone else.');
    } else {
      const count = picks.length >= 12 ? 'All 12 cards are signed. ' : picks.length + ' picks are waiting. ';
      hint.replaceChildren(count, 'Use the arrows to browse, then choose ', label('Find game'), '.');
    }
  }
  function save() {
    prefs = JSON.parse(app.prefs());
    // Leaving a stale tab must never erase new picks or bring deleted picks back.
    const next = cards();
    if (next === inMemory) return;
    inMemory = next;
    try {
      const wanted = prefs.guestbook?.length ? next : null;
      const current = localStorage.getItem(storage);
      if (current !== storageSnapshot && current !== wanted) {
        notice = 'Another tab changed this Guestbook. Your newest edits will stay in this tab only.';
      } else {
        if (wanted === null) localStorage.removeItem(storage);
        else localStorage.setItem(storage, wanted);
        storageSnapshot = wanted;
        notice = '';
      }
    } catch {
      notice = 'Saved for this visit. This browser could not store your picks.';
    }
    showHint();
  }
  function refresh() {
    const d=new Date();
    app.status(d.toLocaleTimeString([],{hour:'numeric',minute:'2-digit'}),
      d.toLocaleDateString([],{weekday:'short',month:'short',day:'numeric'}),86,
      Math.floor((d-d.getTimezoneOffset()*60000)/86400000));
  }
  /* BUTTON TIMER */
  function wire(canvas, lower) {
    const accept = watchDisplay(canvas, lower);
    // Match the panel to its visible size, preserving detail on high-density screens.
    const scale = Math.min(1,Math.max(.5, Math.ceil(canvas.getBoundingClientRect().width*devicePixelRatio*1.35/canvas.width*8)/8));
    canvas.width=Math.round(canvas.width*scale); canvas.height=Math.round(canvas.height*scale);
    for (const [phase,type] of ['pointerdown','pointermove','pointerup','pointercancel'].entries()) {
      canvas.addEventListener(type, e=>{
        if (switching || !e.isPrimary || (phase===1 && !e.buttons)) return;
        if (!accept(e, phase)) return;
        if (phase===0) wake();
        const b=canvas.getBoundingClientRect();
        app.touch(lower,phase,(e.clientX-b.x)*canvas.width/b.width,(e.clientY-b.y)*canvas.height/b.height,now());
        if (phase === 2) watchButton();
      });
    }
  }
  function openScene(key) {
    const scene = scenes[key];
    // Reuse both WebGL contexts, all loaded art and the visitor's player.
    // If a demo cartridge is running the first Home pauses it and the next opens the shelf.
    let time = 0, returningToShelf = false;
    if (app) {
      time = now();
      save();
      releaseInputs();
      app.touch(true,3,0,0,time);
      app.touch(false,3,0,0,time);
      const leavingBook = app.in_guestbook();
      // A return from a provider's key form consumes one Home without closing the form.
      app.home(time);
      app.home(time);
      if (app.state().startsWith('Paused|')) app.home(time);
      if (leavingBook) {
        // An immediate tab change never parked the shelf in the live loop.
        if (hadLiveFrame) {
          app.resume_shelf();
          returningToShelf = key === 'library' && prefs.reducedMotion;
        }
        // Guestbook's two presentation frames leave the shelf asleep. Resume
        // those two batches before showing the shelf behind the next scene.
        app.advance(time);
        app.advance(time);
      }
    } else {
      wire($('upper'),false);
      wire($('lower'),true);
      app = new Preview($('upper'),$('lower'),JSON.stringify(prefs));
      app.load(librarySize(),0);
    }
    hadLiveFrame=false;
    active=key;
    for(const tab of tabs) tab.setAttribute('aria-pressed', String(tab.dataset.mode===key));
    document.body.dataset.scene=key;
    $('title').textContent=scene.title; $('intro').textContent=scene.text;
    document.title = 'Cartigan · '+scene.name;
    refresh();
    // Keep Home's cover warm and draw the destination. Intermediate pages
    // still lay out text and request art, but never reach the display.
    for (const [index, step] of scene.path.entries()) {
      if (typeof step === 'number') {
        // A stationary shelf needs the first layout for its atlas, but the
        // second frame replaces it before the browser can display either.
        if (returningToShelf || (index !== 0 && index !== scene.path.length - 1))
          app.prepare_scene(time + step / 2);
        else app.frame(time + step / 2);
        app.sounds(); app.log();
        time += step;
        if (index === scene.path.length - 1) app.frame(time);
        else app.advance(time);
        app.sounds(); app.log();
      } else press(step,time);
    }
    if (key === 'player') app.player_presented();
    if (key === 'guestbook') app.book_presented();
    start=performance.now()/1000-time;
    prefs = JSON.parse(app.prefs());
    if (inMemory === null) inMemory = cards();
    showHint();
    window.cartigan={app,now,scene:active};
    $('loading').hidden=true;
    $('device').removeAttribute('aria-busy');
    gamepad(true);
    switching=false;
  }
  function change(key) {
    if(!app || switching) return;
    cancelButtonTimer();
    switching=true;
    $('loading').textContent='Opening '+scenes[key].name+'…';
    $('loading').hidden=false;
    $('device').setAttribute('aria-busy','true');
    requestAnimationFrame(()=>requestAnimationFrame(()=>openScene(key)));
  }
  /* AUDIO */
  function wake() {
    if(!audioOn) return;
    try {
      audio ??= new AudioContext();
      if(audio.state==='suspended') audio.resume().catch(()=>{});
    } catch {}
  }
  function silence() {
    // Dropping the context cancels the music and UI sounds already queued for playback.
    const playing = audio;
    audio = undefined;
    next = 0;
    buffers.clear();
    playing?.close().catch(()=>{});
  }
  speaker.onclick=()=>{
    audioOn=!audioOn;
    speaker.setAttribute('aria-pressed',String(audioOn));
    $('sound-label').textContent=audioOn?'Sound on':'Sound off';
    if(audioOn) wake();
    else silence();
  };
  function releaseInputs() {
    if (app) for (const key of held) input(key,false);
    gameKeys.clear();
  }
  let inHelp = false, away = false;
  $('help').onclick=()=>{
    releaseInputs();
    inHelp = true;
    dialog.showModal();
  };
  dialog.addEventListener('close',()=>{
    gamepad(true);
    inHelp = false;
  });
  $('close').onclick=()=>dialog.close();
  dialog.addEventListener('click',e=>{if(e.target===dialog)dialog.close();});
  $('enlarge').onclick=()=>{
    dialog.close();
    $('big').appendChild($('lower'));
    detail.showModal();
    $('lower').focus({preventScroll:true});
  };
  $('collapse').onclick=()=>detail.close();
  detail.addEventListener('click',e=>{if(e.target===detail)detail.close();});
  detail.addEventListener('close',()=>$('slot').appendChild($('lower')));
  for(const tab of tabs) tab.onclick=()=>{change(tab.dataset.mode); $('upper').focus({preventScroll:true});};
  document.querySelectorAll('[data-key]').forEach(button=>{
    const key=button.dataset.key;
    buttons.set(key,button);
    button.onclick=()=>{
      if(!app||switching)return;
      wake();press(key,now());watchButton();
    };
    button.onpointerdown=e=>{e.preventDefault();wake();};
  });
  // Keep page shortcuts distinct from console input.
  const keys={ArrowUp:'Up',ArrowLeft:'Left',ArrowRight:'Right',ArrowDown:'Down',Enter:'A',Backspace:'B',
    a:'A',b:'B',x:'X',y:'Y',q:'L1',e:'R1',l:'L3',r:'R3',s:'Start',Escape:'B'};
  function input(k,down){
    if(down) held.add(k); else held.delete(k);
    buttons.get(k)?.classList.toggle('down',down);
    app.button(k,down,now());
    if (!switching) watchButton();
  }
  for(const [type,down] of [['keydown',true],['keyup',false]]) addEventListener(type, e=>{
    if(!app || switching || dialog.open || (detail.open && e.key==='Escape') || e.defaultPrevented || e.metaKey || e.altKey || e.ctrlKey) return;
    if(e.target instanceof HTMLButtonElement && e.key==='Enter') return;
    const k=keys[e.key.length===1 ? e.key.toLowerCase() : e.key];
    if(!k) return;
    e.preventDefault();
    if(e.repeat && !e.key.startsWith('Arrow')) return;
    if(down)wake();
    input(k,down);
  });
  addEventListener('blur',()=>{away=true; releaseInputs();});
  addEventListener('focus',()=>{gamepad(true); away=false;});
  addEventListener('pagehide',()=>{if(app)save();});
  document.addEventListener('visibilitychange',()=>{
    if(document.hidden) {releaseInputs(); silence();}
    else if(app) {gamepad(true); refresh(); wake();}
  });
  const pad = ['A','B','X','Y','L1','R1','L2','R2','Select','Start','L3','R3','Up','Down','Left','Right'];
  // A button already held when the player changes scenes or returns to
  // the demo must be released before it can act here. Ignore its up event
  // too, since the keyboard can be holding the same button independently.
  const blocked = new Set();
  function gamepad(snapshot=false) {
    if (!snapshot && (inHelp || away)) return;
    if (snapshot) {
      gameKeys.clear();
      blocked.clear();
    }
    let device;
    try { device = navigator.getGamepads?.().find(p => p?.connected); } catch { return; }
    // Phones with no controller need no per-button work. On disconnect,
    // process any outstanding releases once before taking this fast path.
    if (!device && !gameKeys.size) {
      if (blocked.size) blocked.clear();
      return;
    }
    for (let i=0; i<pad.length; i++) {
      const key = pad[i], down = !!device?.buttons[i]?.pressed;
      if (snapshot) {
        if (down) blocked.add(key);
        continue;
      }
      if (blocked.size && blocked.has(key)) {
        if (!down) blocked.delete(key);
        continue;
      }
      if (down === gameKeys.has(key)) continue;
      if (down) { gameKeys.add(key); wake(); } else gameKeys.delete(key);
      input(key,down);
    }
  }
  function frame(){
    if(!document.hidden && !switching && !dialog.open){
      gamepad();
      app.frame(now());
      hadLiveFrame=true;
      const sounds=app.sounds();
      if(audioOn)for(let i=0;i<sounds.length;i+=2)play(sounds[i],sounds[i+1]);
      if(app.log().includes('SavePrefs'))save();
    }
    requestAnimationFrame(frame);
  }
  openScene('guestbook');
  setInterval(refresh,20000);
  requestAnimationFrame(frame);
}
const appScript = playDemo.toString()
  .replace('/* SCENES */ {}', () => JSON.stringify(demos))
  .replace('/* BUTTON TIMER */', () => buttonsSource)
  .replace('/* AUDIO */', () => sound);
const js = `(async function() {
'use strict';
${glue}
${appScript}
// Stream directly from the embedded data. A 64 KiB slice ends on a
// complete base64 quartet and decodes to at most 48 KiB.
function moduleResponse() {
  const embedded = document.getElementById('wasm');
  let encoded = embedded.textContent;
  embedded.remove();
  let offset = 0;
  const compressed = new ReadableStream({
    pull(controller) {
      const part = encoded.slice(offset, offset + 65536);
      offset += part.length;
      if (typeof Uint8Array.fromBase64 === 'function') {
        controller.enqueue(Uint8Array.fromBase64(part));
      } else {
        const binary = atob(part);
        const bytes = new Uint8Array(binary.length);
        for (let i = 0; i < bytes.length; i++) bytes[i] = binary.charCodeAt(i);
        controller.enqueue(bytes);
      }
      if (offset === encoded.length) {
        encoded = '';
        controller.close();
      }
    },
    cancel() { encoded = ''; }
  });
  return new Response(compressed.pipeThrough(new DecompressionStream('gzip')), {
    headers: {'Content-Type': 'application/wasm'}
  });
}
const loaded = typeof WebAssembly.instantiateStreaming === 'function'
  ? await WebAssembly.instantiateStreaming(moduleResponse(), __wbg_get_imports())
  : await WebAssembly.instantiate(await moduleResponse().arrayBuffer(), __wbg_get_imports());
__wbg_finalize_init(loaded.instance, loaded.module);
playDemo();
})().catch(error => {
  document.getElementById('loading').textContent = 'Open this file in a current browser with WebGL 2 and WebAssembly enabled.';
  console.error(error);
});`;
new vm.Script(js);
if (/\b(?:import|export)\b|\bfetch\(|<\/script/i.test(js)) throw Error('Unexpected external module or resource');
const fontdir = path.join(__dirname,'../cartigan-ui/fonts');
const fonts = [['Quiet',500],['Title',800]].map(([font,weight])=>
  '@font-face{font-family:Cartigan;font-weight:'+weight+';src:url(data:font/ttf;base64,'+fs.readFileSync(path.join(fontdir,font+'.ttf')).toString('base64')+') format("truetype");}').join('\n');
const license = [read('../../LICENSE'),read('../cartigan-ui/fonts/OFL.txt')].join('\n');
const icons={
  library:'<path d="M4 5h3a2 2 0 0 1 1.6.8L10 8h10a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2Z"/><path d="M2 11h20"/>',
  player:'<circle cx="12" cy="8" r="4.5"/><path d="M4 21v-1a8 6 0 0 1 16 0v1Z"/>',
  guestbook:'<rect x="4" y="3" width="16" height="18" rx="3"/><path d="M2 7h4M2 12h4M2 17h4M10 10c0-3 2.5-2 3-1 1-1.5 3-1.6 3 1 0 1.5-3 4-3 4s-3-2.5-3-4Z" fill="currentColor" stroke-width="1.4"/>',
  keyboard:'<rect x="1" y="5" width="22" height="14" rx="3"/><path d="M5 9h.01M9 9h.01M13 9h.01M17 9h.01M5 12h.01M9 12h.01M13 12h.01M17 12h.01M8 15h8"/>',
  sound:'<path d="M3 9h4l6-5v16l-6-5H3Z"/><path class="off" d="m17 10 5 5m0-5-5 5"/><path class="on" d="M17 8q4 4 0 8m3-11q6 7 0 14"/>',
  close:'<path d="m5 5 14 14M5 19 19 5"/>',
  hand:'<path d="M7 13V5a2 2 0 0 1 4 0v6-3a2 2 0 0 1 4 0v3-2a2 2 0 0 1 4 0v3-1a1.6 1.6 0 1 1 3 0v4c0 4-3 7-7 7h-3c-3 0-5-2-6-4l-4-5a2 2 0 0 1 3-2Z"/>'
};
const icon=id=>`<svg viewBox="0 0 24 24" class="icon" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round">${icons[id]}</svg>`;
const tab=id=>`<button data-mode="${id}" aria-pressed="${id==='guestbook'}">${icon(id)}${demos[id].name}</button>`;
const face=(key,pos)=>`<button data-key="${key}" class="${pos}" aria-label="${key}">${key}</button>`;
const dir=(key,pos)=>`<button data-key="${key}" class="${pos}" aria-label="${key}"></button>`;
const sticker = `<svg class="sticker" viewBox="0 0 230 164" aria-hidden="true">
<defs>
  <linearGradient id="paper" x2="0" y2="1"><stop stop-color="white"/><stop offset="1" stop-color="#ffefd8"/></linearGradient>
  <linearGradient id="letter" x2="0" y2="1"><stop stop-color="#ffa886"/><stop offset="1" stop-color="#fa604c"/></linearGradient>
  <path id="twinkle" d="M0-15Q3-2 13 0Q3 2 0 15Q-3 2-13 0Q-3-2 0-15Z" stroke="#fff" stroke-width="4" stroke-linejoin="round" fill="#ffb834"/>
</defs>
<g fill="none" stroke="#4a7b86" stroke-width="5" stroke-linecap="round"><path d="M40 78l-20 2m26 14-31 7m35 9-19 8"/></g>
<g transform="translate(112 82) rotate(-11)" stroke-linejoin="round">
 <g class="mail-art">
  <path d="M-60 -10L-9-49Q0-56 9-49L60-10V43Q60 51 52 51H-52Q-60 51-60 43Z" fill="#df594d" stroke="white" stroke-width="11"/>
  <path d="M-60 -10L-9-49Q0-56 9-49L60-10V43Q60 51 52 51H-52Q-60 51-60 43Z" fill="#c3453c" stroke="#db5744" stroke-width="2"/>
  <g transform="rotate(7)"><rect x="-46" y="-45" width="91" height="77" rx="8" fill="url(#paper)" stroke="#ffc8aa" stroke-width="2"/>
    <path d="M0 7C-42-22-11-37 0-23C12-37 42-22 0 7Z" fill="#f9555f"/>
    <path d="M-8-14v3M8-14v3M-3-9Q0-6 3-9" stroke="#8e3036" stroke-width="3" stroke-linecap="round" fill="none"/>
  </g>
  <path d="M-60-11L2 23 60-11V42Q60 51 51 51H-51Q-60 51-60 42Z" fill="url(#letter)"/>
  <path d="M-57 47L-6 13Q0 9 6 13L57 47Q56 51 51 51H-51Q-56 51-57 47" fill="#ff8669" stroke="#ffc2a7" stroke-width="2"/>
 </g>
 <g class="folder-art"><path d="M-61-31Q-61-45-49-45H-18L-3-30H49Q61-30 61-18V37Q61 48 49 48H-49Q-61 48-61 37Z" fill="#c88624" stroke="white" stroke-width="11"/>
 <rect x="-49" y="-23" width="99" height="45" rx="6" fill="#62bfae" transform="rotate(-10)"/><rect x="-45" y="-24" width="97" height="45" rx="5" fill="#fff7df" transform="rotate(10)"/>
 <rect x="-61" y="-13" width="122" height="61" rx="10" fill="#ffbf40"/><path d="M-18 6v8M18 6v8M-6 16Q0 23 6 16" stroke="#694029" stroke-width="6" stroke-linecap="round" fill="none"/></g>
 <g class="face-art"><circle r="53" fill="#ffb83a" stroke="white" stroke-width="10"/><path d="M-20-11v9M20-11v9M-10 7Q0 19 10 7" stroke="#703c22" stroke-width="7" stroke-linecap="round" fill="none"/><ellipse cx="-32" cy="9" rx="9" ry="6" fill="#fa8360"/><ellipse cx="32" cy="9" rx="9" ry="6" fill="#fa8360"/></g>
</g>
<use href="#twinkle" x="175" y="32"/><use href="#twinkle" transform="translate(193 54) scale(.66)"/><use href="#twinkle" transform="translate(58 38) scale(.8)"/>
</svg>`;
const html=`<!doctype html><html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'unsafe-inline'; font-src data:; img-src data:; connect-src 'none'">
<link rel="icon" href="data:,">
<title>Cartigan · Guestbook</title>
<!-- ${license} -->
<style>
${fonts}
*{box-sizing:border-box}
:root{--ink:#142f42;--mid:#365768;--white:#fffdf7;--mint:#0b6f70}
body{margin:0;color:var(--ink);font:500 16px/1.5 Cartigan,ui-rounded,sans-serif;background-color:#d3f0f2;
background-image:radial-gradient(#608ba31b 1px,transparent 1.4px),radial-gradient(ellipse at 74% 52%,#f7fff8,#d9f2f3 48%,#c9e9f1 96%);
background-size:18px 18px,100% 100%;min-height:100vh;min-height:100dvh;overflow-x:hidden}
h1,h2,p{margin:0}b,strong,h1,h2{font-weight:800}button{font:inherit;font-weight:800;border:0;cursor:pointer;background:none;color:inherit;padding:0;touch-action:manipulation;user-select:none;-webkit-tap-highlight-color:transparent}
button:focus-visible,canvas:focus-visible{outline:3px solid #e45038;outline-offset:4px}
.icon{width:20px;height:20px;flex:none}
header,main{width:min(91%,1380px);margin-inline:auto}
header{display:grid;grid-template-columns:1fr auto 1fr;align-items:center;height:96px;gap:20px}
.logo{display:flex;align-items:center;gap:10px;font-size:31px;letter-spacing:-1.9px;font-weight:800;line-height:1}
.logo svg{height:40px;width:42px;transform:rotate(-6deg)}
nav,.tools,nav button,.tools button{display:flex;align-items:center;justify-content:center}
nav{background:#ffffffbf;box-shadow:0 1px 3px #427d8936,inset 0 0 0 1px #fff;border-radius:99px;padding:5px;gap:3px}
nav button,.tools button{font-size:15px;gap:7px;border-radius:30px;height:42px;white-space:nowrap}
nav button{padding:0 19px;color:var(--mid)}nav button:hover,.tools button:hover{background:#fff9}
nav button[aria-pressed=true]{background:#18394b;color:white;box-shadow:inset 0 2px 1px #537486,0 3px 6px #29536436}
.tools{justify-content:end;gap:12px}.tools button{padding:0 10px}.tools button[aria-pressed=true]{background:#fffc}.tools button[aria-pressed=false] .on,.tools button[aria-pressed=true] .off{display:none}
main{min-height:calc(100dvh - 96px);display:grid;grid-template-columns:40% 1fr;gap:3%;align-items:center;padding:5px 0 40px}
article{justify-self:center;width:min(480px,96%);padding-left:4%;padding-bottom:5%}
.sticker{display:block;width:clamp(155px,15vw,236px);height:auto;margin:0 0 4px -4%;filter:drop-shadow(0 5px 2px #30485826)}
body:not([data-scene=library]) .folder-art,body:not([data-scene=guestbook]) .mail-art,body:not([data-scene=player]) .face-art{display:none}
h1{font-size:clamp(54px,6.4vw,101px);font-weight:800;letter-spacing:-.049em;line-height:1.04;padding-bottom:.22em;-webkit-text-stroke:.018em}
#intro{font-size:clamp(18px,1.65vw,26px);letter-spacing:-.03em;line-height:1.46;color:#274959;max-width:28ch}
aside{display:flex;align-items:start;gap:12px;margin-top:36px;max-width:39ch;font-size:clamp(15px,1.22vw,19px);line-height:1.56;color:var(--mid)}
aside .icon{width:25px;height:25px;transform:rotate(-16deg);margin-top:3px;color:#047270}aside b{color:#126662;white-space:nowrap}aside bdi{overflow-wrap:anywhere}
#device{width:min(100%,max(460px,calc(82dvh - 119px)),785px);justify-self:center;position:relative;container-type:inline-size;isolation:isolate}
#device:before{content:'';position:absolute;left:3%;width:96%;height:39%;bottom:-3%;background:#23414f66;filter:blur(28px);border-radius:50%;z-index:-1}
.shell{position:relative;padding:3.6cqw;background:linear-gradient(118deg,#fffef8,#f8f6ed 38%,#e8e7df 100%);box-shadow:0 0.6cqw .7cqw #28363939,
inset 0 .45cqw .4cqw #fff, inset .45cqw 0 .6cqw #fff,inset -.4cqw -.4cqw .6cqw #c3c1b7,0 0 0 .14cqw #94a6a4}
.top{border-radius:6cqw 6cqw 2.6cqw 2.6cqw;padding:3.7cqw 4.3cqw 3.3cqw}
.top:before{content:'';position:absolute;top:1.15cqw;left:49.25%;width:1.5cqw;height:1.5cqw;border-radius:50%;background:radial-gradient(circle at 55% 40%,#4982a7 5%,#212f33 27%,#10141d 51%,#464948 60%);box-shadow:inset 0 .1cqw .2cqw #0005,0 .12cqw .1cqw white}
.glass{position:relative;padding:1.2cqw;background:linear-gradient(155deg,#2e343a,#12161a 55%,#23272a);border-radius:2.7cqw;box-shadow:inset 0 .3cqw .45cqw #070e10,0 0 0 .25cqw #b4b8b1,0 .45cqw .28cqw #fff}
.glass:after{content:'';position:absolute;inset:.4cqw;border-radius:2.5cqw;pointer-events:none;background:linear-gradient(144deg,#fff1 9%,#fff0 31%)}
canvas{display:block;width:100%;height:auto;border-radius:1.5cqw;background:#18272e;touch-action:none}
.hinge{height:3.4cqw;position:relative;z-index:1;width:98%;margin:-.29cqw auto;border-radius:1.4cqw;background:linear-gradient(#918f83,#f9f8eb 23%,#fffdf6 32%,#d7d7cf 67%,#878980 94%,#565e5b);box-shadow:0 .35cqw .4cqw #3c423a7d,inset .2cqw 0 .6cqw #8663}
.hinge:after{content:'';position:absolute;inset:0 15%;border-inline:.33cqw solid #737467;box-shadow:inset .38cqw 0 .25cqw #fffb,inset -.38cqw 0 .28cqw #fff9}
.bottom{border-radius:2.4cqw 2.4cqw 6.8cqw 6.8cqw;padding:2.7cqw 20cqw 3.7cqw;box-shadow:inset 0 .52cqw .55cqw #fff,inset .32cqw 0 .55cqw #fff,inset -.31cqw -.4cqw .66cqw #bab9ac,0 .34cqw 0 #95998f,0 .7cqw 0 #ddded4,0 1.2cqw 0 #aaa99f,0 1.45cqw 0 #96988a,0 2.5cqw 2cqw #34464e44}
.wing{position:absolute;top:0;width:20cqw;height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:3cqw}
.left{left:0}.right{right:0;flex-direction:column-reverse}
.stick{border-radius:50%;position:relative;width:14.6cqw;height:14.6cqw;background:radial-gradient(circle,#313635 48%,#161a1b 52%,#595e5c 62%,#a9aca4 64%,#efeee7 68%);box-shadow:inset 0 .5cqw .6cqw #6a746e90,0 .3cqw .25cqw #fff}
.stick:before{content:'';position:absolute;inset:10%;border-radius:50%;background:radial-gradient(circle at 52% 63%,#404953 8%,#2b3139 44%,#555b61 58%,#34393e 67%);box-shadow:inset .15cqw .27cqw .3cqw #79818b,0 .47cqw .26cqw #060c12,0 .84cqw .7cqw #0509119c}
.stick:after{content:'';position:absolute;inset:19%;border-radius:50%;border:.19cqw dashed #69727791}
.stick:is(:active,.down):before{transform:translateY(.32cqw)}
.cross,.abxy{position:relative;width:16.8cqw;height:16.8cqw}
.cross:before,.cross:after{content:'';position:absolute;inset:3%;clip-path:polygon(33% 0,67% 0,67% 33%,100% 33%,100% 67%,67% 67%,67% 100%,33% 100%,33% 67%,0 67%,0 33%,33% 33%)}
.cross:before{background:#15191c;transform:translateY(.66cqw)}
.cross:after{background:radial-gradient(circle,#282e33 10%,#51585e 21%,#353c43 70%);pointer-events:none}
.cross button,.abxy button{display:grid;place-items:center;position:absolute;z-index:1;width:39%;height:39%;border-radius:50%}
.n{top:0;left:30.5%}.s{bottom:0;left:30.5%}.w{left:0;top:30.5%}.e{right:0;top:30.5%}
.cross button:after{content:'';width:1.77cqw;height:1.28cqw;background:#9fa7aa;clip-path:polygon(50% 0,100% 100%,0 100%)}
.cross .e:after{transform:rotate(90deg)}.cross .s:after{transform:rotate(180deg)}.cross .w:after{transform:rotate(-90deg)}
.cross button:is(:active,.down):after{background:white}
.abxy button{background:linear-gradient(150deg,#ffffff55,#fff0 66%),var(--cap);color:#182937;font-size:3.2cqw;line-height:1;text-shadow:0 .1cqw .1cqw #ffffff80;box-shadow:inset .12cqw .22cqw .16cqw #fff9,inset -.14cqw -.25cqw .24cqw #0002,0 .45cqw 0 var(--seat),0 .16cqw 0 .46cqw #55574f,0 .75cqw .53cqw #040c1769}
.abxy .n{--cap:#7fbef3;--seat:#417bb9}.abxy .e{--cap:#ff7467;--seat:#bb433d}.abxy .s{--cap:#ffd262;--seat:#a77521}.abxy .w{--cap:#7dd2a6;--seat:#388755}
.abxy button:is(:active,.down){transform:translateY(.43cqw);box-shadow:inset 0 0 .5cqw #0003,0 0 0 .4cqw #373f40}
.abxy button:hover,.stick:hover,.cross button:hover:after{filter:brightness(1.1)}
.speaker{width:9cqw;height:3cqw;background:radial-gradient(circle,#494d49 .34cqw,#949688 .43cqw,#fff9 .53cqw,transparent .67cqw) 0 0/1.5cqw 1.5cqw}
.brand{position:absolute;bottom:.52cqw;left:0;right:0;text-align:center;font-size:1.92cqw;font-weight:800;line-height:1.5;letter-spacing:-.07em;color:#74786f;text-shadow:0 .16cqw #fff;pointer-events:none}
.led{position:absolute;bottom:2cqw;right:7.8cqw;border-radius:2cqw;width:2cqw;height:.65cqw;background:#00d5a2;box-shadow:0 0 .77cqw #00dcaa,0 -.18cqw .13cqw #54685e}
#loading{position:absolute;z-index:3;inset:17% 8% auto;text-align:center;color:white;background:#17272e;border-radius:12px;padding:12px}
#device[aria-busy] canvas{visibility:hidden}
dialog{width:min(410px,90%);padding:0;border:none;border-radius:25px;background:var(--white);color:var(--ink);box-shadow:0 10px 80px #103b5566}
dialog::backdrop{background:#0b2b40a6;backdrop-filter:blur(5px)}.sheet{padding:24px}#close{float:right;width:36px;height:36px;border-radius:50%;background:#dcebef;display:grid;place-items:center}
dl{margin:16px 0;display:grid;grid-template-columns:auto auto;align-items:center;gap:13px 3px}
dd{text-align:right;margin:0}kbd{font:800 14px Cartigan;background:#e4edee;padding:4px 8px;border-radius:8px;border-bottom:2px solid #adbfc2}
.sheet p{color:var(--mid);font-size:14px}
#enlarge,#collapse{margin-top:17px;width:100%;border-radius:23px;min-height:45px;background:#16384b;color:white}
#detail{width:min(95vw,85dvh,930px);padding:13px;border-radius:20px}#big canvas{border-radius:12px}
@media(max-width:1120px){header,main{width:94%}header{gap:9px}.tools{gap:0}.tools button{font-size:14px;padding:0 7px}nav button{padding:0 12px}article{padding-left:1%}}
@media(max-width:990px){.tools span{display:none}.tools button{width:43px;background:#ffffff80}.tools{gap:6px}.logo{font-size:26px}.logo svg{width:33px}}
@media(max-width:800px){
  html{background:#d2eff1}
  header,article{transform:translateZ(0);isolation:isolate}
  canvas{transform:translateZ(0)}
  header{height:auto;min-height:118px;grid-template-columns:1fr auto;gap:10px;padding:12px 0 4px}
  nav{grid-area:2/1/3/3;justify-self:center}nav button{font-size:14px;height:38px}.tools{grid-area:1/2}
  main{min-height:auto;grid-template-columns:minmax(0,1fr);gap:30px;padding:19px 0 34px}
  #device{grid-row:1;width:min(100%,max(360px,calc(85dvh - 270px)),575px)}
  article{width:min(100%,560px);padding:0 7px;display:grid;grid-template-columns:1fr auto;gap:7px 0}
  h1{font-size:clamp(32px,7.4vw,48px);padding:0;align-self:center}.sticker{width:83px;grid-area:1/2;margin:0}
  #intro{display:none} aside{font-size:15px;grid-column:1/-1;margin:0;max-width:none;gap:8px}aside .icon{width:19px;height:19px}
}
@media(max-width:390px){nav button{padding:0 9px;gap:5px;font-size:13px}nav button .icon{width:17px}.sticker{width:63px}}
@media(max-height:740px) and (max-width:800px){main{gap:19px;padding:10px 0 14px}header{min-height:105px;padding-top:6px}.sticker{width:61px}article{gap:5px}aside{font-size:14px}}
@media(max-width:345px){nav button .icon{display:none}}
@media(max-height:690px) and (min-width:801px){header{height:71px}main{padding-bottom:23px;min-height:calc(100dvh - 71px)}#device{width:min(100%,max(365px,calc(82dvh - 81px)))}.sticker{width:135px}h1{font-size:62px}aside{margin-top:25px}}
</style></head>
<body data-scene="guestbook">
<header>
<div class="logo"><svg viewBox="0 0 46 44" fill="none" aria-hidden="true"><rect x="2" y="1" width="42" height="22" rx="7" fill="#123445"/><rect x="2" y="24" width="42" height="19" rx="7" fill="#123445"/><rect x="6" y="5" width="34" height="14" rx="4" fill="#96f1d6"/><path d="M16 10v2m14-2v2m-9 1.5q2 3 4 0" stroke="#153444" stroke-linecap="round" stroke-width="2.6"/><path d="M12 30v7m-3.5-3.5h7" stroke="#fff" stroke-width="2.6" stroke-linecap="round"/><circle cx="34" cy="32" r="2.7" fill="#ff896e"/><circle cx="27" cy="35" r="2.7" fill="#f8d66f"/></svg>Cartigan</div>
<nav aria-label="Explore Cartigan">${tab('guestbook')}${tab('library')}${tab('player')}</nav>
<div class="tools"><button id="sound" aria-label="Sound" aria-pressed="false">${icon('sound')}<span id="sound-label">Sound off</span></button><button id="help" aria-label="Controls" aria-haspopup="dialog">${icon('keyboard')}<span>Controls</span></button></div>
</header>
<main>
<article aria-live="polite">${sticker}<h1 id="title">${demos.guestbook.title}</h1><p id="intro">${demos.guestbook.text}</p><aside>${icon('hand')}<p id="hint">${demos.guestbook.hint.join('')}</p></aside></article>
<section id="device" aria-label="Interactive Cartigan handheld" aria-busy="true">
<div class="top shell"><div class="glass"><canvas id="upper" width="1920" height="1080" tabindex="0" aria-label="Upper touch screen"></canvas></div></div>
<div class="hinge" aria-hidden="true"></div>
<div class="bottom shell"><div class="glass" id="slot"><canvas id="lower" width="1240" height="1080" tabindex="0" aria-label="Lower touch screen"></canvas></div>
<div class="wing left"><button class="stick" data-key="L3" aria-label="Left stick press"></button>
<div class="cross" role="group" aria-label="Direction pad">${dir('Left','w')}${dir('Up','n')}${dir('Down','s')}${dir('Right','e')}</div><div class="speaker"></div></div>
<div class="wing right"><div class="speaker"></div><button class="stick" data-key="R3" aria-label="Right stick press"></button>
<div class="abxy" role="group" aria-label="Action buttons">${face('Y','w')}${face('X','n')}${face('B','s')}${face('A','e')}</div></div>
<div class="brand">Cartigan</div><div class="led"></div>
</div>
<div role="status" id="loading">Opening Guestbook…</div>
</section>
</main>
<dialog id="keys" aria-labelledby="heading"><div class="sheet"><button id="close" aria-label="Close controls">${icon('close')}</button>
<h2 id="heading">Controls</h2>
<dl><dt>Move</dt><dd><kbd>← ↑ ↓ →</kbd></dd>
<dt>Confirm · A</dt><dd><kbd>Enter</kbd></dd>
<dt>Back · B</dt><dd><kbd>Backspace</kbd></dd>
<dt>Menu / Action</dt><dd><kbd>X</kbd> <kbd>Y</kbd></dd>
<dt>Shoulders</dt><dd><kbd>Q</kbd> <kbd>E</kbd></dd>
<dt>Stick presses</dt><dd><kbd>L</kbd> <kbd>R</kbd></dd>
<dt>Start</dt><dd><kbd>S</kbd></dd></dl>
<p>You can tap either screen or use the console buttons. The games are fictional. Saved picks stay in this browser.</p>
<button id="enlarge">Enlarge lower screen</button></div></dialog>
<dialog id="detail" aria-label="Enlarged lower screen"><div id="big"></div><button id="collapse">Back to the console</button></dialog>
${wasm}<script>${js}</script></body></html>`;
fs.writeFileSync(output,html);
console.log('Cartigan-Preview.html',Buffer.byteLength(html),'bytes');
