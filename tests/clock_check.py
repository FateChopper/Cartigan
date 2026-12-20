from pathlib import Path
from playwright.sync_api import sync_playwright
import os,sys
with sync_playwright() as p:
 b=p.chromium.launch(executable_path=os.environ.get('CHROME'))
 page=b.new_page(reduced_motion='reduce',offline=True)
 page.clock.install()
 page.goto(Path(sys.argv[1]).resolve().as_uri())
 stage=page.frame(name='cartigan-stage')
 page.clock.run_for(2100)
 stage.evaluate("""()=>{window.renders=0;new MutationObserver(()=>window.renders++).observe(document.querySelector('#now'),{childList:true});pauseHero(true)}""")
 page.clock.fast_forward(46000)
 stopped=stage.evaluate('renders')
 stage.evaluate('pauseHero(false)')
 resumed=stage.evaluate('renders')
 page.clock.fast_forward(16000)
 later=stage.evaluate('renders')
 print('Paused, resumed, next interval',stopped,resumed,later)
 assert (stopped,resumed,later)==(0,1,2)
 b.close()
