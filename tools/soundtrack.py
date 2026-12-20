"""Render the Cartigan Web Audio notes as a stereo sampler using Node, numpy and ffmpeg."""
import json,math,re,subprocess,sys
from pathlib import Path
import numpy as np
root=Path(__file__).resolve().parents[1]
dest=Path(sys.argv[1]) if len(sys.argv)>1 else root.parent/'outputs/Cartigan-R8-Soundtrack.mp3'
dest.parent.mkdir(parents=True,exist_ok=True)
# Capture the oscillators connected by the real scheduler, including each voice's overtone.
capture=r"""
const vm=require('node:vm'),fs=require('node:fs');
const text=fs.readFileSync(process.argv[1],'utf8');
const songs=[];
for(let i=1;i<=1;i++){
 let tick,clock,voices=[];
 class Node{
   connect(dest){this.dest=dest;return dest;}
   disconnect(){}
 }
 class Level extends Node{
   events=[];
   gain={
    setValueAtTime:(v,t)=>this.events.push(['hold',v,t]),
    linearRampToValueAtTime:(v,t)=>this.events.push(['lin',v,t]),
    exponentialRampToValueAtTime:(v,t)=>this.events.push(['exp',v,t]),
    setTargetAtTime:()=>{}
   };
 }
 class Osc extends Node{
   frequency={};
   start(t){this.t=t;}
   stop(t){
     const envelopes=[];
     for(let g=this.dest;g?.events;g=g.dest)if(g.events.length)envelopes.push(g.events);
     voices.push([this.t,t,this.frequency.value,this.type||'sine',envelopes]);
   }
 }
 class AudioContext{
   constructor(){clock=this;}
   currentTime=0;state='running';destination={};
   createGain(){return new Level();}
   createOscillator(){return new Osc();}
 }
 const env={AudioContext,setInterval:f=>{tick=f;return 1;},clearInterval(){},document:{addEventListener(){}}};
 env.window=env;
 vm.runInNewContext(text,env);
 const track=env.Sound.tracks[i];
 env.Sound.configure({music:true,track,musicVolume:100});
 for(let n=0;n<450;n++){clock.currentTime+=.1;tick();}
 songs.push({track,voices});
}
console.log(JSON.stringify(songs));
"""
songs=json.loads(subprocess.check_output(['node','-e',capture,str(root/'app/src/main/assets/audio.js')]))
sr=48000
def raw(data):
    return np.asarray(data,dtype='<f4').tobytes()
ff=['ffmpeg','-hide_banner','-loglevel','info','-f','f32le','-ar',str(sr),'-ac','2','-i','pipe:0']
def loudness(x):
    log=subprocess.run(ff+['-af','ebur128=framelog=verbose','-f','null','-'],input=raw(x),stderr=subprocess.PIPE,check=True).stderr.decode()
    return float(re.findall(r'I:\s+([-0-9.]+) LUFS',log)[-1])
def envelope(times,events):
    gain=np.zeros_like(times)
    for i,(kind,val,t) in enumerate(events):
        if i:
            _,prev,t0=events[i-1]
            mask=(times>=t0)&(times<t)
            x=(times[mask]-t0)/(t-t0)
            gain[mask]=prev*(val/prev)**x if kind=='exp' else prev+(val-prev)*x
        gain[times>=t]=val
    return gain
def render(song,seconds):
    y=np.zeros((round(seconds*sr),2))
    for start,stop,hz,wave,levels in song['voices']:
        a,b=round(start*sr),min(len(y),round(stop*sr))
        if a>=b:continue
        t=np.arange(a,b)/sr
        angle=(t-start)*hz*2*np.pi
        sample=np.sin(angle)
        if wave=='triangle':
            for i in range(3,min(24,int(sr/2/hz)),2):
                sample+=(-1)**(i//2)*np.sin(i*angle)/i**2
            sample*=8/np.pi**2
        for events in levels:sample*=envelope(t,events)
        # Restrained stereo position. Keep the bass down the middle.
        pan=.27*math.sin(start*1.14+math.log2(hz)*3) if hz>175 else 0.
        y[a:b,0]+=sample*math.sqrt(1-pan)
        y[a:b,1]+=sample*math.sqrt(1+pan)
    dry=y.copy()
    for delay,level in [(37,.075),(63,.058),(117,.041),(189,.026),(291,.018)]:
        lag=round(delay*sr/1000)
        y[lag:,0]+=dry[:-lag,1]*level
        y[lag+700:,1]+=dry[:-lag-700,0]*level
    return y*10**((-18-loudness(y))/20)
overlap=round(1.2*sr)
angle=np.linspace(0,np.pi/2,overlap)[:,None]
mix=np.zeros((0,2)); chapters=[]
for i,(song,seconds) in enumerate(zip(songs,[43.64])):
    x=render(song,seconds)
    at=max(len(mix)-overlap,0)
    chapters.append(f"{at/sr:.2f} {song['track']}")
    if i:
        mix[-overlap:]*=np.cos(angle)
        x[:overlap]*=np.sin(angle)
        mix[-overlap:]+=x[:overlap]
        x=x[overlap:]
    mix=np.concatenate([mix,x])
mix[-overlap:]*=np.cos(angle)**2
mix*=min(10**((-16-loudness(mix))/20),.86/np.abs(mix).max())
print(*chapters,sep='\n')
print(f'{len(mix)/sr:.2f} s, {loudness(mix)} LUFS, peak {20*np.log10(np.abs(mix).max()):.2f} dBFS')
subprocess.run(ff+['-metadata','title=Harbor Lights','-metadata','album=Cartigan R8','-metadata','comment='+' | '.join(chapters),'-codec:a','libmp3lame','-b:a','320k','-y',str(dest)],input=raw(mix),check=True,stderr=subprocess.PIPE)
