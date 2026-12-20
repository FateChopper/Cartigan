// Android owns the output profiles. The browser demo keeps a session-only audition.
window.Tones=(()=>{
  'use strict';
  const outputs={speaker:'Speakers',wired:'Wired headphones',bluetooth:'Bluetooth',usb:'USB audio',hdmi:'TV / HDMI'};
  const names={off:'Bypass',speaker:'Thor speakers',clarity:'Clarity',warm:'Warm',night:'Late night',
    bass:'Bass focus',detail:'Game detail',soft:'Soft highs',arcade:'Arcade'};
  const feel={off:'Original',speaker:'Tighter lows',clarity:'Clear voices',warm:'Softer highs',night:'Quiet mix',
    bass:'Deep lows',detail:'Midrange cues',soft:'Less sparkle',arcade:'Bass and air'};
  const routes=Object.keys(outputs);
  const presets=route=>Object.keys(names).filter(k=>k!=='speaker'||route==='speaker');
  let state={route:window.Thor?'other':'speaker',enabled:false,status:'off',active:0,
    profiles:{speaker:'speaker',wired:'off',bluetooth:'off',usb:'off',hdmi:'off'}};

  function restore(){
    Sound.setDSP(state.enabled&&routes.includes(state.route)?state.profiles[state.route]:'off');
  }
  function accept(data){
    const s=JSON.parse(data);
    if(!s||typeof s.enabled!=='boolean'||![...routes,'other'].includes(s.route)||
      !['off','bypass','waiting','unavailable','active'].includes(s.status)||
      !Number.isSafeInteger(s.active)||s.active<0||!s.profiles||
      routes.some(k=>!presets(k).includes(s.profiles[k])))return false;
    const changed=JSON.stringify(state)!==JSON.stringify(s);
    // Opening or closing another player changes the session count. Avoid
    // resetting a local comparison until the actual output or mix changes.
    const retune=state.enabled!==s.enabled||state.route!==s.route||
      state.profiles[state.route]!==s.profiles[s.route];
    state=s;
    if(retune)restore();
    return changed;
  }
  function label(){
    return state.enabled?names[state.profiles[state.route]]||names.off:'Off';
  }
  function info(){
    if(!window.Thor)return 'Preview only. Change output to hear each mix with Cartigan music and sounds.';
    if(!state.enabled)return 'Save a separate mix for each output. Applies to Cartigan and players that share an Android audio session.';
    const lead=(outputs[state.route]||'Other output')+' · '+label()+'. ';
    switch(state.status){
      case 'waiting':return lead+'Restart playback in a compatible app to connect it.';
      case 'active':return lead+state.active+(state.active===1?' connected session.':' connected sessions.');
      case 'unavailable':return lead+'Available in Cartigan only on this route.';
      default:return lead+'No extra processing on this output.';
    }
  }
  function show({menu,send,say,back,focus}){
    function change(enabled,profiles=state.profiles,route=state.route){
      if(window.Thor)return send('audioDsp',{enabled});
      accept(JSON.stringify({...state,enabled,profiles,route}));
      home(focus());
    }
    function save(route,id,index){
      if(window.Thor)send('audioDsp',{[route]:id});
      else accept(JSON.stringify({...state,profiles:{...state.profiles,[route]:id}}));
      home(index);
    }
    // A comparison touches only the existing Cartigan graph. Back, closing
    // the menu, or a route change restores the confirmed output settings.
    function compare(index){
      const route=state.route,ids=presets(route);
      const original=state.profiles[route];
      let current=original;
      const valid=()=>page.isConnected&&state.enabled&&state.route===route&&state.profiles[route]===original;
      function listen(id){
        if(!valid())return;
        current=id;
        Sound.setDSP(id);
        ids.forEach((key,i)=>hints[i].textContent=key===id?'Listening':feel[key]);
        hints[ids.length].textContent=names[id];
        if(!Sound.sample())say('Listen with music or enable menu sounds.');
      }
      const rows=ids.map(id=>[names[id],()=>listen(id),current===id?'Listening':feel[id]]);
      rows.push(['Save to output',()=>{if(valid())save(route,current,index);},names[current]]);
      const page=menu('Compare mixes',rows,()=>home(index),ids.indexOf(current),
        outputs[route]+' · Choose a mix to hear it in Cartigan. Back discards the preview.');
      const hints=page.querySelectorAll('button small');
      page.onExit=restore;
      page.onDsp=()=>{if(!valid())home(index);};
    }
    function choose(route,index,cursor){
      const ids=presets(route);
      const page=menu(outputs[route],ids.map(id=>[names[id],()=>save(route,id,index),
        state.profiles[route]===id?'Selected':feel[id]]),()=>home(index),
      cursor??ids.indexOf(state.profiles[route]),'Your five-band Audio tuner settings stay in place. This mix follows the selected output.');
      page.onDsp=()=>choose(route,index,focus());
    }
    function home(i=0){
      const rows=[
        ['Use audio DSP',()=>change(!state.enabled),state.enabled?'On':'Off'],
        ...routes.map(k=>[outputs[k],n=>choose(k,n),(state.route===k?'●  ':'')+names[state.profiles[k]]]),
        ['Test sound',()=>{if(!Sound.sample())say('Enable menu sounds and raise Effects volume to listen.');},'Low to high']
      ];
      if(state.enabled&&routes.includes(state.route))rows.push(['Compare mixes',compare,outputs[state.route]]);
      if(!window.Thor)rows.push(['Preview output',()=>change(state.enabled,state.profiles,
        routes[(routes.indexOf(state.route)+1)%routes.length]),outputs[state.route]]);
      const page=menu('Audio DSP',rows,back,i,info(),{'Speakers':'Output profiles','Test sound':'Listen'});
      page.onDsp=()=>home(focus());
    }
    home();
    if(window.Thor)send('audioDsp');
  }
  return Object.freeze({show,accept,label});
})();
