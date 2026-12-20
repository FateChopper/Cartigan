const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const code=fs.readFileSync(__dirname+'/../app/src/main/assets/audio.js','utf8');
let ctx,visibility,voices=[],pulses=[],volumes=[],ramps=[];
const timers=new Set();
function values(...args){assert(args.every(Number.isFinite),'invalid parameter '+args);}
class Node{
  connect(node){if(node===ctx.destination)assert.equal(this.gain.value,0,'bus must start silent');this.bus=node;return node;}
  disconnect(){this.bus=null;}
}
class Gain extends Node {
  gain={
    setValueAtTime:values,linearRampToValueAtTime(...args){values(...args);ramps.push(args);},
    exponentialRampToValueAtTime:values,cancelScheduledValues:values,
    setTargetAtTime(...args){values(...args);volumes.push(args[0]);}
  };
}
class Osc extends Node{
  frequency={};
  start(at){values(at,this.frequency.value);assert(this.frequency.value>0);voices.push([this.frequency.value,at,this.type]);this.on=at;}
  stop(at){assert(at>this.on);}
}
class AudioContext{
  constructor(){ctx=this;}
  currentTime=0;destination={};state='running';
  createGain(){return new Gain();}
  createOscillator(){return new Osc();}
  async suspend(){this.state='suspended';}
  async resume(){this.state='running';this.onstatechange();}
}
const env={performance,AudioContext,Thor:{buzz:n=>pulses.push(n)},document:{
  addEventListener(key,fn){assert.equal(key,'visibilitychange');visibility=fn;},hidden:false},
  clearInterval(fn){timers.delete(fn);},setInterval(fn){timers.add(fn);return fn;},setTimeout(fn){fn();}};
env.window=env;
vm.runInNewContext(code,env);
const {tracks,configure,unlock,play}=env.Sound;
function advance(count){for(let i=0;i<count;i++){ctx.currentTime+=.11;timers.forEach(fn=>fn());}}
assert(Object.isFrozen(tracks));
assert.deepEqual([...tracks],['Auto','Harbor Lights','Tidepool','Petal Post','Polar Lights',
  'Citrus Circuit','Quiet Orbit','Glass Garden','Bamboo Rain','Pearl Waltz','Neon Ferry',
  'Rainy Patio','Lunar Glass','Pixel Relay','Amber Hours','Spring Ticket','Last Train','Mint Sunrise','Dewdrop Lane','Seafoam Steps','Firefly Hill','Windbell Bay','Window Seat']);
unlock();assert.equal(timers.size,0);
const firstCtx=ctx;
for(let i=0;i<12;i++){play('quickOpen');play('bank');play('back');}
assert.equal(ctx,firstCtx);assert.equal(timers.size,0);
assert.deepEqual(pulses,Array(12).fill([11,6,10]).flat());
voices=[];pulses=[];
play('seat');assert.deepEqual(pulses,[15]);assert(voices.length>2);
configure({sfx:false,haptics:false});voices=[];pulses=[];
play('seat');assert.equal(voices.length,0);assert.equal(pulses.length,0);
for(const [cue,buzz] of [['journal',9],['stamp',23]]){
  configure({sfx:true,haptics:true,vibration:60,sfxVolume:40});
  voices=[];pulses=[];play(cue);
  assert.deepEqual(pulses,[buzz]);assert(voices.length>=8);assert.equal(volumes.at(-1),.4);
  configure({vibration:30,sfxVolume:0});voices=[];pulses=[];play(cue);
  assert.equal(voices.length,0);assert.deepEqual(pulses,[Math.round(buzz/2)]);
  configure({sfx:false,sfxVolume:100,haptics:false});pulses=[];play(cue);
  assert.equal(voices.length,0);assert.equal(pulses.length,0);
  configure({sfx:true});play(cue);
  assert(voices.length>=8);assert.equal(pulses.length,0);
}
configure({vibration:60});
configure({sfx:true,haptics:true});
play('folder');assert.equal(pulses.at(-1),18);assert(voices.length>2);
configure({vibration:100,sfxVolume:0});voices=[];
play('page');assert.equal(pulses.at(-1),15);assert.equal(voices.length,0);
configure({vibration:0,sfxVolume:120,musicVolume:80});play('page');
assert.equal(pulses.length,2);assert(voices.length>0);assert.equal(volumes.at(-1),1);
configure({music:true});
assert.equal(timers.size,1);
const startRamps=ramps.length;
for(let i=0;i<12;i++){play('quickOpen');play('bank');play('back');}
assert.equal(ctx,firstCtx);assert.equal(timers.size,1);
assert.equal(ramps.filter(([gain])=>gain===1).length,ramps.slice(0,startRamps).filter(([gain])=>gain===1).length,'restarted music fade');
console.log('Quick panel cues passed 24 cycles with music off/on, one context and one pulse per enabled action.');
for(const theme of ['Cosmos','Frutiger Aero']){
  configure({track:'Auto',theme});
  assert.equal(env.Sound.nowPlaying(),'Tidepool');
}
for(const [theme,song] of [['Mint Waves','Bamboo Rain'],['Cloud Harbor','Rainy Patio'],['Dusk Harbor','Amber Hours'],
                         ['Sakura Local','Spring Ticket'],['Lantern Line','Last Train']]){
  configure({track:'Auto',theme});
  assert.equal(env.Sound.nowPlaying(),song);
  configure({track:'Pearl Waltz'});assert.equal(env.Sound.nowPlaying(),'Pearl Waltz');
}
const phrases=new Set();
for(const track of tracks.slice(1)){
  configure({track});advance(10);voices=[];
  const t=ctx.currentTime;
  advance(900); // Both 16-bar phrases and loop boundary at 82 BPM.
  assert(voices.length>100&&voices.length<3600,track);
  assert(voices.every(([hz])=>hz>35&&hz<14000),'out-of-range pitch in '+track);
  const sorted=voices.map(v=>v[1]).sort((a,b)=>a-b);
  assert(sorted.slice(1).every((time,i)=>time-sorted[i]<2.1),'unexpected onset gap in '+track);
  assert.equal(timers.size,1);
  phrases.add(JSON.stringify(voices.slice(0,45).map(([hz,onset,type])=>[Math.round(hz),Math.round(100*(onset-t)),type])));
}
assert.equal(phrases.size,tracks.length-1);
assert(ramps.some(([to])=>to===0),'crossfade');
configure({track:'Auto',theme:'Sakura'});advance(12);
ramps=[];configure({theme:'Graphite'});assert(ramps.some(([to])=>to===0));
configure({musicVolume:0});assert.equal(timers.size,0);
configure({musicVolume:100});assert.equal(timers.size,1);
env.document.hidden=true;visibility();assert.equal(timers.size,0);assert.equal(ctx.state,'suspended');
voices=[];play('folder');assert.equal(voices.length,0);
env.document.hidden=false;visibility();assert.equal(timers.size,1);
configure({music:false});assert.equal(timers.size,0);
// New contexts isolate pending resume promises from the simulated playback above.
for(const cold of [false,true]){
  ctx=undefined;
  const fresh={...env};fresh.window=fresh;
  vm.runInNewContext(code,fresh);
  if(!cold)fresh.Sound.unlock();
  fresh.Sound.configure({sfx:false,music:false});
  fresh.document.hidden=true;visibility();
  if(cold)fresh.Sound.configure({music:true});
  assert.equal(timers.size,0);
  fresh.document.hidden=false;visibility();
  if(!cold){
    assert.equal(ctx.state,'suspended');
    fresh.Sound.configure({music:true});
  }
  assert.equal(ctx.state,'running');
  assert.equal(timers.size,1);
  fresh.Sound.configure({music:false});
  assert.equal(timers.size,0);
}
console.log('Audio simulation passed for '+phrases.size+' scores, crossfade, haptics, mixer and lifecycle.');

// Exercise the actual tuner menus and Web Audio routing with observable parameters.
{
  const filters=[];
  class TunableContext extends AudioContext{
    createBiquadFilter(){
      const f=new Gain();
      f.frequency={};f.Q={};f.gain.value=0;
      f.gain.setTargetAtTime=(n,...args)=>{values(n,...args);f.db=n;};
      filters.push(f);
      return f;
    }
  }
  const local={...env,AudioContext:TunableContext};
  local.window=local;
  vm.runInNewContext(code,local);
  vm.runInNewContext(fs.readFileSync(__dirname+'/../app/src/main/assets/tuner.js','utf8'),local);
  const {Sound,Tuner}=local;
  let rows,saves=0;
  const p={eq:{}};
  function select(key){
    const i=rows.findIndex(([name])=>name===key);
    assert(i>=0,key);
    rows[i][1](i);
  }
  assert.equal(Sound.getDSP(),'off');
  assert.equal(Sound.setDSP('speaker'),'speaker');
  assert.equal(filters.length,0,'preset must not unlock audio');
  Sound.unlock();
  const gains=()=>filters.map(f=>f.db);
  assert.deepEqual(gains(),[-4.5,1,-1,1.5,-1]);
  assert.equal(Sound.setDSP('off'),'off');
  assert.deepEqual(filters.map(f=>f.frequency.value),[100,320,1000,3200,10000]);
  assert.equal(filters.at(-1).bus,ctx.destination);
  Tuner.open({p,menu:(_,r)=>{rows=r;},save:()=>saves++,back(){},say:assert.fail});
  select('Preset');select('Warm');
  assert.deepEqual(filters.map(f=>f.db),[3,2,0,-1,-2]);
  select('1 kHz · Midrange');select('+5 dB');
  assert.deepEqual([...p.eq.bands],[3,2,5,-1,-2]);
  assert(Math.abs(volumes.at(-3)-10**(-7.5/20))<1e-6);
  voices=[];select('Test sound');select('Test sound');
  assert.deepEqual(voices.map(([n])=>Math.round(n)),[100,320,1000,3200,10000]);
  select('Reset to flat');assert.equal(saves,3);
  assert.deepEqual(filters.map(f=>f.db),[0,0,0,0,0]);
  const chain=filters.slice(), manual=Object.freeze([6,-2,1,0,0]);
  Sound.configure({eq:{bands:manual}});
  Sound.setDSP('warm');
  assert.deepEqual(gains(),[7.8,-1,1,-1,-1.4]);
  assert(Math.abs(volumes.at(-1)-10**(-11.7/20))<1e-6);
  const writes=volumes.length;
  Sound.setDSP('warm');
  assert.equal(volumes.length,writes,'repeated route reports must leave automation alone');
  Sound.setDSP('clarity');
  assert.deepEqual(gains(),[4.5,-3.2,1,1.6,.5]);
  Sound.setDSP('night');
  assert.deepEqual(gains(),[3,-2.8,1.5,-1,-3]);
  assert(Math.abs(volumes.at(-1)-10**(-10.5/20))<1e-6);
  assert.equal(Sound.setDSP('__proto__'),'off');
  assert.deepEqual(gains(),manual);
  assert.equal(filters.length,5);
  filters.forEach((filter,i)=>assert.equal(filter,chain[i]));
  Sound.configure({eq:{bands:[99,-99,Infinity,NaN,'3']}});
  assert.deepEqual(filters.map(f=>f.db),[6,-6,0,0,0]);
  Sound.configure({sfx:false});assert.equal(Sound.sample(),false);
  console.log('Audio tuner passed presets, manual adjustment, gain trim, preview, reset and invalid settings.');
}
// Exercise both halves and the seam of Pearl Waltz.
{
  const local={...env};local.window=local;
  vm.runInNewContext(code,local);
  voices=[];ramps=[];
  local.Sound.configure({music:false,theme:'Pearl Mint',track:'Auto'});
  assert.equal(local.Sound.nowPlaying(),'Harbor Lights');
  local.Sound.configure({music:true,track:'Pearl Waltz'});
  assert.equal(local.Sound.nowPlaying(),'Pearl Waltz');
  advance(610);
  const bar=6*30/87;
  const lead=voices.filter(([hz,on])=>Math.abs((on-.034)/bar-Math.round((on-.034)/bar))<.0001&&hz>380);
  const pitch=i=>lead.find(([,on])=>Math.abs(on-(.034+i*bar))<.001)?.[0];
  assert(pitch(8)>pitch(0),'bridge must rise above opening');
  assert.equal(pitch(15),undefined,'leave the cadence open');
  assert.equal(pitch(0),pitch(16));
  assert.equal(pitch(0),pitch(32));
  const attack=i=>ramps.find(([,at])=>Math.abs(at-(.062+i*bar))<.001)?.[0];
  assert(attack(8)>attack(0)&&attack(0)>attack(14),'dynamic arc');
  local.Sound.configure({music:false});
  assert.equal(timers.size,0);
  console.log('Pearl Waltz passed the bridge, cadence, dynamics, reprise and loop checks.');
}
// Simulate the complete 64-bar loops without allocating audio buffers.
for(const [track,beats,bpm] of [['Harbor Lights',8,88],['Bamboo Rain',6,87],['Spring Ticket',6,102],['Last Train',8,78],['Mint Sunrise',8,92],['Dewdrop Lane',6,107],['Seafoam Steps',8,96],['Firefly Hill',6,80],['Windbell Bay',8,88]]){
  const local={...env};local.window=local;
  vm.runInNewContext(code,local);
  voices=[];
  const bar=beats*30/bpm;
  local.Sound.configure({music:true,track});
  advance(Math.ceil(65*bar/.11));
  function phrase(start,count){
    const offset=.025+bar*start;
    return voices.filter(([,t])=>t>=offset-.0001&&t<offset+bar*count-.0001)
      .map(([hz,t])=>[Math.round(hz*100),Math.round(Math.max(0,t-offset)*1000)]);
  }
  assert.deepEqual(phrase(0,1),phrase(64,1),track+' loop seam');
  if(track==='Bamboo Rain'){
    // Count the upper melody's fundamentals independently of overtones.
    const bells=i=>voices.filter(([hz,t,wave])=>wave==='sine'&&hz>450&&
      t>=.025+bar*i&&t<.025+bar*(i+1)).map(([hz])=>Math.round(hz));
    assert.deepEqual(bells(0),[622,932,740,831,1245],'rising pickup in B with two bells');
    assert.notDeepEqual(bells(8),bells(0),'answer');
    assert.notDeepEqual(bells(32),bells(0),'reprise');
    for(let i=0;i<64;i++){
      const events=phrase(i,1).length;
      assert(events>=4 && events<=30,'missing pad or excessive voices in measure '+(i+1));
      if(i%8===7)assert.equal(bells(i).length,i%32===23?1:0,'rests and bridge pickup');
    }
  }
  for(let i=0;i<32;i+=8)assert.notDeepEqual(phrase(i,8),phrase(i+32,8),track+' reprise '+i);
  const times=voices.map(([,t])=>t).sort((a,b)=>a-b);
  assert(times.slice(1).every((t,i)=>t-times[i]<2.1),track+' silent gap');
  local.Sound.configure({music:false});
  assert.equal(timers.size,0);
  console.log(track+' passed all 64 bars, four reprise sections and seam ('+(64*bar).toFixed(1)+' s).');
}

// Compare each scheduled note group during two live changes to the same
// phrase rendered from the start. Restarting or adding a layer fails this test.
{
  function timeline(track,piano,switching=false){
    const local={...env};local.window=local;
    vm.runInNewContext(code,local);
    voices=[];
    local.Sound.configure({music:true,track,bambooPiano:piano});
    const groups=[];
    for(let i=0;i<420;i++){
      if(switching&&(i===80||i===320))local.Sound.configure({bambooPiano:i===80});
      advance(1);
      groups.push(voices.splice(0));
    }
    assert.equal(timers.size,1);
    local.Sound.configure({music:false});
    return groups;
  }
  const full=timeline('Bamboo Rain',false),piano=timeline('Bamboo Rain',true);
  assert(piano.flat().length<full.flat().length*.75,'solo should simplify the arrangement');
  assert(piano.flat().every(([hz,,wave])=>wave!=='sine'||hz<560),'solo has no high bells');
  assert.deepEqual(timeline('Bamboo Rain',false,true),
    [...full.slice(0,80),...piano.slice(80,320),...full.slice(320)]);
  assert.deepEqual(timeline('Tidepool',false),timeline('Tidepool',true));
  console.log('Piano only passed instrumentation, uninterrupted mid-song switching and track isolation.');
}

// The latch is tactile even with sound muted. A rapid reversal, pause or
// visibility change must never leave a delayed buzz on a different page.
{
  let tick, delay;
  const local={...env, setTimeout(fn,ms){tick=fn;delay=ms;return 1;}, clearTimeout(){tick=null;}};
  local.window=local;
  vm.runInNewContext(code,local);
  const {Sound}=local;
  voices=[];pulses=[];
  Sound.play('unfold');assert(voices.length>=8);
  Sound.play('fold');assert.equal(delay,211);
  assert.deepEqual(pulses,[15,7]);
  Sound.play('move');assert.equal(tick,null);
  Sound.configure({sfx:false});pulses=[];voices=[];
  Sound.play('fold');tick();
  assert.deepEqual(pulses,[7,12]);assert.equal(voices.length,0);
  Sound.play('fold');Sound.cancelFolder();assert.equal(tick,null);
  Sound.play('fold');local.document.hidden=true;visibility();assert.equal(tick,null);
  local.document.hidden=false;
  Sound.configure({sfx:true,haptics:false});pulses=[];
  Sound.play('unfold');Sound.play('fold');assert(voices.length>=16);
  assert.equal(tick,null);assert.deepEqual(pulses,[]);
  console.log('Folder pings, latch timing, interruption, visibility and independent mute passed.');
}

// Match both panel contacts to their sounding notes, even when the last
// transition's callback was already queued when the player pressed Back.
{
  let now=0,pending;
  const local={...env,performance:{now:()=>now},document:{...env.document},
    setTimeout(fn,delay){pending={fn,delay};return pending;},
    clearTimeout(handle){if(handle===pending)pending=null;}};
  local.window=local;
  vm.runInNewContext(code,local);
  const s=local.Sound;
  pulses=[];voices=[];
  const checkContact=(cue,ms)=>{
    voices=[];
    s.play(cue);
    assert.equal(pending.delay,ms);
    assert(voices.some(v=>Math.abs(v[1]*1000-ms)<.01),'missing impact note');
    return pending.fn;
  };
  const old=checkContact('unfold',280);
  now=66;
  const close=checkContact('fold',211);
  old(); // A canceled timer must neither buzz nor clear the next contact.
  assert.deepEqual(pulses,[15,7]);
  now+=211;close();close();
  assert.deepEqual(pulses,[15,7,12]);
  const open=checkContact('unfold',280);
  s.configure({pulseLevels:{navigation:'Short'}}); // independent group
  now+=280;open();
  assert.deepEqual(pulses,[15,7,12,15,6]);

  pulses=[];
  const stale=checkContact('unfold',280);
  now+=500;stale();
  const disabled=checkContact('fold',211);
  s.configure({haptics:false});
  s.configure({haptics:true});
  disabled();
  assert.deepEqual(pulses,[15,7]);

  s.configure({pulseLevels:{folders:'Short'}});
  pulses=[];
  s.play('unfold');assert.equal(pending,null);
  assert.deepEqual(pulses,[5]);

  s.configure({pulseLevels:{},sfx:false});
  pulses=[];
  s.play('browse');now+=10;s.play('browse');now+=55;s.play('browse');
  now+=300;s.play('move');
  assert.deepEqual(pulses,[7,5,7]);
  console.log('Folder contact timing, delayed pulse ownership and quiet repeats passed.');
}

// Every instrument can be auditioned without changing settings, cues or music.
{
  const local={...env};local.window=local;
  vm.runInNewContext(code,local);
  const {Sound}=local;
  Sound.configure({track:'Last Train',cueStyles:{folder:'Silent',menu:'bogus',launch:'Felt'}});
  assert.equal(Sound.instrument('menu'),'Original');
  voices=[];pulses=[];
  Sound.play('folder');assert.equal(voices.length,0);assert.deepEqual(pulses,[18]);
  const samples=new Set();
  for(const style of Sound.instruments){
    voices=[];Sound.play('launch','launch',style);
    samples.add(JSON.stringify(voices));
    assert.equal(Sound.instrument('launch'),'Felt');
    assert.equal(Sound.nowPlaying(),'Last Train');
  }
  assert.equal(samples.size,5);
  Sound.configure({sfx:false});voices=[];Sound.play('open','menu','Porcelain');
  assert.equal(voices.length,0);
  console.log('Action sounds passed per-event mute, audition, haptics and track isolation.');
}

// Duration scales are relative to the master and are independent of sound.
{
  let pending;
  const motion={matches:false};
  const local={...env,matchMedia:()=>motion,setTimeout(fn){pending=fn;return 1;},
    clearTimeout(){pending=null;}};
  local.window=local;
  vm.runInNewContext(code,local);
  const {Sound}=local;
  Sound.configure({sfx:false,vibration:60,pulseLevels:{
    navigation:'Off',menu:'Medium',folders:'Short',launch:'Medium',rewards:'Off',alerts:'Short'
  }});
  voices=[];pulses=[];
  for(const key of ['page','bank','open','back','folder','launch','seat','favorite','journal','stamp','error','boot'])
    Sound.play(key);
  assert.deepEqual(pulses,[9,7,6,19,10,12,4]);assert.deepEqual(voices,[]);
  pulses=[];Sound.play('fold');pending();assert.deepEqual(pulses,[2,4]);
  Sound.play('fold');Sound.configure({haptics:false});assert.equal(pending,null);
  assert(!Sound.samplePulse('launch','Original'));
  Sound.configure({haptics:true,vibration:0});assert(!Sound.samplePulse('launch','Original'));
  Sound.configure({vibration:30});pulses=[];
  for(const level of Sound.pulseOptions)Sound.samplePulse('launch',level);
  assert.deepEqual(pulses,[5,9,14]);assert.equal(Sound.pulseLevel('launch'),'Medium');
  Sound.configure({vibration:60,pulseLevels:{folders:'Off',launch:999,menu:'Original'}});
  pulses=[];motion.matches=true;Sound.play('fold');Sound.play('unfold');
  assert.deepEqual(pulses,[]);assert.equal(pending,null);
  Sound.play('launch');assert.deepEqual(pulses,[28]);
  Sound.setPaused(true);pulses=[];Sound.samplePulse('launch','Original');Sound.play('launch');
  Sound.setPaused(false);local.document.hidden=true;Sound.samplePulse('launch','Original');
  local.document.hidden=false;assert.deepEqual(pulses,[]);
  assert(!Sound.samplePulse('__proto__','Original'));
  assert(!Sound.samplePulse('launch','Invalid'));
  console.log('Haptic lengths passed master scaling, quiet navigation, folder latch, reduced motion and pause.');
}


// No second scheduler, even across pause/resume or a replacement timer.
{
  let now=0;
  const local={...env,Date:{now:()=>now}};
  local.window=local;
  vm.runInNewContext(code,local);
  const {Sound}=local;
  const updates=[];
  Sound.configure({music:true,track:'Petal Post',musicVolume:80});
  Sound.sleep(15,n=>updates.push(n));Sound.sleep(5,n=>updates.push(n));
  assert.equal(timers.size,1);
  now=290000;advance(1);
  assert.equal(Sound.sleepLeft(),10);
  assert(Math.abs(volumes.at(-1)-.8*4/9)<.001);
  Sound.configure({music:false},true);
  assert.equal(timers.size,0);
  now=307000;Sound.configure({music:true});
  assert.equal(timers.size,0);
  assert.deepEqual(updates,[10,0]);
  assert.equal(Sound.nowPlaying(),'Petal Post');
  Sound.configure({music:true});Sound.sleep(5);Sound.sleep(0);
  now+=400000;advance(2);assert.equal(timers.size,1);
  Sound.sleep(5,n=>updates.push(n));now+=300000;advance(1);
  assert.equal(timers.size,0);
  assert.deepEqual(updates,[10,0,0]);
  console.log('Sleep timer passed final fade, replacement, expiry, cancellation and background return.');
}
