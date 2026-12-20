"""Read actual controller focus, first-run hints and title ID keys across theme and accent choices."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import os,sys
source=Path(sys.argv[1]); out=Path(sys.argv[2]) if len(sys.argv)>2 else None
if out:out.mkdir(exist_ok=True,parents=True)
probe="""mode=>{
 const ctx=document.createElement('canvas').getContext('2d');
 function light(c){
  ctx.clearRect(0,0,1,1);ctx.fillStyle=c;ctx.fillRect(0,0,1,1);
  let [r,g,b,a]=ctx.getImageData(0,0,1,1).data;
  if(a!==255)throw Error(c);
  return [r,g,b].reduce((s,n,i)=>s+[.2126,.7152,.0722][i]*(n<=10?n/3294.6:((n/255+.055)/1.055)**2.4),.05)
 }
 const ratio=(fg,bg)=>{const v=light(fg)/light(bg);return +Math.max(v,1/v).toFixed(3)};
 const data=[];
 const sample=(theme,acc,keys)=>{
   document.documentElement.dataset.keycaps=keys;
   Themes.apply(theme,acc,'Auto',false,'',35);
   const panel=document.querySelector('#sheet section');
   const x=getComputedStyle(panel).getPropertyValue('--panel').trim();
   const picked=getComputedStyle(panel.querySelector('button.current'));
   const a={theme,acc,keys,outline:ratio(picked.outlineColor,x)};
   if(mode==='tour'){
     const hint=getComputedStyle(panel.querySelector('button.current small'));
     a.hint=ratio(hint.color,hint.backgroundColor==='rgba(0, 0, 0, 0)'?picked.backgroundColor:hint.backgroundColor);
   }else{
     const el=getComputedStyle(panel.querySelector('.tk-entry input'));
     const letters=Array.from('ABCDEF',id=>getComputedStyle(panel.querySelector('button[data-key='+id+']')));
     a.caret=ratio(el.caretColor,el.backgroundColor);
     a.letters=Math.min(...letters.map(letter=>ratio(letter.color,letter.backgroundColor)));
   }
   data.push(a)
 };
 for(const theme of Themes.names)sample(theme,'','Auto');
 if(mode!=='tour')for(const k of ['Pearl','Graphite','High contrast'])sample('Citrus','',k);
 sample('Mint Waves','#fbffff','Auto');sample('Midnight','#20294d','Auto');
 Themes.apply('Citrus','','Auto',false,'',35);
 return data;
}"""
fail=[]
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
 p=browser.new_page(viewport={'width':600,'height':855},offline=True,reduced_motion='reduce')
 p.set_default_timeout(4500)
 p.goto(source.resolve().as_uri()+'#setup')
 g=p.frame(name='cartigan-preview')
 g.get_by_text('Get started',exact=True).click()
 for mode in ('tour','keyboard'):
  if mode=='keyboard':
   g.evaluate("""()=>{sheet.replaceChildren();ThorKeys.open(sheet,'Peanuts title ID','123ABC',()=>{},()=>{},'Enter the 16 characters in brackets in the .nutshell filename.','hex');}""")
  data=g.evaluate(probe,mode)
  for field,minimum in [('outline',3),('caret',3),('letters',4.5),('hint',4.5)]:
   if field not in data[0]:continue
   bad=[s for s in data if s[field]<minimum]
   print(mode,field,len(data),'cases',min(s[field] for s in data),'min',len(bad),'failures',flush=True)
   if bad:fail.append((mode,field,bad[0]))
  if out:p.screenshot(path=out/(mode+'.png'))
  if mode=='keyboard':
   path='right right right a right a right a down left left a right a right a'
   g.evaluate("steps=>steps.forEach(k=>ThorKeys.handle(k))",path.split())
   assert g.locator('.tk-entry input').input_value()=='ABCDEF'
   print('Passed controller entry A through F',flush=True)
 browser.close()
assert not fail,fail
