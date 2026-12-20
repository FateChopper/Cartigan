"""Exercise guide state, persistence and bounds in an exported single-screen build."""
import os
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright

preview = Path(sys.argv[1]).resolve().as_uri()
bounds = """() => {
  const guide = document.querySelector('.tv-guide');
  const pins = document.querySelector('.ld-pins');
  const strip = document.querySelector('html[data-read-strip] .ld-sr');
  const footer = document.querySelector('.tv-footer').getBoundingClientRect();
  const work = document.querySelector('.ld-workspace').getBoundingClientRect();
  const safe = Math.min(innerWidth,innerHeight)*.06;
  const issues=[];
  if(work.bottom>footer.top+.5)issues.push('footer overlaps workspace');
  if(strip && strip.getBoundingClientRect().bottom>footer.top+.5)issues.push('reading strip');
  if(guide.scrollWidth>guide.clientWidth+1)issues.push('guide overflow');
  for(const node of [guide,...guide.children,...pins.children]){
    const rect=node.getBoundingClientRect();
    if(!rect.width)continue;
    if(Math.min(rect.x,rect.y,innerWidth-rect.right,innerHeight-rect.bottom)<safe-1)
      issues.push('inset: '+node.innerText);
    if(rect.left<footer.left-1||rect.right>footer.right+1)
      issues.push('sides: '+node.innerText);
    if(!node.contains(document.elementFromPoint(rect.x+rect.width/2,rect.y+rect.height/2)))
      issues.push('blocked: '+node.innerText);
  }
  return issues;
}"""
sizes=[(320,180),(390,600),(560,480),(640,640),(854,480),(1024,768),(1280,720),(1920,1080)]
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,reduced_motion='reduce')
    page.set_default_timeout(4500)
    errors=[]
    page.on('pageerror',lambda err:errors.append(str(err)))
    page.add_init_script("localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off'}))")
    page.goto(preview)
    page.evaluate("receive('dock','true')")
    def key(value):
        page.evaluate("key=>receive('input',key)",value)
    def action(button):
        return page.locator(f'.tv-guide [data-key="{button}"]').text_content()
    for strip in [0,1]:
        profile=dict(boot='Off',tourDone=True,tvInset=6,pins=['demo0','demo1','demo2'],
                     displayReading={'tv':{'strip':strip,'size':2}},transition='Off')
        page.evaluate("p=>receive('profile',JSON.stringify(p))",profile)
        assert action('A')=='AOpen' and action('X')=='XPin'
        key('x')
        assert action('X')=='XUnpin'
        assert page.locator('.ld-pins button').count()==3
        for scene in ['folders','games','shelf']:
            if scene=='games':
                key('a')
                assert action('A')=='APlay' and action('X')=='XFavorite'
                key('x')
                assert action('X')=='XUnfavorite'
            if scene=='shelf':
                key('r3')
            for width,height in sizes:
                page.set_viewport_size({'width':width,'height':height})
                if issues:=page.evaluate(bounds):
                    errors.append((scene,width,height,strip,issues))
    page.evaluate("receive('dock','false')")
    assert not page.locator('.tv-guide,.tv-scenery').count()
    page.evaluate("receive('dock','true')")
    key('start')
    page.locator('.settings-header nav').get_by_text('Device',exact=True).click()
    page.get_by_text('Displays & controls',exact=True).click()
    page.get_by_text('TV controller guide',exact=True).click()
    assert not page.locator('.tv-guide').count()
    assert not page.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).tvGuide")
    page.get_by_text('TV controller guide',exact=True).click()
    assert page.locator('.tv-guide').count()==1
    browser.close()
assert not errors,errors[:10]
print('TV guides passed controller actions, pinned titles, safe margins, reading strip and display settings.')
