// This companion receives a read-only snapshot of the selected title. Actions
// identify that exact snapshot and are revalidated by the launcher.
(()=>{
  'use strict';
  const stage=document.querySelector('.showcase'),mount=document.getElementById('object');
  const plane=mount.querySelector('.float-plane');
  const label=document.getElementById('name'),subtitle=document.getElementById('subtitle');
  const shadow=document.getElementById('contact');
  const glance=document.getElementById('glance');
  const day=document.getElementById('day'),now=document.getElementById('now'),charge=document.getElementById('charge');
  const image=u=>typeof u==='string'&&/^(data:image\/|blob:|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(u)?u:'';
  let paused=false,lastOpening=0,opening=false,flight=null,requested=[],visibleId='',visibleHub='',artEpoch=0;
  let pending=Promise.resolve(),lastTheme=[],lastStatus='';
  // Snapshot keys may include entire data URLs. Keep only the strings we
  // actually display and compare by value without serializing their pixels.
  const unchanged=(next,previous)=>next.length===previous.length&&next.every((x,i)=>x===previous[i]);
  function stageValue(name,value){
    if(stage.dataset[name]!==value)stage.dataset[name]=value;
  }
  function relay(method,...args){
    if(window.StageBridge)window.StageBridge[method](...args);
    else if(window.parent!==window)window.parent['stage'+method[0].toUpperCase()+method.slice(1)]?.(...args);
  }
  function syncOpening(intro){
    if(!intro){if(opening)Motion.skip();opening=false;return;}
    const {at,name}=intro;
    if(paused||!Number.isFinite(at)||at<=lastOpening||!Motion.boots.includes(name))return;
    lastOpening=at;
    opening=true;
    Motion.boot(name,at,document.documentElement.dataset.screen,()=>relay('skip'))
      .finally(()=>{if(lastOpening===at)opening=false;});
  }
  function folderModel(){
    const folder=document.createElement('div');
    folder.className='ld-model folio';
    folder.innerHTML='<div class="cover-back"><i></i></div><div class="spine"></div>'+
      '<div class="gusset"></div><div class="gusset other"></div>'+
      '<div class="inserts"><span></span><span></span><span></span></div><div class="pocket"></div>';
    const stamp=document.createElement('img');
    stamp.src='brand.webp';stamp.alt='';
    folder.querySelector('.cover-back').append(stamp);
    return folder;
  }
  function printFolder(model,key,inserts,images){
    const front=model.querySelector('.pocket');
    if(front.dataset.emblem!==key){
      front.dataset.emblem=key;
      const emblem=window.folderEmblem(key);
      if(emblem)front.innerHTML=emblem;
      else front.replaceChildren(model.querySelector('.cover-back img').cloneNode());
    }
    model.querySelectorAll('.inserts span').forEach((slot,i)=>{
      const insert=inserts[i],photo=images[i];
      slot.hidden=!insert;
      slot.replaceChildren();
      slot.style.removeProperty('--print-hue');
      if(photo)slot.append(photo);
      else if(insert?.code){
        const mark=document.createElement('b');
        mark.textContent=insert.code;
        slot.style.setProperty('--print-hue',insert.hue);
        slot.append(mark);
      }
    });
  }
  // Keep the rotating mesh and its playback head alive. Change only the
  // printed label once the new pixels are ready, ignoring superseded loads.
  // Share only pending image work. Keep at most one small fan of requests
  // per in-flight scene and let the browser own the decoded pixel cache.
  const loading=new Map();
  function loadArt(url){
    if(!url)return null;
    const found=loading.get(url);
    if(found)return found.then(image=>image?.cloneNode(false)||null);
    const task=decodeArt(url);
    if(loading.size>=12)loading.delete(loading.keys().next().value);
    loading.set(url,task);
    const clear=()=>{if(loading.get(url)===task)loading.delete(url);};
    task.then(clear,clear);
    return task;
  }
  async function decodeArt(url){
    if(!url)return null;
    const img=new Image();
    img.alt='';img.src=url;
    try{await img.decode();return img;}catch{return null;}
  }
  // Retire the previous object only after the new artwork has decoded. The
  // live mesh stays first and keeps its own independent animation.
  let exchange=null,visibleIndex=null,requestedIndex=null,visibleEpoch=0;
  let cancelPlaceholder=null;
  function endExchange(){
    if(!exchange)return;
    clearTimeout(exchange.cleanup);
    exchange.echo?.remove();
    for(const a of exchange.tracks)a.cancel();
    exchange=null;
    delete stage.dataset.exchange;
  }
  function exchangeModels(previous,next,pose,direction){
    const swap=previous!==next,isFolder=next.classList.contains('folio');
    const run=exchange={tracks:[],echo:null};
    function animate(element,keys,duration,reverse=false){
      const a=element.animate(keys,{duration,fill:'both',direction:reverse?'reverse':'normal'});
      run.tracks.push(a);
      return a;
    }
    const ease='cubic-bezier(.22,.72,.26,1)';
    // The folder name glides in from the same side as the selected cover.
    // Its count travels a fraction farther and settles with the last fan wing.
    // Preserve the baseline and full ink throughout, including on narrow screens.
    if(isFolder&&!swap){
      if(direction && stage.dataset.labels!=='false'){
        const slide=(element,offset,duration)=>animate(element,[
          {transform:'translateX('+direction*offset+'vw)',easing:'cubic-bezier(.23,.69,.31,1)'},
          {transform:'translateX(0)'}
        ],duration);
        slide(label.parentElement,1.08,200);
        if(subtitle.textContent)slide(subtitle,.32,235);
      }
    }else{
      animate(label.parentElement,[
        {translate:swap?'0 .33em':direction*.26+'em .18em',easing:ease},
        {translate:'0 0'}
      ],swap?250:185);
    }
    let last;
    if(!swap&&!isFolder){
      // Tilt toward the new selection and rock back once. Using the hand
      // layer keeps the turntable clock running, including in old WebViews
      // that ignore individual translate, rotate and scale properties.
      const side=direction||1;
      const pose=(x,y,yaw,roll,scale)=>
        'translate('+side*x+'%,'+y+'%) rotateY('+side*yaw+'deg) rotateZ('+side*roll+'deg) scale('+scale+')';
      const rest=pose(0,0,0,0,1);
      last=animate(mount,[
        {transform:rest,easing:'cubic-bezier(.2,.64,.36,1)'},
        {transform:pose(2.8,-1.25,9,1.4,1.025),offset:.31,easing:'ease-in-out'},
        {transform:pose(-.46,.62,-1.6,-.28,.993),offset:.74,easing:'ease-out'},
        {transform:rest}
      ],360);
    }else if(!swap){
      // Individual transforms leave the CSS turntable and drag pose intact.
      // Each fan wing trails the change by a slightly different amount.
      const side=direction||1;
      const lean=n=>'0 1 .18 '+(n*side)+'deg';
      last=animate(next,[
        {rotate:lean(0),translate:'0 0',easing:ease},
        {rotate:lean(8),translate:(side*1.45)+'% -1.6%',offset:.3,easing:'ease-in-out'},
        {rotate:lean(-1.3),translate:'0 .25%',offset:.78,easing:'ease-out'},
        {rotate:lean(0),translate:'0 0'}
      ],240);
      next.querySelectorAll('.inserts span').forEach((slot,i)=>{
        const wing=[-1,1,0][i];
        animate(slot,[
          {rotate:'0deg',translate:'0 0',easing:ease},
          {rotate:wing*5+'deg',translate:wing*7+'% '+(wing?'-4%':'-9%'),
            offset:.34+side*wing*.075,easing:'ease-in-out'},
          {rotate:'0deg',translate:'0 0'}
        ],235);
      });
    }else{
      const closing=isFolder;
      stage.dataset.exchange=closing?'closing':'opening';
      const folder=closing?next:previous,cart=closing?previous:next;
      // Move the outgoing mesh, including its decoded bitmaps, instead of
      // cloning it. Only the live object accepts taps or controller input.
      run.echo=previous;
      previous.inert=true;
      previous.setAttribute('aria-hidden','true');
      previous.classList.add('stage-echo');
      if(!closing)previous.classList.remove('ld-model');
      previous.style.transform=pose;
      plane.append(previous);
      function track(el,frames){
        if(frames[0].offset>0)frames.unshift({...frames[0],offset:0});
        const end=frames[frames.length-1];
        if(end.offset<1)frames.push({...end,offset:1});
        return animate(el,frames,closing?335:390,closing);
      }
      animate(previous,[{transform:pose,easing:'ease-out'},
        {transform:'rotateX(-8deg) rotateY(-9deg) rotateZ(-3deg)'}],155);
      track(folder.querySelector('.pocket'),[
        {transform:'translateZ(.75em) rotateX(-12deg)',easing:'ease-in-out'},
        {transform:'translateZ(.75em) rotateX(-58deg)',offset:.48}
      ]);
      folder.querySelectorAll('.inserts span').forEach((card,i)=>{
        const side=[-1,1,0][i];
        if(side)track(card,[{translate:'0 0',rotate:'0deg',easing:'ease-in-out'},
          {translate:(side*18)+'% -14%',rotate:(side*9)+'deg',offset:.5}]);
        else track(card,[{translate:'0 0',opacity:1},{translate:'0 -10%',opacity:1,offset:.25},
          {translate:'0 -14%',opacity:0,offset:.33}]);
      });
      track(folder,[
        {translate:'0 0',scale:1,opacity:1,easing:'ease-in'},
        {translate:'0 6% -1.6em',scale:.94,opacity:1,offset:.46,easing:'ease-in-out'},
        {translate:'0 25% -5em',scale:.68,opacity:0,offset:.84}
      ]);
      last=track(cart,[
        {translate:'0 -13% 1em',scale:.60,opacity:0,offset:.24},
        {translate:'0 -14% 2em',scale:.64,opacity:1,offset:.32,easing:'ease-in-out'},
        {translate:'0 -11% 3em',scale:.72,opacity:1,offset:.47,easing:ease},
        {translate:'0 -2% .5em',scale:1.015,opacity:1,offset:.81,easing:'ease-out'},
        {translate:'0 0 0',scale:1,opacity:1}
      ]);
    }
    const finish=()=>{if(run===exchange)endExchange();};
    last.onfinish=last.oncancel=finish;
    run.cleanup=setTimeout(finish,swap?438:isFolder?288:408);
  }
  // Keep inspection separate from drag and insertion. The rotor turns the
  // existing mesh with the idle phase and decoded cover still attached.
  let inspection=null,plate=null;
  function showSide(){
    const showing=inspection&&inspection.id===visibleId&&visibleEpoch===artEpoch;
    const rear=!!(showing&&inspection.rear);
    stageValue('side',rear?'back':'front');
    if(!showing){
      if(plate){
        plate.remove();plate=null;
        if(visibleId)mount.setAttribute('aria-label','Launch '+savedTitle);
      }
      return;
    }
    mount.setAttribute('aria-label',(rear?'Show cover of ':'Turn cartridge for ')+savedTitle);
    const face=plane.firstElementChild.querySelector('.ld-reverse');
    if(!plate){
      plate=document.createElement('strong');
      plate.className='pack-info';
      plate.append(document.createElement('b'),document.createElement('small'));
    }
    if(plate.parentElement!==face)face.append(plate);
    if(plate.firstChild.textContent!==savedSystem)plate.firstChild.textContent=savedSystem;
    if(plate.lastChild.textContent!==inspection.history)plate.lastChild.textContent=inspection.history;
  }
  function inspect(data){
    const key=data.inspectKey;
    const next=key&&data.inspectId===data.id&&!data.folder&&!data.insertion&&
      !data.opening&&!data.companion&&!data.saver?{key,id:data.id,rear:!!data.rear,
        history:String(data.history||'').slice(0,48)}:null;
    if(!next&&!inspection)return;
    if(next?.key!==inspection?.key){
      // A finger pressed on an earlier sheet must never launch its game.
      blockTap=true;
      cancelTurn();endExchange();
    }
    inspection=next;
    stage.toggleAttribute('data-inspect',!!next);
  }
  function select(data,title,system){
    const folder=!!data.folder;
    const id=String(data.id||'');
    const art=image(data.art),arts=folder&&Array.isArray(data.arts)?data.arts:[];
    // Keep the three physical slots stable for folding and reverse motion.
    // A pair uses the center and right slots. Empty folders stay empty.
    const prints=folder&&Array.isArray(data.prints)?data.prints:[];
    const size=Math.max(prints.length,arts.length,art?1:0);
    const positions=size===2?[-1,1,0]:[1,2,0];
    const inserts=folder?positions.map(i=>{
      if(i<0||i>=size)return null;
      const ink=prints[i];
      return {url:image(arts[i])||(!i?art:''),code:String(ink?.code||'').slice(0,4),
        hue:Number.isFinite(ink?.hue)?ink.hue:0};
    }):[];
    const urls=folder?inserts.map(x=>x?.url||''):[art];
    const hubKey=folder?String(data.hubKey||''):'';
    const count=folder&&Number.isSafeInteger(data.folderCount)&&data.folderCount>=0?data.folderCount:null;
    const key=[id,title,system,count,folder,hubKey,folder?data.color:null,...urls];
    for(const insert of inserts)key.push(insert?.code,insert?.hue);
    requestedIndex=Number.isInteger(data.index)?data.index:null;
    if(unchanged(key,requested)){
      // A repeated snapshot during decode still belongs to the incoming folder.
      // Preserve the outgoing index until the pixels and heading commit together.
      if(visibleEpoch===artEpoch)visibleIndex=requestedIndex;
      if(inspection||plate)showSide();
      return;
    }
    endExchange();
    cancelTurn();
    requested=key;
    cancelPlaceholder?.();
    cancelPlaceholder=null;
    const epoch=++artEpoch;
    const old=plane.firstElementChild;
    const same=old&&folder===old.classList.contains('folio');
    let animate=old&&canTurn()&&stage.dataset.changes==='on'&&
      (!same||visibleHub!==hubKey||(!folder&&visibleId!==id)||savedTitle!==title);
    let model=same?plane.firstElementChild:folder?folderModel():null;
    if(!same&&!folder){
      const box=document.createElement('template');
      box.innerHTML=window.heroModel({title,system,art:''}).trim();
      model=box.content.firstElementChild;
    }
    function commit(images){
      if(epoch!==artEpoch)return;
      const move=animate&&!grip&&!settle&&canTurn()&&stage.dataset.changes==='on';
      animate=false; // An SD-card timeout can be followed by a late decode.
      const pose=move&&!same?getComputedStyle(old).transform:null;
      if(folder){
        model.style.setProperty('--cloth',/^#[0-9a-f]{6}$/i.test(data.color)?data.color:'var(--accent)');
        printFolder(model,hubKey,inserts,images);
      }else{
        model.style.setProperty('--hue',window.coverHue(title));
        // Reprint the same physical shell when navigating the library.
        window.heroModel.relabel(model,system);
        model.querySelector('.pack-code').textContent=window.heroModel.serial(title,system);
        const cover=model.querySelector('.ld-cover'),text=cover.querySelector('strong');
        text.textContent=title;
        cover.replaceChildren(text,...(images[0]?[images[0]]:[]));
      }
      if(plane.firstElementChild!==model)plane.replaceChildren(model);
      stageValue('piece',folder?'folder':'game');
      savedTitle=title;savedSystem=system;savedCount=count;
      if(!companionKey)caption(title,system,count);
      visibleId=folder?'':id;
      visibleHub=hubKey;
      mount.setAttribute('aria-label',visibleHub?'Open Console hub for '+title:visibleId?'Launch '+title:title);
      mount.tabIndex=visibleId||visibleHub?0:-1;
      mount.setAttribute('role',visibleId||visibleHub?'button':'img');
      const index=requestedIndex;
      let delta=index===null||visibleIndex===null?0:index-visibleIndex;
      if(data.total>2&&Math.abs(delta)===data.total-1)delta=-delta;
      visibleEpoch=epoch;
      visibleIndex=index;
      showSide();
      if(move)exchangeModels(old,model,pose,Math.sign(delta));
    }
    if(!old||!urls.some(Boolean))commit([]);
    if(!urls.some(Boolean)){pending=Promise.resolve();return;}
    // An inaccessible SD card must not leave the previous game's label in
    // place indefinitely. Its slow response may fill the current label later.
    let timeout;
    const decoded=Promise.all(urls.map(loadArt)).then(images=>{
      clearTimeout(timeout);
      if(epoch!==artEpoch)return;
      cancelPlaceholder=null;
      if(flight?.running)flight.onRestore=()=>commit(images);
      else commit(images);
    });
    pending=Promise.race([decoded,new Promise(resolve=>{
      cancelPlaceholder=()=>{clearTimeout(timeout);resolve();};
      timeout=setTimeout(()=>{cancelPlaceholder=null;commit([]);resolve();},190);
    })]);
  }
  // Keep the currently decoded library model in place while a lounge is open.
  // Late cover decodes must not overwrite the lounge caption.
  const recordHost=document.getElementById('record-stage');
  const passportHost=document.getElementById('passport-stage');
  let companionKey='',savedTitle='',savedSystem='',savedCount=null;
  const plaque=label.parentElement;
  const digits=new Intl.NumberFormat();
  function caption(title,detail,count=null){
    // Commit title and count with the decoded model. A lounge owns its caption
    // until it closes, even when a cover finishes loading behind it.
    label.textContent=title;
    plaque.classList.toggle('collection',count!==null);
    plaque.classList.toggle('long',count!==null&&Array.from(title).length>=13);
    if(count===null){
      subtitle.removeAttribute('aria-label');
      subtitle.textContent=detail;
    }else{
      const amount=digits.format(count);
      subtitle.textContent=amount;
      subtitle.setAttribute('aria-label',amount+(count===1?' title':' titles'));
    }
  }
  function paintLounge(info){
    const next=info?JSON.stringify(info):'';
    if(next===companionKey)return;
    companionKey=next;
    const record=info?.kind==='record',player=info?.kind==='passport';
    recordHost.hidden=!record;
    passportHost.hidden=!player;
    if(record||player)stageValue('companion',info.kind);
    else delete stage.dataset.companion;
    if(record){
      window.paintRecord(recordHost,info);
      caption(info.track,(info.playing?'Now playing':'Stopped')+'  ·  '+String(info.index+1).padStart(2,'0')+' / '+info.count);
    }else if(player){
      window.paintPassport(passportHost,info);
      caption(info.editing?'Avatar studio':'Player lounge',info.editing?'Live preview':'My passport');
    }else{
      caption(savedTitle,savedSystem,savedCount);
    }
  }
  function activate(){
    if(inspection){
      if(free()&&inspection.id===visibleId&&visibleEpoch===artEpoch)relay('turn',inspection.key);
      return;
    }
    if(!companionKey&&!paused&&!flight&&!opening&&visibleHub&&visibleHub===stage.dataset.hubKey){
      relay('hub',visibleHub);return;
    }
    if(!companionKey&&!paused&&!flight&&!opening&&visibleId&&visibleId===stage.dataset.game)relay('activate',visibleId);
  }
  // Let a horizontal finger sweep turn the existing model, independently of
  // its idle animation. The parent is also the launch carriage, so release it
  // before an insertion, a display change or any new selection.
  const reduced=matchMedia('(prefers-reduced-motion:reduce)');
  let grip=null,settle=null,blockTap=false;
  const free=()=>!paused&&!opening&&!flight&&!companionKey&&!document.hidden;
  const canTurn=()=>free()&&stage.dataset.spin==='true'&&!reduced.matches;
  const turn=degrees=>'rotateY('+degrees+'deg)';
  function cancelTurn(){
    if(!grip&&!settle)return;
    if(grip)blockTap=true;
    const id=grip?.id;
    grip=null;
    if(id!=null&&mount.hasPointerCapture?.(id))mount.releasePointerCapture(id);
    settle?.cancel();settle=null;
    mount.style.removeProperty('transform');
    delete stage.dataset.turning;
  }
  mount.addEventListener('pointerdown',event=>{
    endExchange();
    if(!event.isPrimary||event.button!==0){cancelTurn();return;}
    blockTap=!free();
    if(blockTap)return;
    grip={id:event.pointerId,x:event.clientX,y:event.clientY,at:event.timeStamp,
      width:Math.max(1,mount.offsetWidth),angle:0,offset:0,speed:0,drag:false};
    if(event.isTrusted)mount.setPointerCapture?.(event.pointerId);
  });
  function drag(event){
    const g=grip;
    if(!g||g.id!==event.pointerId)return;
    const dx=event.clientX-g.x,dy=event.clientY-g.y;
    if(!g.drag){
      if(Math.hypot(dx,dy)<(event.pointerType==='touch'?9:5))return;
      blockTap=true;
      if(inspection||Math.abs(dy)>Math.abs(dx)||!canTurn()){cancelTurn();return;}
      if(settle){
        // Re-grabbing during the short coast starts from the visible angle.
        const pose=getComputedStyle(mount).transform;
        if(pose!=='none'&&window.DOMMatrixReadOnly){
          const m=new DOMMatrixReadOnly(pose);
          g.angle=g.offset=Math.atan2(-m.m13,m.m11)*180/Math.PI;
        }
        settle.cancel();settle=null;
      }
      stage.dataset.turning='drag';g.drag=true;
    }
    const angle=g.offset+dx*200/g.width;
    const dt=Math.max(1,event.timeStamp-g.at);
    if(angle!==g.angle||dt>70){
      g.speed=Math.max(-1.4,Math.min(1.4,(angle-g.angle)/dt));
      g.at=event.timeStamp;g.angle=angle;
      mount.style.transform=turn(angle);
    }
  }
  mount.addEventListener('pointermove',drag);
  mount.addEventListener('pointerup',event=>{
    if(grip?.id!==event.pointerId)return;
    drag(event);
    const g=grip;grip=null;
    if(!g?.drag)return;
    stage.dataset.turning='coast';
    const end=Math.round((g.angle+g.speed*78)/360)*360;
    mount.style.removeProperty('transform');
    const coast=settle=mount.animate([{transform:turn(g.angle)},{transform:turn(end)}],
      {duration:180+Math.min(340,Math.abs(end-g.angle)*1.45),easing:'cubic-bezier(.19,.72,.27,1)'});
    coast.onfinish=()=>{
      if(settle!==coast)return;
      settle=null;delete stage.dataset.turning;
    };
  });
  for(const name of ['pointercancel','lostpointercapture'])mount.addEventListener(name,event=>{
    if(grip?.id===event.pointerId)cancelTurn();
  });
  window.addEventListener('blur',cancelTurn);
  window.addEventListener('resize',cancelTurn);
  window.addEventListener('resize',endExchange);
  reduced.addEventListener?.('change',cancelTurn);
  reduced.addEventListener?.('change',endExchange);
  mount.addEventListener('dragstart',event=>event.preventDefault());
  mount.addEventListener('click',event=>{
    // Some WebViews synthesize a click after releasing pointer capture.
    if(blockTap&&event.detail){event.preventDefault();return;}
    if(!grip)activate();
  });
  mount.addEventListener('keydown',e=>{
    if((e.key==='Enter'||e.key===' ')&&!e.repeat){e.preventDefault();if(!grip)activate();}
  });
  let watchClock=false;
  const idleClock=window.createIdleClock?.(()=>{
    // Reuse the stage’s non-launching dismissal signal while idle.
    if(idleClock.active||(watchClock&&!opening&&!flight))relay('skip');
  });
  function pause(){
    if(!free()){cancelTurn();endExchange();}
    clockState();
    const quiet=paused||document.hidden||!!flight?.running||!!idleClock?.active;
    stage.classList.toggle('paused',quiet);
    Themes.pause?.(quiet);
  }
  window.pauseHero=v=>{paused=!!v;if(paused)Motion.skip();pause();};
  document.addEventListener('visibilitychange',pause);
  function restore(){
    if(!flight)return;
    for(const animation of flight.animations)animation.cancel();
    shadow.replaceChildren();
    shadow.style.removeProperty('width');
    flight.onRestore?.();
    flight=null;
    delete stage.dataset.insertion;
    pause();
  }
  // CSS perspective stays fixed. The outer object travels to the physical
  // hinge, while its existing inner model rotates from the exact live pose.
  async function insert(token,swapped,launchMotion){
    const run=flight={token,animations:[],running:false};
    await pending;
    if(run!==flight)return;
    const model=plane.firstElementChild;
    if(!model||model.classList.contains('folio')||!visibleId||visibleId!==stage.dataset.game)return;
    run.running=true;pause();
    stage.dataset.insertion='travel';
    const rect=mount.getBoundingClientRect();
    const target=swapped?-rect.bottom-innerHeight*.025:innerHeight-rect.top+innerHeight*.025;
    const reduce=reduced.matches||launchMotion===false||paused||document.hidden;
    const duration=reduce?1:1100;
    const animate=(el,frames)=>{
      const anim=el.animate(frames,{duration,fill:'forwards'});
      run.animations.push(anim);
      return anim;
    };
    const front='rotateX(0deg) rotateY(0deg) rotateZ(0deg)';
    animate(model,[
      {transform:getComputedStyle(model).transform,easing:'cubic-bezier(.24,.18,.29,1)'},
      {transform:front,offset:.41},{transform:front}
    ]);
    const move=x=>'translateY('+x+'px)';
    const travel=animate(mount,[
      {transform:move(0)},{transform:move(0),offset:.31,easing:'cubic-bezier(.36,.06,.47,1)'},
      {transform:move(target*.92),offset:.83,easing:'linear'},
      {transform:move(target*.93),offset:.89,easing:'cubic-bezier(.42,0,.63,1)'},
      {transform:move(target),offset:.97},{transform:move(target)}
    ]);
    const ground=document.getElementById('ground');
    const ellipse=getComputedStyle(ground).transform;
    animate(ground,[
      {transform:ellipse},{transform:ellipse,offset:.34},
      {transform:'scale(0)',offset:.61},{transform:'scale(0)'}
    ]);
    if(!reduce){
      // Clear the path without hiding or duplicating the selected artwork.
      animate(label.parentElement,[{opacity:1},{opacity:0,offset:.26},{opacity:0}]);
      if(swapped)animate(day.parentElement,[{opacity:1},{opacity:0,offset:.26},{opacity:0}]);
      animate(shadow,[{opacity:0},{opacity:1,offset:.36},{opacity:1}]);
      const width=Math.round(rect.width+innerHeight*.064);
      Motion.seatLight(shadow,width,swapped,animate);
      // This optional reflection cannot hold up the launch or acknowledge seating.
      relay('slot',token,width,Date.now());
    }
    try{
      await (travel.finished || new Promise((resolve,reject)=>{
        travel.onfinish=resolve;
        travel.oncancel=reject;
      }));
    }catch{return;}
    if(run!==flight)return;
    // Keep it seated until the launcher explicitly confirms exit/failure.
    stage.dataset.insertion='seated';
    relay('seated',token);
  }
  function tick(){
    const date=new Date();
    day.textContent=date.toLocaleDateString([],{weekday:'short',month:'short',day:'numeric'});
    const clock=new Intl.DateTimeFormat([],{hour:'numeric',minute:'2-digit'});
    const parts=clock.formatToParts(date).map(({type,value})=>{
      if(type!=='dayPeriod')return value;
      const suffix=document.createElement('small');suffix.textContent=value;return suffix;
    });
    now.replaceChildren(...parts);
  }
  let clockTimer=null;
  function clockState(){
    if(paused||document.hidden||idleClock?.active||(day.hidden&&now.hidden)){
      if(clockTimer!==null)clearInterval(clockTimer);
      clockTimer=null;
    }else if(clockTimer===null){
      tick();
      clockTimer=setInterval(tick,15000);
    }
  }
  clockState();
  window.showHero=(data={})=>{
    watchClock=!!data.watchClock;
    if(data.saver)idleClock?.show(data.saverStill);
    else if(idleClock?.active)idleClock.hide();
    const guide=document.getElementById('tour-note');
    const phrase=['','Your library lives here',data.theme,'One folder per system','Choose a game to begin'][Number(data.guideStep)];
    if(guide){
      // Repeated cover and clock updates share this stage with setup.
      // Leave an unchanged guide alone, including its accessibility state.
      const guiding=!!phrase;
      if(guide.hidden===guiding)guide.hidden=!guiding;
      if(guide.textContent!==(phrase||''))guide.textContent=phrase||'';
      stage.toggleAttribute('data-guiding',guiding);
      if(mount.inert!==guiding)mount.inert=guiding;
    }
    const token=String(data.insertion||'');
    if(flight&&flight.token===token)return;
    const changes=!(token||data.opening||data.companion||data.spin===false||data.transition==='Off');
    stageValue('changes',changes?'on':'off');
    if(!changes||document.documentElement.dataset.screen!==(data.swapped?'lower':'upper'))endExchange();
    if(token||data.opening||data.companion||data.spin===false||
       document.documentElement.dataset.screen!==(data.swapped?'lower':'upper'))cancelTurn();
    restore();
    const name=String(data.title||'Cartigan'),system=String(data.system||'');
    const title=data.folder?window.collectionTitle(data.hubKey,name):name;
    const widgets=data.widgets||[];
    const root=document.documentElement;
    root.dataset.clean=data.clean?'yes':'no';
    root.dataset.shapes=['Off','Full'].includes(data.shapes)?data.shapes:'Soft';
    const detail=data.companion||data.opening?'':String(data.glance||'').slice(0,42);
    const status=JSON.stringify([widgets,data.battery,data.charging,detail]);
    if(status!==lastStatus){
      lastStatus=status;
      day.hidden=!widgets.includes('Date');now.hidden=!widgets.includes('Clock');
      updatePower(charge,widgets.includes('Battery')?data.battery:-1,data.charging,data.spin!==false&&!paused);
      charge.parentElement.hidden=now.hidden&&charge.hidden;
      glance.hidden=!detail;
      glance.textContent=detail;
      day.parentElement.hidden=day.hidden&&now.hidden&&charge.hidden&&glance.hidden;
      clockState();
    }
    const theme=Themes.names.includes(data.theme)?data.theme:'Mint Waves';
    const scenery=data.scenery??(data.spin!==false);
    const colors=[theme,data.accent,data.wallpaper,data.photoURL,data.dim,data.swapped,scenery,data.wallCompat,data.wallPace,data.upperIcons,data.lowerIcons,data.shapes];
    if(!unchanged(colors,lastTheme)){
      document.documentElement.dataset.screen=data.swapped?'lower':'upper';
      Themes.apply(theme,data.accent,data.wallpaper||'Auto',scenery,data.photoURL,data.dim,data.wallCompat,data);
      lastTheme=colors;
    }
    stageValue('hubKey',data.folder?String(data.hubKey||''):'');
    stageValue('game',data.folder?'':String(data.id||''));
    stageValue('shell',data.shell||'Pearl');
    stageValue('spin',String(data.spin!==false));
    const collection=data.folder&&data.hubKey!=='media'&&!data.companion;
    const artOnly=collection&&data.folderCaption==='Art only';
    stageValue('labels',String(data.labels!==false&&!artOnly));
    stageValue('counter',data.homeCounts===false||data.folderCaption==='Name only'?'off':'on');
    paintLounge(token||data.opening?null:data.companion);
    inspect(data);
    select(data,title,system);
    syncOpening(data.opening);
    pause();
    if(token)insert(token,!!data.swapped,data.launchMotion??data.spin);
  };
})();
