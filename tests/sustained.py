"""Seek each wallpaper track past old finite effects. Pass the offline Dual HTML."""
import os
from pathlib import Path
import sys

from playwright.sync_api import sync_playwright


SCENES = """async () => {
  const sky = document.querySelector('#tb-sky');
  const side = document.documentElement.dataset.screen;
  const scenes = [
    ...Themes.names.map(theme => [theme, 'Auto']),
    ...Themes.wallpapers.filter(w => !['Auto','Custom'].includes(w)).map(w => ['Mint Waves', w]),
  ];
  const issues = [];
  const totals = {};
  const photo = URL.createObjectURL(new Blob([
    '<svg xmlns="http://www.w3.org/2000/svg" width="48" height="32"><rect width="48" height="32" fill="teal"/></svg>'
  ],{type:'image/svg+xml'}));
  scenes.push(['Mint Waves','Custom']);
  const required = {
    opal:['live-ribbon','live-glint'],
    pocket:['live-ribbon','live-current','live-glint'],
    moonlit:['live-ribbon','live-current','live-glint'],
    mintwave:['mw-near','mw-far','live-ribbon','live-crest','live-foam'],
    nightglass:['mw-near','mw-far','live-ribbon','live-crest','live-foam'],
    harbor:side==='upper'?['tb-cloud','tb-twinkle','tb-float']:['tb-twinkle','live-hover'],
    duskport:side==='upper'?['tb-cloud','tb-twinkle','tb-float']:['tb-twinkle','live-hover'],
    local:['tb-float','tb-twinkle'],
    lantern:['tb-float','tb-twinkle']
  };
  function snapshot(item) {
    const style=getComputedStyle(item);
    const m=new DOMMatrixReadOnly(style.transform==='none'?undefined:style.transform);
    const box=item.getBoundingClientRect();
    const visible=style.visibility!=='hidden' && Number(style.opacity)>0 &&
      box.width>0 && box.height>0 && box.right>0 && box.bottom>0 &&
      box.left<innerWidth && box.top<innerHeight;
    // Local coordinates prevent motion inherited from a shared ancestor passing the test.
    return {position:[m.e,m.f,m.a*100,m.b*100,m.c*100,m.d*100],
            alpha:Number(style.opacity),visible};
  }

  function measure(name,layer) {
    // The train intentionally arrives once. Check every other illustration group.
    const selector = [
      '.mw-near','.mw-far','.tb-cloud:not(.tb-train)','.tb-float','.tb-twinkle',
      '.live-ribbon','.live-hover','.live-photo','.live-scene > [class]','.live-icon'
    ].join(',');
    const items=[...layer.querySelectorAll(selector)];
    const icons=[...layer.querySelectorAll('.live-icon')];
    const glass=layer.querySelectorAll('.mw-near use,.mw-far use');
    if (!items.length) issues.push(name+' has no targets');
    if (icons.length<4 || icons.length<glass.length) issues.push(name+' missing individual icons');
    for (const cls of required[layer.dataset.landscape] || []) {
      if (name!=='Custom' && !layer.querySelector('.'+cls)) issues.push(name+' missing '+cls);
    }
    const groups=items.map(item=>item.getAnimations());
    const samples=[32000,34300,37700,61000,63300,66700].map(time=>{
      for (const group of groups) for (const a of group) a.currentTime=time;
      return items.map(snapshot);
    });
    const paths=new Set();
    for (const [i,item] of items.entries()) {
      const isIcon=item.classList.contains('live-icon');
      const id=isIcon?'live-icon':item.getAttribute('class');
      const key=name+' / '+id+' #'+i;
      const loops=groups[i].filter(a=>a.effect.getTiming().iterations===Infinity);
      if (!loops.some(a=>a.playState==='running')) issues.push(key+' has no running loop');
      if (!samples.some(s=>s[i].visible)) issues.push(key+' was never visible');
      for (const start of [0,3]) {
        const first=samples[start][i];
        const later=[samples[start+1][i],samples[start+2][i]];
        const vectors=later.map(sample=>sample.position.map((v,j)=>v-first.position[j]));
        const moved=vectors.some(delta=>delta.some(x=>Math.abs(x)>1));
        const faded=later.some(s=>Math.abs(first.alpha-s.alpha)>.05);
        if (!moved && (isIcon||!faded)) issues.push(key+' stalled at '+(start?'61s':'32s'));
        if (isIcon && start) paths.add(vectors.flat().map(x=>x.toFixed(2)).join());
      }
      totals[id]=(totals[id]||0)+1;
    }
    if (icons.length && paths.size<2) issues.push(name+' has synchronized icon motion');
  }
  try {
    for (const [theme,scene] of scenes) {
      Themes.apply(theme,'',scene,true,scene==='Custom'?photo:'');
      if (scene==='Custom') await sky.querySelector('img').decode();
      measure(scene==='Auto'?theme:scene,sky);
    }
  } finally {
    Themes.apply('Mint Waves','','Auto',true);
    URL.revokeObjectURL(photo);
  }
  return {side,scenes:scenes.length,totals,issues};
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(viewport=dict(width=980, height=930), offline=True,
                            reduced_motion='no-preference')
    page.set_default_timeout(20000)
    errors = []
    page.on('pageerror',lambda err: errors.append(str(err)))
    page.add_init_script("""if (window===top) localStorage.setItem('thorbit-r3',
      JSON.stringify({boot:'Off',music:false,tourDone:true,motion:true,animated:true,homeShapes:'Soft'}))""")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    for frame_name, side in [('cartigan-preview','lower'),('cartigan-stage','upper')]:
        frame = page.frame(name=frame_name)
        frame.wait_for_selector('#tb-sky svg')
        result = frame.evaluate(SCENES)
        assert result['side'] == side
        print(side, result['scenes'], 'scenes,', sum(result['totals'].values()),
              'tracks including', result['totals'].get('live-icon',0), 'icons,', len(result['issues']), 'issues')
        errors.extend(side+' '+message for message in result['issues'])
    browser.close()
    assert not errors, '\n'.join(dict.fromkeys(errors))
    print('PASS scenery layers and individual icons move beyond 32 and 61 seconds on both screens')
