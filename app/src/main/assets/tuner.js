// Presets store the same five signed dB values as the manual controls.
window.Tuner=(()=>{
  'use strict';
  const curves=[
    ['Flat',[0,0,0,0,0]],
    ['Small speakers',[-3,2,1,2,0]],
    ['Warm',[3,2,0,-1,-2]],
    ['Clarity',[-2,-1,1,3,1]],
    ['Gentle',[0,1,0,-3,-4]],
    ['Full range',[3,1,-1,1,2]]
  ];
  const labels=['100 Hz · Bass','320 Hz · Warmth','1 kHz · Midrange','3.2 kHz · Presence','10 kHz · Air'];
  const level=db=>(db>0?'+':'')+db+' dB';
  function open({p,menu,save,back,say}){
    function set(bands,i){
      p.eq={bands:[...bands]};
      Sound.configure({eq:p.eq});
      save();
      home(i);
    }
    function home(i=0){
      const db=Sound.bands(p.eq);
      const preset=curves.findIndex(([,curve])=>curve.every((v,j)=>v===db[j]));
      const presets=()=>menu('Sound presets',curves.map(([name,curve],j)=>
        [name,()=>set(curve,0),preset===j?'Selected':'']),()=>home(),Math.max(0,preset));
      const rows=labels.map((label,k)=>[label,idx=>{
        const choices=Array.from({length:13},(_,j)=>{
          const value=j-6;
          return [level(value),()=>{db[k]=value;set(db,idx);},value===db[k]?'Selected':''];
        });
        menu(label,choices,()=>home(idx),db[k]+6,'Lower the level to soften this frequency or raise it to bring it forward.');
      },level(db[k])]);
      menu('Audio tuner',[
        ['Preset',presets,curves[preset]?.[0]||'Custom'],
        ['Test sound',()=>{if(!Sound.sample())say('Enable menu sounds and raise the effects volume to test.');},'Low to high'],
        ...rows,
        ['Reset to flat',()=>set(curves[0][1],0)]
      ],back,i,'Tunes Cartigan music and menu sounds. Boosts automatically lower the mix level to leave headroom.');
    }
    home();
  }
  const events = [
    ['Selection','selection','browse'], ['Page turns','page','page'],
    ['Open folder','folder','unfold'], ['Close folder','close','fold'],
    ['Menus','menu','open'], ['Launch game','launch','launch']
  ];
  function sounds({p,menu,save,say,back}){
    function apply(styles){
      p.cueStyles=styles;
      Sound.configure({cueStyles:styles});
      save();
    }
    function select(i){
      const [title,group,cue]=events[i];
      const saved=Sound.instrument(group,p.cueStyles);
      let choice=saved;
      function draw(focus){
        const options=Sound.instruments.map(style=>[style,()=>{
          choice=style;
          draw(Sound.instruments.indexOf(style));
          if(!p.sfx||!p.sfxVolume)return say('Enable menu sounds and raise effects volume to listen.');
          Sound.play(cue,group,style);
        },style===choice?'Selected':'']);
        const section=menu(title,[
          ...options,
          ['Apply sound',()=>{apply({...p.cueStyles,[group]:choice});show(i);},choice]
        ],()=>show(i),focus,'Choose a sound to hear it. Apply to save, or go back to discard.');
        // Do not mix a menu-open sound into the audition.
        const keys=section.querySelectorAll('button');
        options.forEach(([,preview],n)=>{keys[n].onclick=preview;});
      }
      draw(Sound.instruments.indexOf(saved));
    }
    function show(i=0){
      menu('Action sounds',[
        ...events.map(([label,group])=>[label,select,Sound.instrument(group,p.cueStyles)]),
        ['Restore original sounds',()=>{apply({});show();}]
      ],back,i,'Silent keeps vibration available. Music, volume and controller settings stay independent.');
    }
    show();
  }
  function feedback({p,menu,save,back}){
    const groups=[
      ['Navigation','navigation'],['Menus','menu'],['Folders','folders'],
      ['Game launches','launch'],['Rewards','rewards'],['Alerts and startup','alerts']
    ];
    const master=!p.haptics||!p.vibration?'Haptics muted':
      window.Thor?'Master vibration '+p.vibration+'%':'Preview only · Android hardware required';
    function commit(levels){
      p.pulseLevels=levels;
      Sound.configure({pulseLevels:levels});
      save();
    }
    function select(i){
      const [label,group]=groups[i];
      let choice=Sound.pulseLevel(group,p.pulseLevels);
      function draw(){
        const options=Sound.pulseOptions.map(level=>[level,()=>{
          choice=level;
          draw();
          Sound.samplePulse(group,level);
        },level===choice?'Selected':'']);
        const page=menu(label,[
          ...options,
          ['Apply vibration',()=>{
            const levels={...p.pulseLevels};
            if(choice==='Original')delete levels[group];
            else levels[group]=choice;
            commit(levels);
            show(i);
          },choice]
        ],()=>show(i),Sound.pulseOptions.indexOf(choice),master+'. Choose a length to try it. Back discards the change.');
        // Keep the standard open cue out of the vibration preview.
        const keys=page.querySelectorAll('button');
        options.forEach(([,preview],n)=>{keys[n].onclick=preview;});
      }
      draw();
    }
    function show(i=0){
      menu('Vibration by action',[
        ...groups.map(([label,group])=>[label,select,Sound.pulseLevel(group,p.pulseLevels)]),
        ['Restore pulse lengths',()=>{commit({});show();}]
      ],back,i,master+'. Shorten or mute individual pulses without changing sound or master vibration.');
    }
    show();
  }
  return {open,sounds,feedback};
})();
