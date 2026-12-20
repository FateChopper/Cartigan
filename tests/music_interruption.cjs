// Host lifecycle replay using the production score scheduler and fake Android pulses.
const fs=require('node:fs'),assert=require('node:assert/strict'),vm=require('node:vm');
const code=fs.readFileSync(process.argv[2]||__dirname+'/../app/src/main/assets/audio.js','utf8');
let ctx,events=0,buzzes=0,output,visibility,now=0;
const intervals=new Set(),timeouts=new Set();
class Gain {
  gain={setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){},cancelScheduledValues(){},setTargetAtTime(){}};
  connect(to){this.bus=to;if(to===ctx.destination)output=this;return to;}
  disconnect(){this.bus=null;}
}
class Osc extends Gain {frequency={};start(){events++;}stop(){}}
class AudioContext {
  constructor(){ctx=this;}
  currentTime=0;destination={};state='running';
  createGain(){return new Gain();}
  createOscillator(){return new Osc();}
  async suspend(){this.state='suspended';this.onstatechange();}
  async resume(){this.state='running';this.onstatechange();}
}
const env={AudioContext,Date:{now:()=>now},performance,Thor:{buzz(){buzzes++}},
  setInterval(f){intervals.add(f);return f;},clearInterval(f){intervals.delete(f);},
  setTimeout(f){timeouts.add(f);return f;},clearTimeout(f){timeouts.delete(f);},
  document:{hidden:false,addEventListener(k,f){if(k==='visibilitychange')visibility=f;}}};
env.window=env;vm.runInNewContext(code,env);
const s=env.Sound;
const hide=hidden=>{env.document.hidden=hidden;visibility();};
const pause=()=>{s.setPaused?.(true);s.cancelFolder();s.configure({music:false},true);};
const resume=()=>{s.configure({music:true});s.setPaused?.(false);};
s.configure({music:true,track:'Seafoam Steps'});
assert.equal(intervals.size,1);
s.play('fold');const old=output,initial=ctx;
pause();
const start=[events,buzzes];
s.play('error');s.configure({music:true,track:'Bamboo Rain'});s.unlock();s.setDSP('warm');
console.log('Visible native pause: extra voices',events-start[0], 'extra pulses',buzzes-start[1], 'schedulers',intervals.size);
assert.deepEqual([events,buzzes],start);
assert.equal(intervals.size,0);assert(!old.bus);
hide(true);hide(false);assert.equal(intervals.size,0);
resume();assert.equal(intervals.size,1);assert.equal(s.nowPlaying(),'Bamboo Rain');
assert.equal(ctx,initial);assert.notEqual(output,old);assert(!old.bus);
let expired=0;
s.sleep(1,n=>{if(!n)expired++;});
hide(true);pause();resume();assert.equal(intervals.size,0);
now=66000;hide(false);assert.equal(intervals.size,0);assert.equal(expired,1);
s.configure({music:true});
for(let i=0;i<12;i++){
  pause();pause();hide(true);hide(false);assert.equal(intervals.size,0);
  resume();resume();assert.equal(intervals.size,1);
}
s.configure({music:false,sfx:false});s.setPaused(true);s.setPaused(false);
assert.equal(intervals.size,0);assert.equal(ctx.state,'suspended');
console.log('PASS independent visibility, stale cues, haptic isolation, timer expiry, duplicate callbacks, 12 cycles and mute');
