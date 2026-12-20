"""Exercise the offline Web Audio graph. Use --travel for a short R10 check."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

audio = Path(__file__).resolve().parents[1] / 'app/src/main/assets/audio.js'
render = """async ({track, duration, bambooPiano=false, dsp="off", changes=false, folder=''}) => {
  const rate = 24000;
  const engine = new OfflineAudioContext(2, Math.ceil(rate * duration), rate);
  let clock = 0, tick;
  // Queue playback at the production scheduler's 110 ms interval before rendering.
  window.AudioContext = function() {
    return new Proxy(engine, {set(obj,key,val){obj[key]=val;return true;}, get(object,key) {
      if (key === 'state') return 'running';
      if (key === 'currentTime') return clock;
      const v = object[key];
      return typeof v === 'function' ? v.bind(object) : v;
    }});
  };
  window.setInterval = fn => (tick = fn);
  window.clearInterval = () => tick = null;
  if (Sound.setDSP(dsp)!==dsp) throw Error('Unknown DSP '+dsp);
  Sound.configure({music:!!track, musicVolume:100, sfxVolume:100, track, bambooPiano});
  if (folder) {
    Sound.play(folder==='close'?'fold':'unfold');
    clock=.061;
    if(folder==='reverse')Sound.play('fold');
    if(folder==='cancel')Sound.cancelFolder();
    if(folder==='mute'){
      Sound.configure({sfx:false});
      clock=.09;
      Sound.configure({sfx:true});
    }
  } else if (track) {
    if (!tick || Sound.nowPlaying() !== track) throw Error(track);
    for(clock=.11;clock < duration;clock+=.11){
      if(changes){
        Sound.setDSP(['speaker','clarity','warm','night','bass','detail','soft','arcade','off'][Math.floor(clock*4)%9]);
        if(clock<.2)Sound.configure({eq:{bands:[6,6,6,6,6]}});
      }
      tick();
    }
  } else {
    for(const cue of ['move','page','quickOpen','bank','open','launch','seat','journal','stamp','unfold','fold']) {
      Sound.play(cue);
      clock += .4;
    }
  }
  const clip = await engine.startRendering();
  const left = clip.getChannelData(0), right = clip.getChannelData(1);
  if (folder) {
    const contact=folder==='close'?.211:folder==='reverse'?.272:.280;
    const peak=(a,b)=>left.subarray(Math.round(a*rate),Math.round(b*rate))
      .reduce((high,v)=>Math.max(high,Math.abs(v)),0);
    return {start:peak(0,.061), impact:peak(contact,contact+.036), tail:peak(.14,.5)};
  }
  let peak=0, square=0, width=0, quiet=0, maxQuiet=0, maxJump=0;
  for(let i=0;i<left.length;i++){
    const l=left[i], r=right[i];
    peak=Math.max(peak,Math.abs(l),Math.abs(r));
    if(i)maxJump=Math.max(maxJump,Math.abs(l-left[i-1]),Math.abs(r-right[i-1]));
    square+=l*l+r*r; width+=(l-r)**2;
    quiet=Math.abs(l)+Math.abs(r)<.0001 ? quiet+1 : 0;
    maxQuiet=Math.max(quiet,maxQuiet);
  }
  return {peak, rms:Math.sqrt(square/(2*left.length)), stereo:width/left.length,
          silence:maxQuiet/rate, jump:maxJump};
}"""
with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'), chromium_sandbox=True)
    # Resolve by name, independently of playlist position or favorites order.
    page = browser.new_page(offline=True)
    page.add_script_tag(path=str(audio))
    page.add_script_tag(path=str(audio.with_name('record.js')))
    page.evaluate("""()=>{
      const host = document.createElement('div');
      for(const [i,track] of Sound.tracks.slice(1).entries()){
        paintSleeve(host,{track,index:1-i});
        if(Number(host.dataset.ink)!==i||host.querySelectorAll('.rec-sleeve').length!==1 ||
           !host.style.getPropertyValue('--rec-sky'))throw Error('Missing sleeve: '+track);
      }
    }""")
    page.close()
    travel = [
        ('Windbell Bay', 8 if '--travel' in sys.argv else 64*8*30/88+3, 'no-preference'),
        ('Firefly Hill', 8 if '--travel' in sys.argv else 64*6*30/80+3, 'no-preference'),
        ('Seafoam Steps', 8 if '--travel' in sys.argv else 64*8*30/96+3, 'no-preference'),
        ('Mint Sunrise', 8, 'no-preference'), ('Dewdrop Lane', 8, 'no-preference'),
        ('Spring Ticket', 8, 'no-preference'), ('Last Train', 8, 'no-preference'),
        ('Window Seat', 8 if '--travel' in sys.argv else 64*8*30/78+3, 'no-preference'),
        ('', 4.6, 'no-preference'), ('', 4.6, 'reduce')]
    previous = [
        ('Harbor Lights', 64*8*30/88+3, 'no-preference'),
        ('Bamboo Rain', 64*6*30/87+3, 'no-preference'),
        ('Rainy Patio', 32*8*30/101+1, 'no-preference'),
        ('Lunar Glass', 32*8*30/72+1, 'no-preference'),
        ('Pixel Relay', 32*8*30/119+1, 'no-preference'),
        ('Amber Hours', 32*6*30/84+1, 'no-preference')]
    for track, duration, motion in (travel if '--travel' in sys.argv else previous + travel):
        page = browser.new_page(offline=True, reduced_motion=motion)
        page.add_script_tag(path=str(audio))
        stats = page.evaluate(render, dict(track=track, duration=duration))
        print(track or motion, {k: round(v, 7) for k, v in stats.items()})
        assert .02 < stats['peak'] < .9 and .002 < stats['rms'] < .15
        assert stats['jump'] < .2 and stats['silence'] < .6
        if track:
            assert stats['stereo'] > 1e-7
            if track == 'Windbell Bay':
                assert .012 < stats['rms'] < .033 and stats['peak'] < .23, stats
                assert stats['jump'] < .045 and stats['silence'] < .1, stats
            if track == 'Firefly Hill':
                assert .009 < stats['rms'] < .025 and stats['peak'] < .19, stats
                assert stats['jump'] < .035 and stats['silence'] < .1, stats
                nocturne=stats['rms']
            if track == 'Seafoam Steps':
                assert nocturne < .85*stats['rms'], 'The nocturne should stay quieter than the daytime mix'
                assert .014 < stats['rms'] < .04 and stats['peak'] < .25, stats
                assert stats['jump'] < .05 and stats['silence'] < .1, stats
            if track == 'Bamboo Rain':
                # At full volume retain headroom for game, folder and navigation cues.
                assert .018 < stats['rms'] < .04 and stats['peak'] < .25
                assert stats['jump'] < .05 and stats['silence'] < .1
                solo = browser.new_page(offline=True, reduced_motion=motion)
                solo.add_script_tag(path=str(audio))
                piano = solo.evaluate(render, dict(track=track, duration=duration, bambooPiano=True))
                solo.close()
                print('Piano only', {k: round(v, 7) for k, v in piano.items()})
                assert .012 < piano['rms'] < stats['rms'] * .9 and piano['peak'] < stats['peak']
                assert piano['stereo'] > 1e-7 and piano['jump'] < .05 and piano['silence'] < .1
        elif motion == 'no-preference':
            normal = stats
        else:
            assert stats['rms'] < normal['rms']
        page.close()
    # A quick mute or canceled handoff must silence the scheduled contact.
    for action in ('open', 'close', 'reverse', 'cancel', 'mute'):
        page = browser.new_page(offline=True, reduced_motion='no-preference')
        page.add_script_tag(path=str(audio))
        stats = page.evaluate(render, dict(track='', duration=.5, folder=action))
        assert .01 < stats['start'] < .2, stats
        if action in ('cancel', 'mute'):
            assert stats['tail'] < .000001, stats
        else:
            assert .018 < stats['impact'] < .2, stats
        print('Folder', action, {k:round(v,6) for k,v in stats.items()})
        page.close()
    # Check the real synthesizer and each independent input to the shared mix.
    for track in ('Bamboo Rain', ''):
        levels = {}
        for preset in ('off','speaker','clarity','warm','night','bass','detail','soft','arcade'):
            page = browser.new_page(offline=True)
            page.add_script_tag(path=str(audio))
            stats = page.evaluate(render, dict(track=track, duration=4.6, dsp=preset))
            page.close()
            levels[preset] = stats['rms']
            assert .005 < stats['peak'] < .5 and stats['jump'] < .15, (preset, stats)
        assert len({round(v,6) for v in levels.values()}) == 9, levels
        assert .25 < levels['night']/levels['off'] < .6, levels
        print('DSP RMS', track or 'cues', {k:round(v,6) for k,v in levels.items()})
    page = browser.new_page(offline=True)
    page.add_script_tag(path=str(audio))
    stats = page.evaluate(render, dict(track='Bamboo Rain', duration=5, changes=True))
    assert .005 < stats['rms'] < .1 and stats['peak'] < .5 and stats['jump'] < .06, stats
    print('Maximum EQ with rapid route changes', {k:round(v,6) for k,v in stats.items()})
    # Ambience runs its own detail timer beside the score. Render with every
    # interval live, then pause midway: the bed must end and stay silent.
    air = """async ({ambience, music, pause}) => {
      const rate=24000, duration=9;
      const engine=new OfflineAudioContext(2,rate*duration,rate);
      let clock=0; const ticks=new Set();
      window.AudioContext=function(){return new Proxy(engine,{set(o,k,v){o[k]=v;return true;},get(o,k){
        if(k==='state')return 'running'; if(k==='currentTime')return clock;
        const v=o[k]; return typeof v==='function'?v.bind(o):v;}});};
      window.setInterval=fn=>{ticks.add(fn);return fn;}; window.clearInterval=fn=>ticks.delete(fn);
      Sound.configure({music, musicVolume:100, track:'Window Seat', ambience, ambienceVolume:100});
      for(clock=.11;clock<duration;clock+=.11){
        if(pause&&Math.abs(clock-4)<.06)Sound.setPaused(true);
        ticks.forEach(fn=>fn());
      }
      const clip=await engine.startRendering();
      const L=clip.getChannelData(0),R=clip.getChannelData(1);
      const rms=(a,b)=>{let s=0;for(let i=a*rate;i<b*rate;i++)s+=L[i]*L[i]+R[i]*R[i];return Math.sqrt(s/(2*(b-a)*rate));};
      let peak=0,width=0;
      for(let i=0;i<L.length;i++){peak=Math.max(peak,Math.abs(L[i]),Math.abs(R[i]));width+=(L[i]-R[i])**2;}
      return {peak, early:rms(1,4), late:rms(5,9), stereo:width/L.length, timers:ticks.size};
    }"""
    for ambience in ('Rain', 'Shore', 'Hearth'):
        page = browser.new_page(offline=True)
        page.add_script_tag(path=str(audio))
        stats = page.evaluate(air, dict(ambience=ambience, music=False, pause=False))
        page.close()
        print('Ambience', ambience, {k:round(v,6) for k,v in stats.items()})
        assert .004 < stats['early'] < .03 and stats['peak'] < .15 and stats['stereo'] > 1e-6, stats
        page = browser.new_page(offline=True)
        page.add_script_tag(path=str(audio))
        paused = page.evaluate(air, dict(ambience=ambience, music=True, pause=True))
        page.close()
        assert paused['late'] < 1e-5 and paused['timers'] == 0, paused
    page = browser.new_page(offline=True)
    page.add_script_tag(path=str(audio))
    silent = page.evaluate(air, dict(ambience='Off', music=False, pause=False))
    page.close()
    assert silent['peak'] == 0 and silent['timers'] == 0, silent
    print('Ambience stays silent when Off and ends when Cartigan pauses')
    browser.close()
