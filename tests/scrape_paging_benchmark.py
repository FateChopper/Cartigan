from pathlib import Path
import os
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=b.new_page(offline=True,viewport={'width':520,'height':454},reduced_motion='reduce')
    page.add_init_script('window.Thor={send(){},buzz(){}}')
    page.goto(next(Path('.').glob('*-Preview.html')).resolve().as_uri())
    print(page.evaluate("""()=>{
        const roms=Array.from({length:20000},(_,i)=>({id:'rom-'+i,title:'Dawn '+i,system:i%2?'3DS':'NDS',uri:'content://fake/'+i,path:'test/'+i+'.nds'}));
        receive('profile',JSON.stringify({tourDone:true,music:false,motion:false,boot:'Off'}));receive('roms',JSON.stringify(roms));
        const pad=k=>receive('input',k);
        const pick=n=>[...document.querySelectorAll('#sheet button > span')].find(e=>e.textContent===n).click();
        pad('start');pick('Scrape');pick('One game');pad('x');
        const field=document.querySelector('#sheet input');
        field.value='dawn';field.dispatchEvent(new Event('input',{bubbles:true}));
        let n=0;
        const old=String.prototype.normalize;String.prototype.normalize=function(...args){n++;return old.apply(this,args)};
        const t=performance.now();pad('start');
        const first=performance.now()-t,firstCalls=n;
        n=0;
        const u=performance.now();for(let i=0;i<60;i++)pad('r');
        return {firstCalls,firstMs:first,pageCalls:n,paging60Ms:performance.now()-u,range:document.querySelector('#sheet p').textContent};
    }"""))
    b.close()
