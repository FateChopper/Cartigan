"""Exercise combined smart shelves on a real offline build."""
import os
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright, expect

games=[dict(id=str(i),uri='demo:'+str(i),title=title,system=system,hasArt=art)
       for i,(title,system,art) in enumerate([
           ('Sky Runner','GBA',True),('Sky Tower','3DS',True),('Ocean','GBA',True),
           ('Sky Track','PS2',True),('Sky Bridge','GBA',False),('Sky Dance','GBA',True)])]
profile=dict(boot='Off',tourDone=True,music=False,sfx=False,
    favorites=['0','1','2','3','4'],plays={'1':2},rules=['Sky'],
    collections={'set:mine':dict(name='Personal',ids=['0','1'])},
    shelfSpecs={'shelf:bad':{'name':'Bad','systems':'GBA'},'shelf:2':None,
                'all':{'name':'Hijack'},'shelf:3':{'name':'Drop','played':[]}})
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ['CHROME'])
    for dual,path in enumerate(sys.argv[1:3]):
        page=browser.new_page(offline=True,viewport={'width':890,'height':1110} if dual else {'width':320,'height':240},
                              reduced_motion='reduce')
        page.set_default_timeout(4300)
        errors=[]
        page.on('pageerror',lambda err:errors.append(str(err)))
        page.add_init_script("if(top===window)localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off'}))")
        page.goto(Path(path).resolve().as_uri())
        grid=page.frame(name='cartigan-preview') if dual else page.main_frame

        def key(k):grid.evaluate("k=>receive('input',k)",k)
        def pick(name):grid.locator('#sheet button').get_by_text(name,exact=True).first.click()
        def field(name,text):
            pick(name)
            inp=grid.locator('#sheet input')
            inp.fill(text)
            inp.press('Enter')
        def library(data):grid.evaluate("games=>receive('roms',JSON.stringify(games))",data)
        def saved():return grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")
        def count(n):expect(grid.locator('.sh13-details [role=status]')).to_contain_text(str(n)+' title')
        def start():
            key('start')
            pick('Smart shelves')
        library(games)
        grid.evaluate("profile=>receive('profile',JSON.stringify(profile))",dict(profile,theme='Dusk Harbor' if dual else 'Mint Waves'))
        start()
        assert not grid.locator('.sh13-existing').count()
        pick('New shelf')
        count(6)
        field('Shelf name','Sky picks')
        pick('Systems')
        pick('GBA')
        pick('3DS')
        count(5)
        pick('Done')
        key('down')
        key('a')
        count(4)
        key('down')
        key('left')
        count(3)
        key('down')
        key('a')
        count(2)
        field('Contains','sKy')
        count(1)
        pick('Pin to front')
        expect(grid.locator('.sh13-details')).to_contain_text('Pinned')
        pick('Save shelf')
        state=saved()
        shelf,=state['shelfSpecs']
        assert shelf.startswith('shelf:') and state['front'][0]==shelf
        chosen=grid.locator('.ld-folder.chosen')
        expect(chosen).to_have_attribute('data-id',shelf)
        key('a')
        expect(grid.locator('.ld-slot.chosen')).to_have_attribute('data-id','0')
        key('x')
        expect(grid.locator('.ld-slot')).to_have_count(0)
        key('b')
        start()
        pick('Sky picks')
        count(0)
        field('Shelf name','<Sky & sea>')
        pick('Favorites')
        count(2)
        pick('Save shelf')
        assert list(saved()['shelfSpecs'])==[shelf]
        expect(chosen).to_have_attribute('data-id',shelf)
        expect(chosen).to_contain_text('<Sky & sea>')
        library(games[:-1])
        key('a')
        expect(grid.locator('.ld-slot')).to_have_count(1)
        key('b')
        start()
        pick('<Sky & sea>')
        count(1)
        pick('Delete shelf')
        key('b')
        count(1)
        pick('Delete shelf')
        pick('Delete shelf only')
        state=saved()
        assert not state['shelfSpecs'] and shelf not in state['front']
        assert state['rules']==profile['rules'] and state['collections']==profile['collections']
        key('b')
        expect(grid.locator('#sheet h2')).to_have_text('Settings')
        assert not errors,errors
        print('Smart shelves passed',Path(path).name,flush=True)
        page.close()
    browser.close()
