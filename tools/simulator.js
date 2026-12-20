// Standalone simulator only. A temporary lower screen leaves the live library intact.
const gameButton=document.getElementById('sim-game');
let playmat=null,returnFolder=false;
function refreshGameButton(){
  const doc=grid.contentDocument;
  const blocked=!last || last.opening || last.insertion || frame.classList.contains('single') ||
    !doc?.querySelector('#sheet[hidden]') || doc.querySelector('dialog[open],.ld-tool[aria-label="Cancel move"]');
  gameButton.disabled=!playmat&&!!blocked;
  document.getElementById('sim-tour').disabled=!!playmat||!last||!!last.opening||!!last.insertion||
    !doc?.querySelector('#sheet[hidden]')||!!doc.querySelector('.ld-tool[aria-label="Cancel move"]');
  gameButton.title=playmat?'Return to the library (Esc)':blocked?
    'Return to the dual-screen library to preview a game':'Preview the lower screen while playing';
}
grid.addEventListener('load',()=>{
  const doc=grid.contentDocument;
  const watch=new MutationObserver(refreshGameButton);
  watch.observe(doc.body,{childList:true});
  watch.observe(doc.getElementById("home"),{childList:true});
  watch.observe(doc.getElementById('sheet'),{attributes:true,attributeFilter:['hidden']});
  refreshGameButton();
},{once:true});

function setPlaying(active){
  document.body.classList.toggle('playing',active);
  for(const node of [grid,stage,document.querySelector('.controls'),document.getElementById('hub-mark')])
    node.inert=active;
  gameButton.setAttribute('aria-pressed',String(active));
  gameButton.querySelector('span').textContent=active?'Exit preview':'In game';
  refreshGameButton();
}
function previewKeys(e){
  if(!playmat||e.ctrlKey||e.metaKey||e.altKey)return;
  if(e.key==='Escape'){
    e.preventDefault();
    e.stopImmediatePropagation();
    closePlaymat();
  }else if(e.currentTarget===window)e.stopImmediatePropagation();
}
window.addEventListener('keydown',previewKeys,true);
window.closePlaymat=()=>{
  if(!playmat)return;
  playmat.remove();
  playmat=null;
  setPlaying(false);
  grid.contentWindow.receive('resume','');
  if(returnFolder)grid.contentWindow.act('home');
  focusGrid();
};

gameButton.onclick=()=>{
  if(playmat)return closePlaymat();
  refreshGameButton();
  if(gameButton.disabled)return;
  const app=grid.contentWindow;
  returnFolder=false;
  // Open only a populated game folder. Never invoke Open on a game or launch a pin.
  if(last.folder&&last.id&&last.hubKey!=='media'){
    app.act('folder',last.index);
    returnFolder=!last.folder;
  }
  const game=last.folder||!last.id?
    {title:'Alpine Rush',system:'3DS',art:app.demoArt(0),id:'demo0'}:last;
  let prefs;
  try{prefs=JSON.parse(app.localStorage.getItem('thorbit-r3'));}catch{}
  const style=app.playmatSettings(game.id,game.system);
  const data={
    spotlight:style.face==='Spotlight',gallery:style.face==='Gallery',labels:last.labels!==false,
    tools:prefs?.gameTools!==false,dim:prefs?.idleDim!==false,
    motion:style.motion,spinRate:style.spinRate,blackAfter:style.blackAfter,
    delay:Math.max(5,Math.min(3600,style.delay||5)),
    level:style.level,
    title:game.title,system:game.system,
    art:/^(data:image\/(?:svg\+xml|png|jpeg|webp)[,;]|blob:)/i.test(game.art)?game.art:'',
    theme:last.theme,accent:last.accent,dark:grid.contentDocument.documentElement.dataset.tone==='dark',
    startedAt:Date.now()
  };
  const demoId=/^demo([0-9]+)$/.exec(game.id);
  if(demoId&&game.art===app.demoArt(Number(demoId[1])))data.poster=app.demoArt(Number(demoId[1]),true);
  app.receive('pause','');
  const panel=document.createElement('iframe');
  panel.id='playmat';
  panel.name='cartigan-playmat';
  panel.title='In-game companion preview';
  panel.onload=()=>{
    if(panel!==playmat)return;
    panel.contentWindow.addEventListener('keydown',previewKeys,true);
    panel.contentWindow.showPlaymat(data);
  };
  playmat=panel;
  setPlaying(true);
  frame.classList.remove('swap');
  stage.contentWindow.showHero({...last,...game,folder:false,swapped:false,companion:null});
  panel.srcdoc=page('__PLAYMAT__');
  frame.append(panel);
  gameButton.focus({preventScroll:true});
};

const finishes=[...document.querySelectorAll('button[data-finish]')];
function finish(name){
  if(!finishes.some(b=>b.dataset.finish===name))name='pearl';
  document.body.dataset.finish=name;
  for(const b of finishes)b.setAttribute('aria-pressed',String(b.dataset.finish===name));
}
let remembered;
try{remembered=localStorage.getItem('cartigan-simulator-finish');}catch{}
finish(remembered);
for(const b of finishes)b.onclick=()=>{
  finish(b.dataset.finish);
  try{localStorage.setItem('cartigan-simulator-finish',b.dataset.finish);}catch{}
  focusGrid();
};
const zoom=document.getElementById('zoom');
zoom.setAttribute('aria-pressed',String(document.body.classList.contains('large')));
zoom.onclick=()=>{
  if(document.body.classList.contains('docked')){
    document.body.classList.toggle('theater');focusGrid();return;
  }
  zoom.setAttribute('aria-pressed',String(document.body.classList.toggle('large')));
  focusGrid();
};
const input=key=>{focusGrid();grid.contentWindow.receive?.('input',key);};
const home=()=>{grid.contentWindow.receive?.('homePressed','');focusGrid();};
const hubMark=document.getElementById('hub-mark');
hubMark.style.cursor='pointer';
hubMark.onclick=()=>{input('hub');focusGrid();};
hubMark.onkeydown=e=>{if(!e.repeat&&['Enter',' '].includes(e.key)){e.preventDefault();hubMark.click();}};
document.getElementById('sim-home').onclick=home;
document.getElementById('device-home').onclick=home;
document.querySelectorAll('[data-key]').forEach(button=>{
  button.onclick=()=>{input(button.dataset.key);focusGrid();};
});
for(const stick of document.querySelectorAll('.stick')){
  let origin=null,dir='',timer,dragged=false;
  const right=stick.classList.contains('right');
  const stop=()=>{clearTimeout(timer);dir='';};
  const repeat=()=>{if(dir){input(dir);timer=setTimeout(repeat,150);}};
  const release=()=>{
    if(!origin)return;
    stop();origin=null;
    stick.style.removeProperty('--x');stick.style.removeProperty('--y');
    focusGrid();
  };
  stick.onpointerdown=e=>{
    if(e.button!==0||origin)return;
    origin={x:e.clientX,y:e.clientY,p:e.pointerId};dragged=false;
    stick.setPointerCapture(e.pointerId);
  };
  stick.onpointermove=e=>{
    if(!origin||origin.p!==e.pointerId)return;
    const x=e.clientX-origin.x,y=e.clientY-origin.y,r=Math.hypot(x,y),reach=stick.clientWidth*.17;
    const scale=Math.min(1,reach/Math.max(1,r));
    stick.style.setProperty('--x',x*scale+'px');stick.style.setProperty('--y',y*scale+'px');
    if(r<Math.max(5,reach*.6))return stop();
    dragged=true;
    const next=Math.abs(x)>Math.abs(y)?(right?(x<0?'l':'r'):(x<0?'left':'right')):(y<0?'up':'down');
    if(next!==dir){stop();dir=next;input(dir);timer=setTimeout(repeat,400);}
  };
  stick.onclick=e=>{if(!dragged||e.detail===0)input(stick.dataset.key);dragged=false;focusGrid();};
  stick.onlostpointercapture=stick.onpointercancel=stick.onpointerup=e=>{if(e.pointerId===origin?.p)release();};
  window.addEventListener('blur',release);
  document.addEventListener('visibilitychange',()=>{if(document.hidden)release();});
}

// The launcher retains keyboard ownership. The physical buttons mirror its input.
(()=>{
 const guide=document.querySelector('#keymap'), button=document.querySelector('#map-open');
 const release=()=>document.querySelectorAll('button.down,#hub-mark.down').forEach(b=>b.classList.remove('down'));
 const help=()=>{release();if(!guide.open)guide.showModal();};
 button.onclick=help;guide.querySelector('button').onclick=()=>guide.close();
 guide.onclose=()=>focusGrid();
 guide.addEventListener('click',e=>{if(e.target!==guide)return;const r=guide.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)guide.close()});
 const keys={arrowleft:'left',arrowup:'up',arrowright:'right',arrowdown:'down',enter:'a',escape:'b',x:'x',y:'y',s:'start','/':'select',v:'r3',m:'quick'};
 const cap=k=>{
   if(k==='w')return swap;
   if(k==='h')return hubMark;
   if(!keys[k])return null;
   const selector='[data-key="'+keys[k]+'"]';
   if(document.body.classList.contains('docked')){
     const remote=document.querySelector('#tv-remote '+selector);
     if(remote?.getClientRects().length)return remote;
   }
   return document.querySelector(selector);
 };
 function feedback(w){
   w.addEventListener('keydown',e=>{
    if(e.repeat||e.metaKey||e.altKey||e.ctrlKey||e.isComposing||e.target.closest?.('input,textarea,[contenteditable=true]'))return;
    if(e.key==='?'){e.stopImmediatePropagation();e.preventDefault();if(guide.open)guide.close();else help();return}
    if(!guide.open)cap(e.key.toLowerCase())?.classList.add('down');
   },true);
   w.addEventListener('keyup',e=>{
     const k=e.key.toLowerCase();
     if(keys[k])document.querySelectorAll('[data-key="'+keys[k]+'"].down').forEach(b=>b.classList.remove('down'));
     else cap(k)?.classList.remove('down');
   },true);
   w.addEventListener('blur',release);
 }
 feedback(window);
 stage.addEventListener('load',()=>feedback(stage.contentWindow),{once:true});
 grid.addEventListener('load',()=>feedback(grid.contentWindow),{once:true});
 new MutationObserver(release).observe(frame,{attributes:true,attributeFilter:['class']});
})();
// Keep keyboard commands available when the case or upper display has focus.
(()=>{
 const guide=document.getElementById('keymap');
 const shellShortcut=e=>{
   if(guide.open||e.repeat||e.defaultPrevented||e.isComposing||e.ctrlKey||e.metaKey||e.altKey||e.target.closest?.('input,textarea,[contenteditable=true]'))return;
   const action=/^[1-4]$/.test(e.key)?'ribbon'+e.key:{m:'quick',w:'swap',h:'hub',s:'start',escape:'b',q:'l',e:'r',x:'x',y:'y',v:'r3','/':'select',arrowup:'up',arrowdown:'down',arrowleft:'left',arrowright:'right'}[e.key.toLowerCase()];
   if(!action)return;
   e.preventDefault();input(action);focusGrid();
 };
 window.addEventListener('keydown',shellShortcut);
 stage.addEventListener('load',()=>stage.contentWindow.addEventListener('keydown',shellShortcut),{once:true});
 document.addEventListener('visibilitychange',()=>{if(document.hidden)document.querySelectorAll('.down').forEach(el=>el.classList.remove('down'))});
 const auto=matchMedia('(max-width:620px), (max-height:590px) and (min-aspect-ratio:6/5)');
 let manual=false;
 function label(){
   const big=document.body.classList.contains(document.body.classList.contains('docked')?'theater':'large');
   zoom.title=document.body.classList.contains('docked')?(big?'Fit TV':'Enlarge TV'):(big?'Restore handheld':'Focus view');
   zoom.setAttribute('aria-pressed',String(big));
   zoom.setAttribute('aria-label',zoom.title);
 }
 auto.addEventListener('change',()=>{if(!manual)document.body.classList.toggle('large',auto.matches);label()});
 zoom.addEventListener('click',()=>{if(!document.body.classList.contains('docked'))manual=true;label()});
 new MutationObserver(label).observe(document.body,{attributes:true,attributeFilter:['class']});
 function quickPosition(){
   const hint=grid.contentDocument?.querySelector('.cq-position');
   if(!hint||!hint.textContent.startsWith('Grid returns'))return;
   const sideBySide=document.body.classList.contains('large')&&matchMedia('(min-width:530px) and (min-aspect-ratio:1/1)').matches;
   const swapped=swap.getAttribute('aria-pressed')==='true';
   const pos=sideBySide?(swapped?'left':'right'):(swapped?'above':'below');
   if(hint.textContent!=='Grid returns '+pos)hint.textContent='Grid returns '+pos;
 }
 new MutationObserver(quickPosition).observe(frame,{attributes:true,attributeFilter:['class']});
 new MutationObserver(quickPosition).observe(document.body,{attributes:true,attributeFilter:['class']});
 window.addEventListener('resize',quickPosition);
 label();
})();

