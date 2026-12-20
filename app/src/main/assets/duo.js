// Offline browser companion. Picked files never leave this tab.
window.Duo = (() => {
  'use strict';
  let active;
  const labels={gallery:'Gallery',photos:'Photos',music:'Music',video:'Video'};
  const types={gallery:'image',photos:'image',music:'audio',video:'video'};
  const samples=['Alpine Rush','Moonlit Harbor','Orbital Drift'];
  const covers=[0,4,2];
  const time=s=>Math.floor(s/60)+':'+String(Math.floor(s%60)).padStart(2,'0');

  // A short bell pattern provides a playable audio sample without external files.
  function chime(key){
    const rate=16000,length=rate*8;
    const data=new ArrayBuffer(44+length*2),v=new DataView(data);
    const word=(offset,s)=>[...s].forEach((c,i)=>v.setUint8(offset+i,c.charCodeAt(0)));
    const u16=(offset,n)=>v.setUint16(offset,n,true);
    const u32=(offset,n)=>v.setUint32(offset,n,true);
    word(0,'RIFF');u32(4,data.byteLength-8);word(8,'WAVEfmt ');u32(16,16);
    u16(20,1);u16(22,1);u32(24,rate);u32(28,rate*2);u16(32,2);u16(34,16);
    word(36,'data');u32(40,length*2);
    const notes=[0,7,12,14,16,14,12,7,5,12,16,19,17,12,7,0];
    for(let i=0;i<length;i++){
      const t=i/rate,local=t%.5;
      const phase=2*Math.PI*220*2**((notes[Math.floor(t*2)]+key*3)/12)*local;
      const amp=Math.min(1,local*80,(.5-local)*40)*Math.exp(-local*6);
      v.setInt16(44+i*2,5200*amp*(Math.sin(phase)+.28*Math.sin(phase*2)),true);
    }
    return new Blob([data],{type:'audio/wav'});
  }
  function open(kind,onClose){
    if(active||!Object.hasOwn(labels,kind))return;
    const gallery=types[kind]==='image',music=kind==='music';
    const dialog=document.createElement('dialog');
    active=dialog;
    dialog.className='duo';
    dialog.setAttribute('aria-label',labels[kind]+' dual screen preview');
    const el=(tag,cls,parent,text='')=>{
      const node=document.createElement(tag);
      node.className=cls;node.textContent=text;parent.append(node);return node;
    };
    const button=(parent,text,fn)=>{
      const b=el('button','',parent,text);b.onclick=fn;return b;
    };
    const frame=el('div','duo-frame',dialog);
    const top=el('div','duo-top',frame);
    const image=el('img','',top);image.alt='';
    const player=el(music?'audio':'video','',top);player.playsInline=true;
    const bottom=el('section','duo-bottom',frame);
    const bar=el('div','duo-bar',bottom);
    el('strong','',bar,labels[kind]+'   /   Preview');
    button(bar,'Close',()=>dialog.close());
    const title=el('h2','',bottom);
    const info=el('div','duo-info',bottom);
    info.setAttribute('role','status');
    const seek=el('input','',bottom);
    seek.type='range';seek.max=1000;seek.value=0;seek.setAttribute('aria-label','Seek');
    const row=el('div','duo-bar',bottom);
    button(row,'Previous',()=>move(-1));
    const action=button(row,'Play',toggle);
    button(row,'Next',()=>move(1));
    const queue=el('div','duo-list',bottom);
    const picker=el('input','',bottom);
    picker.type='file';picker.hidden=true;picker.accept=types[kind]+'/*';picker.multiple=true;
    button(bottom,'＋  Choose local files',()=>picker.click());
    let entries=samples.map((name,i)=>({name,i})),index=0,url='',fit=false;
    function reset(){
      player.pause();player.removeAttribute('src');player.load();
      if(url)URL.revokeObjectURL(url);
      url='';
    }
    function renderList(){
      queue.replaceChildren();
      entries.forEach(({name},i)=>button(queue,String(i+1).padStart(2,'0')+'   '+name,()=>select(i)));
    }
    function select(i,autoplay=false){
      reset();index=i;
      const {name,file}=entries[i];
      title.textContent=name;
      info.textContent=file?'Local file • This session':music?'Original sample • 8 seconds':gallery?'Sample artwork':'Sample poster • Choose a video below';
      const poster=!music&&!gallery&&!file;
      image.hidden=!(music||gallery||poster);
      player.hidden=music||gallery||poster;
      image.src=demoArt(covers[i%covers.length]);
      image.style.objectFit=fit?'cover':'contain';
      seek.hidden=gallery||poster;
      seek.value=0;
      action.textContent=gallery?(fit?'Fit':'Fill'):poster?'Choose video':'Play';
      Array.from(queue.children).forEach((b,k)=>b.setAttribute('aria-pressed',String(i===k)));
      queue.children[i].scrollIntoView({block:'nearest'});
      if(!file&&!music)return;
      url=URL.createObjectURL(file||chime(i));
      if(gallery)image.src=url;
      else {player.src=url;if(autoplay)toggle();}
    }
    function move(n){select((index+n+entries.length)%entries.length,!player.paused);}
    function toggle(){
      if(gallery){fit=!fit;image.style.objectFit=fit?'cover':'contain';action.textContent=fit?'Fit':'Fill';}
      else if(!url)picker.click();
      else if(player.paused)player.play().catch(e=>{if(e.name!=='AbortError')info.textContent='Cannot play this format in this browser.';});
      else player.pause();
    }
    picker.onchange=()=>{
      const list=Array.from(picker.files).filter(f=>f.type.startsWith(types[kind]+'/'));
      if(!list.length){info.textContent='Choose a supported '+types[kind]+' file.';return;}
      entries=list.map(file=>({name:file.name,file}));renderList();select(0);picker.value='';
    };
    player.onplaying=()=>action.textContent='Pause';
    player.onpause=()=>{if(!gallery&&url)action.textContent='Play';};
    player.onended=()=>{if(index+1<entries.length)select(index+1,true);};
    player.ontimeupdate=()=>{
      if(!Number.isFinite(player.duration)||!player.duration)return;
      seek.value=1000*player.currentTime/player.duration;
      info.textContent=time(player.currentTime)+'  /  '+time(player.duration);
    };
    seek.oninput=()=>{if(Number.isFinite(player.duration))player.currentTime=player.duration*seek.value/1000;};
    image.onerror=player.onerror=()=>{info.textContent='Unsupported file. Choose another.';};
    dialog.pad=key=>{
      if(key==="b")dialog.close();
      else if(key==="a"||key==="start")toggle();
      else if(["left","up","l"].includes(key))move(-1);
      else if(["right","down","r"].includes(key))move(1);
    };
    dialog.onkeydown=e=>{e.stopPropagation();if(e.key==='Escape'){e.preventDefault();dialog.close();}};
    dialog.onclose=()=>{reset();dialog.remove();active=null;onClose?.();};
    document.body.append(dialog);dialog.showModal();renderList();select(0);action.focus();
  }
  return {open,handle(key){if(!active)return false;active.pad(key);return true;},get active(){return !!active;}};
})();
