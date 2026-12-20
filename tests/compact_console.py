"""Check all quick pages on short displays, with large text and a full badge."""
from pathlib import Path
import os
import sys
from playwright.sync_api import sync_playwright

preview = Path(sys.argv[1] if len(sys.argv) > 1 else 'Cartigan-R8-Preview.html')
measure = """scale => {
  const q=document.querySelector('.cq');
  q.style.fontSize='';
  q.style.fontSize=(parseFloat(getComputedStyle(q).fontSize)*scale)+'px';
  const issues=[];
  for(let page=0;page<3;page++){
    receive('input','r');
    const visible=[...q.querySelectorAll('button')].filter(el=>el.offsetWidth);
    const guide=q.querySelector('.cq-guide');
    if(guide.offsetWidth){
      if(guide.getBoundingClientRect().right>q.querySelector('.cq-controls').getBoundingClientRect().left)
        issues.push('overlapping shoulder guide');
      if(!guide.querySelectorAll('i')[(page+1)%3].classList.contains('lit'))issues.push('wrong guide');
    }
    if(visible.length!==(q.querySelector('.cq-rail>button').offsetWidth?16:13)||!q.querySelector('.cq-search-key')?.offsetWidth||!q.querySelector('.cq-recent-key')?.offsetWidth||!q.querySelector('.cq-folder-key')?.offsetWidth)issues.push('missing shortcut');
    for(const button of visible){
      const b=button.getBoundingClientRect(), name=button.innerText;
      const minHeight=innerHeight<284?Math.floor(innerHeight/5)-2:innerHeight<435?36:44;
      if(b.height<minHeight)issues.push('short '+name);
      if(button.scrollWidth>b.width+1||button.scrollHeight>b.height+1)issues.push('clipped '+name);
      if(!button.contains(document.elementFromPoint(b.left+b.width/2,b.top+b.height/2)))issues.push('blocked '+name);
      for(const el of button.children){
        const r=el.getBoundingClientRect();
        if(r.width&&(r.top<b.top-1||r.bottom>b.bottom+1||r.left<b.left-1||r.right>b.right+1))issues.push('overflow '+name);
      }
    }
  }
  return issues;
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce')
    page.add_init_script("window.Thor={send(name,json){const v=JSON.parse(json);if(name==='quickSurface'&&v.open)receive('quickReady',v.ticket);},buzz(){}}")
    page.goto(preview.resolve().as_uri())
    page.evaluate("""receive('profile',JSON.stringify({tourDone:true,boot:'Off'}));
      receive('dual','true'); receive('input','quick');
      receive('alertCount','101'); receive('tileStates','Starting|Stopping')""")
    assert page.locator('.cq-bell small').inner_text() == '99+'
    sizes = [(320,180),(352,198),(382,214),(320,480),(390,600),(400,400),
             (460,345),(490,285),(530,290),(640,360),(864,486),(1024,768)]
    for width,height in sizes:
        page.set_viewport_size(dict(width=width,height=height))
        for scale in [1,1.25,1.5]:
            issues = page.evaluate(measure, scale)
            assert not issues, (width,height,scale,issues)
    browser.close()
    print(f'Quick panel layout passed across {len(sizes)} sizes, three text scales and all pages')
