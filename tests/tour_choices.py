"""Exercise setup with a late display connection and a saved Android profile."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

source = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
sizes = [(340, 240), (320, 279), (368, 321), (480, 418), (620, 540), (640, 360), (960, 540)]
probe = """() => {
  const q = s => document.querySelector(s);
  const pad = (...keys) => keys.forEach(k => receive('input', k));
  const saved = () => sent.filter(([key]) => key === 'save').at(-1)[1];
  const current = (name, value) => {
    const page = q('.tour'), active = q('.tour button.current');
    if (!active || active !== document.activeElement || active.querySelector('span').textContent !== name ||
        (value && active.querySelector('small').textContent !== value)) throw Error('Focus or value: '+name);
    if (page.scrollHeight > page.clientHeight || page.scrollWidth > page.clientWidth)
      throw Error('Overflow on step '+page.dataset.step+' at '+innerWidth+' x '+innerHeight);
    for (const button of page.querySelectorAll('button')) {
      const box = button.getBoundingClientRect();
      if (!button.contains(document.elementFromPoint(box.x+box.width/2, box.y+box.height/2)))
        throw Error('Offscreen action: '+button.textContent);
    }
  };
  current('Get started');
  if (q('.setup-choices').children.length !== 2) throw Error('Single display');
  pad('up');current('Music','Off');
  receive('dual','true'); current('Music','Off');
  pad('a');current('Music','On');
  if (!saved().music || saved().musicVolume !== 35 || saved().sfx) throw Error('Sound changed');
  pad('right','a'); current('Folder view','Carousel');
  const {handCarousel, tvCarousel, handFoldersRows} = saved().layout;
  if (!handCarousel || tvCarousel || handFoldersRows !== 3) throw Error('Layout lost');
  pad('right','a');current('Library screen','Upper');
  if (!saved().swapped) throw Error('Screen change lost');
  pad('swap');current('Library screen','Lower');
  receive('dock','true');current('Get started');
  pad('up','right');current('Folder view','Grid');
  receive('dock','false');current('Folder view','Carousel');
  pad('down','a');current('Continue');
  pad('a');current('Choose game folder');
  receive('roms',JSON.stringify([{title:'Test',system:'GBA',id:'a',uri:'a'}]));
  current('Continue');pad('a');current('Open Home');
  if (q('.ready-summary span').textContent !== 'Carousel · Lower · Music on') throw Error('Missing choices');
  pad('swap');
  if (q('.ready-summary span').textContent !== 'Carousel · Upper · Music on') throw Error('Stale screen');
  pad('b');current('Continue');
  pad('b','b');current('Get started');
  q('.setup-choices button').click();current('Music','Off');
  pad('b');
  if (!q('#sheet').hidden || !saved().tourDone || saved().music || !saved().layout.handCarousel)
    throw Error('Skip lost preferences');
  if (sent.some(([key]) => ['home','homeSettings','roms','volumeScope','fill'].includes(key)))
    throw Error('Unrequested Android action');
}"""

library = """() => {
  const q = s => document.querySelector('.tour '+s);
  const pad = (...keys) => keys.forEach(k => receive('input', k));
  const scans = () => sent.filter(([key]) => key === 'roms').length;
  const requests = () => sent.filter(([key]) => key === 'fill').map(row => row[1]);
  function current(name) {
    const page = document.querySelector('.tour');
    if (q('button.current span').textContent !== name || q('button.current') !== document.activeElement ||
        page.scrollHeight > page.clientHeight || page.scrollWidth > page.clientWidth)
      throw Error('Layout or focus: '+name+' at '+innerWidth+' x '+innerHeight);
  }
  pad('a','a');
  receive('roms','[]');
  current('Choose game folder');
  if (q('.folder-example b').textContent.includes('No games')) throw Error('Premature empty scan');
  q('button.current').click();
  receive('roms','[]');
  current('Choose game folder');
  if (q('button.current small').textContent !== 'Retry' || scans() !== 1) throw Error('No retry');
  pad('down','a');
  current('Open Home');
  if (!q('p').textContent.includes('Game library')) throw Error('Missing setup path');
  pad('b');
  current('Set up later');
  pad('up','a');
  if (scans() !== 2) throw Error('Unexpected scan count');
  const games = ['first','second','saved'].map(id => ({
    id, uri:'content://sample/'+id, title:id, system:'GBA', hasArt:id==='saved'
  }));
  receive('roms',JSON.stringify(games));
  current('Continue');
  if (requests().length) throw Error('Automatic network request');
  pad('up');
  current('Find missing covers');
  const button = q('button.current');
  receive('artSaved','first');
  button.click();
  const [request] = requests();
  if (requests().length !== 1 || !request.coversOnly || request.games.length !== 1 ||
      request.games[0].id !== 'second' || 'uri' in request.games[0]) throw Error('Wrong cover scope');
  Tour.refresh();
  current('Find missing covers');
  if (q('button.current') !== button || !q('.scan-status').textContent.includes('1 missing cover'))
    throw Error('Cover import replaced focus or failed to update the counter');
  receive('artSaved','second');
  button.click();
  Tour.refresh();
  current('Continue');
  if (requests().length !== 1 || !q('.scan-status').textContent.includes('All covers ready'))
    throw Error('A stale touch requested a covered library');
  pad('a','b');
  current('Continue');
  pad('a','a');
  receive('roms','[]');
  if (document.querySelector('.tour') || sent.some(([key])=>['home','homeSettings'].includes(key)))
    throw Error('Unexpected dialog or role request');
}"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    for width, height in sizes:
        page = browser.new_page(viewport=dict(width=width, height=height), offline=True, reduced_motion='reduce')
        errors = []
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.add_init_script('window.sent=[]; window.Thor={send(k,v){sent.push([k,JSON.parse(v)])},buzz(){}}')
        page.goto(source.as_uri())
        page.evaluate("""receive('profile',JSON.stringify({tourDone:false, boot:'Off',
          music:false, musicVolume:35, sfx:false, layout:{handFoldersRows:3,tvCarousel:false}}))""")
        page.locator('.tour').wait_for(timeout=4500)
        page.evaluate(probe)
        page.reload()
        page.evaluate("""receive('profile', JSON.stringify({tourDone:false, boot:'Off',
          theme:'Night Glass', music:false, sfx:false}))""")
        page.locator('.tour').wait_for(timeout=4500)
        page.evaluate(library)
        assert not errors, errors
        page.close()
    browser.close()
print('PASS first-run choices, display changes, focus, skip, empty scan retry, cover scope and optional access at', len(sizes), 'sizes')
