"""Run against the bundled dual-screen demo with Playwright Chromium."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

# Look for a single bad frame while rapidly changing selection, not just a
# settled screenshot. Every visible bitmap should stay attached and decoded.
CHECK = """async () => {
  const list=()=>Array.from(document.querySelectorAll('.ld-grid .ld-slot'));
  const cards=list(),images=cards.map(el=>el.querySelector('img'));
  if(cards.length < 3)throw Error('missing fixture');
  await Promise.all(images.map(img=>img.decode()));
  let frames=0;
  for(const key of ['right','right','left','left','down','up']){
    const previous=document.querySelector('.ld-grid .chosen');
    receive('input',key);
    if(previous===document.querySelector('.ld-grid .chosen'))throw Error('selection stalled');
    for(let i=0;i<4;i++){
      await new Promise(requestAnimationFrame);
      const curr=list();
      if(curr.length!==cards.length || curr.some((x,j)=>x!==cards[j]||
        x.querySelector('img')!==images[j]||!images[j].complete||!images[j].naturalWidth))
        throw Error('cartridge replaced');
      for(const tile of curr){
        const motion=getComputedStyle(tile.querySelector('.ld-cart')).animationName;
        if(motion!=='none' && (!tile.classList.contains('chosen') || motion!=='case-select, case-drift'))
          throw Error('unexpected cartridge motion '+motion);
      }
      for(const img of images){
        for(let el=img;el;el=el.parentElement){
          const style=getComputedStyle(el);
          if(style.opacity!=='1'||style.visibility!=='visible'||style.display==='none')throw Error('invisible '+el.className);
        }
      }
      frames++;
    }
  }
  return frames;
}"""

SOLID = r"""async selector => {
  const nodes=[...document.querySelectorAll(selector)];
  if(!nodes.length) throw Error('no surface '+selector);
  const ctx=document.createElement('canvas').getContext('2d');
  for(let i=0;i<12;i++){
    await new Promise(requestAnimationFrame);
    for(const node of nodes){
      const style=getComputedStyle(node);
      function opaque(color) {
        if (!CSS.supports('color',color)) return false;
        ctx.clearRect(0,0,1,1);
        ctx.fillStyle=color;
        ctx.fillRect(0,0,1,1);
        return ctx.getImageData(0,0,1,1).data[3]===255;
      }
      // A solid gradient resets background-color to transparent. Verify
      // every resolved color stop instead of ignoring the gradient layer.
      const fill=style.backgroundImage;
      const stops=fill.match(/(?:rgba?|color)\([^)]+\)/g)||[];
      const solidGradient=fill.startsWith('linear-gradient(') &&
        stops.length>=2 && stops.every(opaque);
      if(!opaque(style.backgroundColor) && !solidGradient)
        throw Error('see-through '+node.className+' '+style.backgroundColor+' '+fill);
      for(let el=node;el;el=el.parentElement){
        if(getComputedStyle(el).opacity!=='1')throw Error('fade on '+el.className);
      }
    }
  }
  // Buttons and the dock own their reserved strips. The workspace must
  // fill the area between them without extending into the dock hit boxes.
  const panel=document.querySelector('.ld-workspace');
  const rect=panel.getBoundingClientRect();
  const ribbon=document.querySelector('.home-ribbon')?.getBoundingClientRect();
  const firstRow=panel.querySelector('.ld-grid').getBoundingClientRect();
  const above=ribbon?.bottom||0;
  const reserved=ribbon?ribbon.height*.76:0;
  if(rect.top<above-.5 || rect.bottom>innerHeight+.5 ||
     rect.height<(innerHeight-above-reserved)*.95)
    throw Error('Unused workspace or obscured dock');
  if(firstRow.top<rect.top-1 || firstRow.bottom>rect.bottom+1)
    throw Error('Grid outside workspace');
}"""

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(viewport=dict(width=864,height=1080))
    page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
    grid=page.frame(name='cartigan-preview')
    grid.get_by_text('Skip setup',exact=True).click()
    for theme in ('Pearl Mint','Cosmos'):
        grid.evaluate("theme=>Themes.apply(theme,'','Auto',true)",theme)
        grid.evaluate(SOLID,'.ld-grid .ld-pocket,.ld-grid .ld-back')
        grid.evaluate("receive('input','a')")
        grid.locator('.folder-flight').wait_for(state='detached',timeout=1800)
        grid.evaluate(SOLID,'.ld-workspace.is-open')
        print(theme,grid.evaluate(CHECK),'stable navigation frames',flush=True)
        grid.evaluate("receive('input','b')")
        grid.locator('.folder-flight').wait_for(state='detached',timeout=1800)
        page.locator('#swap').click()
    browser.close()
