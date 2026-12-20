// Inspect actual scheduled score gain events using a deterministic audio clock.
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const source=fs.readFileSync(__dirname+'/../app/src/main/assets/audio.js','utf8');
function harness(nativeHold=false){
  let ctx;
  const scores=[],timers=new Set(),delays=new Set();
  class Gain{
    events=[];
    gain={
      setValueAtTime:(v,t)=>this.events.push([t,v]),
      linearRampToValueAtTime:(v,t)=>this.events.push([t,v]),
      exponentialRampToValueAtTime(){},setTargetAtTime(){},
      cancelScheduledValues:t=>{this.events=this.events.filter(e=>e[0]<t);}
    };
    constructor(){
      if(nativeHold)this.gain.cancelAndHoldAtTime=t=>{
        const level=this.at(t);this.gain.cancelScheduledValues(t);
        this.gain.setValueAtTime(level,t);this.held=true;
      };
    }
    at(t){
      let previous=[0,0];
      for(const e of this.events){
        if(e[0]>t)return previous[1]+(e[1]-previous[1])*(t-previous[0])/(e[0]-previous[0]);
        previous=e;
      }
      return previous[1];
    }
    connect(bus){this.bus=bus;if(bus===ctx.music)scores.push(this);return bus;}
    disconnect(){this.bus=null;}
  }
  class Osc extends Gain{frequency={};start(){}stop(){}}
  class AudioContext{
    constructor(){ctx=this;}
    currentTime=0;state='running';destination={};
    createGain(){const bus=new Gain();this.music??=bus;return bus;}
    createOscillator(){return new Osc();}
    async suspend(){this.state='suspended';this.onstatechange();}
    async resume(){this.state='running';this.onstatechange();}
  }
  const env={AudioContext,performance,document:{hidden:false,addEventListener(){}},
    setInterval(f){timers.add(f);return f;},clearInterval(f){timers.delete(f);},
    setTimeout(f){delays.add(f);return f;},clearTimeout(f){delays.delete(f);}};
  env.window=env;vm.runInNewContext(source,env);
  const sound=env.Sound,play=track=>sound.configure({track,music:true});
  play('Windbell Bay');
  return {scores,timers,delays,play,ctx,sound};
}
for(const nativeHold of [false,true]){
  const {scores,ctx,timers,sound}=harness(nativeHold);
  ctx.currentTime=.14;
  const before=scores[0].at(.14);
  sound.configure({music:false});
  assert.equal(scores[0].at(.14),before,'mute starts from audible level');
  assert.equal(scores[0].at(.2),0);
  assert.equal(!!scores[0].held,nativeHold);
  assert.equal(timers.size,0);
}
console.log('PASS mute during attack, native hold and WebView fallback.');

for(const nativeHold of [false,true]){
  const {scores,ctx,sound,play}=harness(nativeHold);
  ctx.currentTime=1;play('Firefly Hill');
  for(let i=0;i<=100;i++){
    const t=1+.85*i/100;
    const power=scores.reduce((sum,b)=>sum+b.at(t)**2,0);
    assert(Math.abs(power-1)<.0025,'power drift '+power);
  }
  const at=ctx.currentTime=1.318,levels=scores.map(b=>b.at(at));
  sound.configure({musicVolume:0});
  scores.forEach((b,i)=>assert(Math.abs(b.at(at)-levels[i])<1e-8));
}
console.log('PASS 101 points on equal-power fade and interrupted overlap.');

// Reproduce a WebView that accepts the native hold call but inserts a
// stale value at the join. Both active voices must use the modeled level.
{
  const {scores,ctx,play}=harness(true);
  ctx.currentTime=.47;
  play('Firefly Hill');
  const t=ctx.currentTime=.53;
  const levels=scores.map(bus=>bus.at(t));
  for(const bus of scores){
    bus.gain.cancelAndHoldAtTime=now=>{
      bus.gain.cancelScheduledValues(now);
      bus.gain.setValueAtTime(0,now);
    };
  }
  play('Bamboo Rain');
  levels.forEach((level,i)=>assert(Math.abs(scores[i].at(t)-level)<1e-8));
}
console.log('PASS explicit score splice despite stale native hold.');

for(const delta of [.08,.62]){
  const {scores,ctx,play,timers,delays}=harness();
  ctx.currentTime=1;play('Firefly Hill');
  const at=ctx.currentTime=1+delta,levels=scores.map(b=>b.at(at));
  play('Bamboo Rain');
  const louder=levels[0]>levels[1]?0:1;
  assert.equal(scores.length,3);
  assert.equal(timers.size,1);
  assert.equal(delays.size,1);
  assert(scores[1-louder].bus,'quieter score should release before disconnect');
  assert.equal(scores[1-louder].at(at+.04),0);
  assert(scores[louder].at(at+.04)>.62);
  levels.forEach((level,i)=>assert(Math.abs(scores[i].at(at)-level)<1e-8));
  delays.forEach(fn=>fn());
  assert.equal(scores.filter(b=>b.bus).length,2);
}
console.log('PASS three rapid choices, one scheduler and short release on quieter score.');

for(const nativeHold of [false,true]){
  const {scores,ctx,play,timers,delays}=harness(nativeHold);
  ctx.currentTime=1;play('Bamboo Rain');
  for(let i=0;i<11;i++){
    const t=ctx.currentTime+=.14;
    const levels=scores.map(b=>b.at(t));
    play(i%2?'Bamboo Rain':'Windbell Bay');
    assert.equal(scores.length,2,'reuse original score buses');
    levels.forEach((level,j)=>assert(Math.abs(scores[j].at(t)-level)<1e-8));
  }
  assert.equal(delays.size,0);assert.equal(timers.size,1);
  ctx.currentTime+=.5;
  timers.forEach(fn=>fn());
  assert(scores[0].bus);assert.equal(scores[1].bus,null);
}
console.log('PASS 11 interrupted reversals without score restarts.');

{
  const {scores,ctx,sound,play,delays,timers}=harness();
  ctx.currentTime=.55;play('Firefly Hill');
  ctx.currentTime=.61;play('Bamboo Rain');
  ctx.currentTime=.65;sound.configure({music:false});
  assert.equal(delays.size,3);
  const stale=[...delays];
  sound.setPaused(true);
  assert.equal(delays.size,0);assert.equal(timers.size,0);
  assert(scores.every(b=>!b.bus),'background must drop all retiring buses');
  ctx.music=null; // The harness tracks the first gain of each fresh graph.
  sound.setPaused(false);play('Seafoam Steps');
  stale.forEach(fn=>fn());
  assert.equal(timers.size,1);assert(scores.at(-1).bus);
}
console.log('PASS native pause cancels retiring music and stale callbacks.');
