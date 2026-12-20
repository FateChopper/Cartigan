// Sleep is bound to this installation and the optional Android service, never a portable profile.
window.Standby=(()=>{
  'use strict';
  let live={enabled:false,connected:false,pauseMedia:false,seconds:0},until=0;
  const minutes=[5,15,30,60,90,120];
  const results={
    failed:'Android could not lock the screen.',call:'Unavailable during calls.',
    interrupted:'Timer interrupted.',asleep:'Screen already locked.',
    expired:'Late timer skipped.',cancelled:'Timer cancelled.'
  };
  function duration(seconds){
    const m=Math.floor(seconds/60);
    return m>59?Math.floor(m/60)+'h '+m%60+'m':m?m+'m':seconds+'s';
  }
  function label(){return live.enabled?live.connected?'Ready':'Needs access':'Off';}
  function accept(data){
    const s=JSON.parse(data);
    if(!s||typeof s.enabled!=='boolean'||typeof s.connected!=='boolean'||
      typeof s.pauseMedia!=='boolean'||!Number.isInteger(s.seconds)||s.seconds<0||s.seconds>7200)return false;
    const changed=JSON.stringify(live)!==JSON.stringify(s);
    live=s;
    until=Date.now()+s.seconds*1000;
    return changed;
  }
  function samples(){
    if(!live.reporting||!Array.isArray(live.cycles))return [];
    return live.cycles.slice(0,6).filter(c=>Number.isSafeInteger(c?.ms)&&c.ms>=0);
  }
  function elapsed(ms){
    if(ms===0)return '0s';
    if(ms<1000)return '<1s';
    const seconds=Math.floor(ms/1000);
    if(seconds<60)return seconds+'s';
    if(seconds<3600)return Math.floor(seconds/60)+'m '+seconds%60+'s';
    return duration(seconds);
  }
  function charge(n){
    return Number.isInteger(n)&&n>=0&&n<=100?n+'%':'—';
  }
  function estimate(c){
    if(c.ms<1000||!Number.isSafeInteger(c.suspended)||c.suspended<0||c.suspended>c.ms)return 'Unavailable';
    return elapsed(c.suspended)+' · '+Math.round(100*c.suspended/c.ms)+'%';
  }
  function detail(){
    if(!live.enabled)return 'Optional screen lock and timer. Turn on Sleep, then allow Cartigan · AYN, volume & sleep in Android Accessibility.';
    if(!live.connected)return 'Enable Cartigan · AYN, volume & sleep in Accessibility. Your volume and AYN choices stay separate.';
    const previous=Number.isInteger(live.standbySeconds)?'Last standby '+duration(live.standbySeconds)+
      (Number.isInteger(live.batteryDrop)?' · Battery '+(live.batteryDrop<0?'+':'')+(-live.batteryDrop)+'%':'')+'. ':'';
    return previous+(results[live.result]||'Screen off cancels the timer. You can pause media when either the lid or power button turns the screen off.');
  }
  function show({menu,send,back,focus}){
    const action=value=>send('sleep',{value});
    function confirmLock(){
      const exit=()=>home('Sleep now');
      menu('Lock the Thor?',[
        ['Keep playing',exit],['Lock screen',()=>{exit();action('now');},'Now']
      ],exit,0,'This locks Android. Use the power button to wake the Thor.');
    }
    function timer(){
      const exit=()=>home('Device timer');
      menu('Device timer',minutes.map(n=>[n+' minutes',()=>{
        action(String(n));exit();
      },'Lock screen']),exit,2,'Locks Android, including while another app is open. A new timer replaces the previous one.');
    }
    function report(index=0){
      if(!live.enabled||!live.connected)return home('Sleep controls');
      const exit=()=>home('Standby report');
      const cycles=samples();
      const rows=cycles.map((c,i)=>[
        (i?'Earlier':'Latest')+' · '+elapsed(c.ms),
        ()=>inspect(i),
        charge(c.before)+' → '+charge(c.after)
      ]);
      function inspect(i){
        const c=cycles[i];
        const goBack=()=>report(i);
        const info='Off for '+elapsed(c.ms)+'. Battery '+charge(c.before)+' → '+charge(c.after)+
          '. Estimated suspend '+estimate(c)+'.';
        const page=menu('Standby interval',[
          ['How it works',()=>{
            const help=menu('Suspend estimate',[],()=>inspect(i),0,
              'Android uptime pauses during suspend. Cartigan compares it with elapsed time between screen events. This cannot identify lid closure.');
            help.onStandby=()=>report();
          }]
        ],goBack,0,info);
        page.onStandby=()=>report();
      }
      function stop(){
        const back=()=>report(cycles.length);
        const page=menu('Clear standby report?',[
          ['Keep measuring',back],
          ['Stop and clear',()=>{back();action('stopReport');}]
        ],back,0,'This removes all recorded intervals. Your sleep timer stays unchanged.');
        page.onStandby=()=>report();
      }
      const details=live.reporting?
        cycles.length?'Newest first · Battery before and after. Select an interval for its suspend estimate.':
          'Waiting for screen off and wake. You can keep using the Thor.':
        live.result==='reportUnavailable'?'Android could not start the report. Check Sleep controls and try again.':
        'Compare battery and estimated suspend time across six screen-off intervals. Measurements stay in memory until stopped or disconnected.';
      rows.push(live.reporting?['Stop report',stop,'Clear data']:['Start report',()=>action('startReport'),'This session']);
      const page=menu('Standby report',rows,exit,Math.min(index,rows.length),details);
      page.onStandby=()=>report();
    }
    function home(target){
      const active=live.enabled&&live.connected;
      const rows=[['Sleep controls',()=>action(live.enabled?'off':'on'),label()]];
      if(live.enabled&&!live.connected)rows.push(['Android Accessibility',()=>action('settings'),'Open']);
      if(active){
        rows.push(['Sleep now',confirmLock,'Confirm'],['Device timer',timer,live.seconds?'Replace':'Set']);
        if(live.seconds)rows.push(['Cancel timer',()=>action('cancel'),'Remaining']);
        rows.push(['Pause media on screen off',()=>action(live.pauseMedia?'pauseOff':'pauseOn'),live.pauseMedia?'On':'Off']);
        rows.push(['Standby report',()=>report(),live.reporting?'Active':'Off']);
      }
      const index=target==='Back'?rows.length:Math.max(0,rows.findIndex(row=>row[0]===target));
      const page=menu('Sleep & standby',rows,back,index,detail());
      page.onStandby=()=>home(rows[focus()]?.[0]||'Back');
      if(active&&live.seconds){
        const clock=page.querySelectorAll('button')[3].querySelector('small');
        const tick=()=>{
          const left=Math.max(0,Math.ceil((until-Date.now())/1000));
          clock.textContent=Math.floor(left/60)+':'+String(left%60).padStart(2,'0');
        };
        tick();
        const handle=setInterval(tick,1000);
        page.onExit=()=>clearInterval(handle);
      }
    }
    home();
    action('status');
  }
  return Object.freeze({show,accept,label});
})();
