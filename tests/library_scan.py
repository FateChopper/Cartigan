"""Offline Android bridge fixture for missing saves, duplicate discs and SD rescans."""
import os
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

INDEX = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()


def run(browser):
    page = browser.new_page(offline=True, viewport={'width': 560, 'height': 330},
                            reduced_motion='reduce', has_touch=True)
    page.set_default_timeout(3500)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""
      window.commands=[];
      window.Thor={send(method){commands.push(method)},buzz(){}};
      window.pad=(...keys)=>keys.forEach(k=>receive('input',k));
      window.sendList=(type,rows)=>receive(type,JSON.stringify(rows));
      window.game=(id,path,system='GBA')=>({id,title:'Ribbon',system,path,uri:'content://private/'+id});
    """)
    page.goto(INDEX)
    page.evaluate("""
      window.copies=Array.from({length:7},(_,i)=>game('copy'+i,'Card '+i+'/Ribbon.gba'));
      copies[2].title=' Ribbon   ';
      copies[4].path='content://private/secret.gba';
      window.large=Array.from({length:4000},(_,i)=>({...game('item'+i),title:'Title '+i}));
      window.library=[...large,...copies,game('other','DS/Ribbon.nds','DS')];
      sendList('profile',{boot:'Off',music:false,motion:false,tourDone:true,
        recent:['copy5','private/missing'],favorites:['copy0','copy5'],
        later:['copy5','private/missing'],pins:['private/missing','app.live'],
        metadata:{'private/missing':{title:'Ribbon'}},
        folders:{'set:1':{label:'Travel'}},
        collections:{
          'set:1':{name:'Old name',ids:['copy5','private/missing','private/missing']},
          'set:2':{name:'Local',ids:[...large.map(g=>g.id),'app.live','private/other',null,42]},
          'set:bad':{name:'Bad data',ids:'private/corrupt'}
        }});
      sendList('roms',library);
      sendList('apps',[game('app.live','','Android')]);
      commands.length=0;
      pad('start');
    """)
    sheet = page.locator('#sheet')

    def row(label):
        return sheet.locator('button').filter(has=page.get_by_text(label, exact=True)).first

    def count(label, number):
        expect(row(label).locator('small')).to_have_text(str(number))

    row('Library check').click()
    count('Possible duplicates', 7)
    # Scans used to leave counts stale until reopening the diagnostic.
    page.evaluate("sendList('roms',large)")
    count('Possible duplicates', 0)
    count('Unavailable recents', 2)
    page.evaluate("sendList('roms',library)")
    count('Missing from saved lists', 2)
    row('Missing from saved lists').click()
    expect(sheet.locator('button')).to_have_count(3)
    expect(sheet).not_to_contain_text('private')
    row('Ribbon').click()
    for text in ['Play later', 'Home shortcuts', 'Travel', 'Recent']:
        expect(sheet).to_contain_text(text)
    expect(sheet).not_to_contain_text('private')
    # Reconnecting only a same-name copy did not recover this exact ID.
    page.evaluate("sendList('roms',[...library,game('private/missing','New/Ribbon.gba')])")
    count('Missing from saved lists', 1)
    count('Unavailable recents', 0)
    page.evaluate("sendList('apps',[])")
    count('Missing from saved lists', 2)
    page.evaluate("sendList('apps',[game('app.live','','Android')]);sendList('roms',library)")
    row('Possible duplicates').click()
    page.evaluate("pad('r','a')")
    expect(sheet).to_contain_text('Card 5/Ribbon.gba')
    assert sheet.locator('p').inner_text().splitlines()[1] == 'Card 5/Ribbon.gba'
    for text in ['Favorites', 'Recent', 'Play later', 'Travel']:
        expect(sheet).to_contain_text(text)
    expect(sheet).not_to_contain_text('Old name')
    page.evaluate("pad('l')")
    expect(sheet).not_to_contain_text('private')
    expect(sheet).not_to_contain_text('Travel')
    page.evaluate("pad('b')")
    expect(sheet.locator('button.current small')).to_have_text('GBA · 5/7')
    # Wrapping from the first copy must skip other consoles and follow its own group.
    page.evaluate("pad('up','up','up','up','a','l')")
    expect(sheet).to_contain_text('Card 6/Ribbon.gba')
    row('Show in library').click()
    expect(sheet).to_be_hidden()
    expect(page.locator('.ld-slot.chosen').first).to_have_attribute('data-id', 'copy6')
    page.evaluate("pad('start')")
    row('Library check').click()
    row('Possible duplicates').click()
    page.evaluate("pad('a');sendList('roms',large)")
    count('Possible duplicates', 0)
    count('Missing from saved lists', 3)
    assert not page.evaluate("commands.filter(x=>['save','launch','scan','room'].includes(x))")
    assert not errors, errors
    page.close()


if __name__ == '__main__':
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        run(browser)
        browser.close()
    print('PASS Library check, duplicate copy identity and live SD / app reconnect')
