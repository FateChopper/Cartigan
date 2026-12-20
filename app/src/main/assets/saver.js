// One dim clock per physical surface. Only the library owns the idle timer.
window.createIdleClock = (activity) => {
  let surface, timer, blockedKey, blockedTap=false;
  function hide(){
    clearTimeout(timer);
    surface?.remove();
    surface=null;
  }
  function show(still){
    if(surface)return;
    surface=document.createElement('div');
    surface.className='idle-clock';
    surface.setAttribute('aria-label','Screen saver');
    surface.innerHTML='<div><img src="brand.webp" alt=""><time></time></div>';
    const dial=surface.firstElementChild;
    if(still)dial.style.animation='none';
    document.body.append(surface);
    const time=dial.querySelector('time');
    function tick(){
      const date=new Date();
      time.textContent=date.toLocaleTimeString([],{hour:'numeric',minute:'2-digit'});
      // Reduced motion also avoids a permanent fixed mark, without a glide.
      if(still)dial.style.transform='translate('+((date.getMinutes()*17)%35-17)+'vw,'+
        ((date.getMinutes()*7)%29-14)+'vh)';
      timer=setTimeout(tick,60000-Date.now()%60000);
    }
    tick();
  }
  function stop(event){
    event.preventDefault();
    event.stopImmediatePropagation();
  }
  // Keep the whole wake gesture away from the controls under the overlay.
  window.addEventListener('pointerdown',event=>{
    blockedTap=!!surface;
    if(blockedTap)stop(event);
    activity();
  },true);
  for(const type of ['touchstart','touchend','pointerup','click','contextmenu']){
    window.addEventListener(type,event=>{
      if(surface||blockedTap){
        if(type==='click'&&!event.detail&&!surface)return;
        stop(event);
        if(surface&&type==='click')activity();
      }
    },{capture:true,passive:false});
  }
  window.addEventListener('keydown',event=>{
    if(!event.repeat)blockedKey=null;
    if(surface)blockedKey=event.key;
    if(event.key===blockedKey)stop(event);
    activity();
  },true);
  window.addEventListener('keyup',event=>{
    if(blockedKey===event.key){stop(event);blockedKey=null;}
  },true);
  return {show,hide,get active(){return !!surface;}};
};
