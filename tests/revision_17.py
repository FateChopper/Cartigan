"""Check immediate persistence, optional saved themes, safe previews and both displays."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import os,sys

def workshop(browser,url,dual):
 page=browser.new_page(viewport={'width':930 if dual else 640,'height':1080 if dual else 510},
                       offline=True,reduced_motion='reduce')
 page.set_default_timeout(3800)
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.goto(Path(url).resolve().as_uri()+'#setup')
 def grid():return page.frame(name='cartigan-preview') if dual else page.main_frame
 def click(label):
  grid().locator('#sheet button').get_by_text(label,exact=True).first.click()
 def current():return grid().evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")
 def count():return len(current()['workshopSets']['items'])
 def enter(value):
  field=grid().locator('.tk-board input')
  field.fill(value);field.press('Enter')
 def openWorkshop():
  grid().get_by_role('button',name='Settings',exact=True).click()
  click('Change theme')
  grid().locator('.tw-editor').wait_for()
  assert grid().locator('.tw-editor button').first.locator('span').inner_text()=='Theme'
  assert grid().locator('.tw-editor').get_by_text('Save as',exact=True).count()==0
  assert grid().locator('.tw-editor').get_by_text('Mix a preset',exact=True).count()==0
 def theme(name):
  for frame in ([grid(),page.frame(name='cartigan-stage')] if dual else [grid()]):
   expect(frame.locator('html')).to_have_attribute('data-theme',name)
 def capture(title):
  if os.getenv('WORKSHOP_SCREEN'):page.screenshot(path=str(Path(os.environ['WORKSHOP_SCREEN'])/(title+str(int(dual))+'.jpg')))
 grid().get_by_text('Skip setup',exact=True).click()
 initial=current()['theme']
 openWorkshop();capture('start')
 click('Theme');click('Back');theme(initial)
 click('Theme');click('Dusk Harbor')
 theme('Dusk Harbor');assert current()['theme']=='Dusk Harbor'
 assert not current()['workshopSets']
 click('Back');click('Back');page.reload()
 theme('Dusk Harbor')
 openWorkshop()
 click('Theme');click(initial)
 click('Saved themes');click('Keep a copy');enter('Home mix')
 assert count()==1
 click('Back')
 click('Theme');click('Dusk Harbor')
 click('Soundtrack');click('Amber Hours')
 click('Cartridge shell');click('Glass')
 click('Launch sequence');click('Warp')
 click('Accent color');enter('#DF7C48')
 data=current()
 assert data['shell']=='Glass' and data['track']=='Amber Hours' and data['accent']=='#DF7C48' and data['style']=='Warp'
 assert data['workshopSets']['items'][0]['kit']['theme']==initial
 click('Saved themes');click('Keep a copy');enter('Evening')
 assert count()==2
 click('Home mix');click('Apply preset')
 theme(initial)
 capture('list')
 click('Evening');theme('Dusk Harbor')
 capture('preview')
 assert current()['theme']==initial
 click('Back');theme(initial)
 click('Evening');click('Apply preset');theme('Dusk Harbor')
 data=current()
 assert data['shell']=='Glass' and data['track']=='Amber Hours' and data['accent']=='#DF7C48' and data['style']=='Warp'
 click('Undo apply');theme(initial)
 click('Evening');click('Replace with current');click('Cancel')
 assert current()['workshopSets']['items'][1]['kit']['theme']=='Dusk Harbor'
 click('Replace with current');click('Replace preset')
 assert current()['workshopSets']['items'][1]['kit']['theme']==initial
 click('Undo replace')
 click('Evening');click('Rename');enter('Sunset')
 click('Sunset');click('Remove preset');click('Cancel')
 assert count()==2
 click('Remove preset');click('Remove preset');assert count()==1
 click('Undo remove');assert count()==2
 page.reload()
 openWorkshop();click('Saved themes')
 click('Sunset');theme('Dusk Harbor')
 grid().locator('#sheet button.current').press('Escape')
 theme(initial)
 if not dual:
  page.set_viewport_size({'width':320,'height':240})
  capture('small')
  assert grid().locator('.tw-library').evaluate('x=>x.scrollWidth<=x.clientWidth+1')
  click('Keep a copy');enter('sunset');click('Cancel')
  assert count()==2
  raw=current()
  clean=raw['workshopSets']['items'][1]['kit']
  raw['workshopSets']['items']=[None,'bad',{'name':'Bad','kit':dict(clean,accent='url(x)')},
    {'name':'Invalid','kit':dict(clean,theme='not found')},{'name':'Wrong','kit':dict(clean,dim=-3)},
    {'name':'<img src=x>','kit':dict(clean,wallpaper='Custom',url='invalid',wallStamp='fake')},
    {'name':'<IMG SRC=X>','kit':clean}]
  grid().evaluate("v=>localStorage.setItem('thorbit-r3',JSON.stringify(v))",raw)
  page.reload();openWorkshop();click('Saved themes')
  assert grid().locator('.tw-saved').count()==1
  assert grid().locator('.tw-saved img').count()==0
  click('<img src=x>');click('Apply with auto wallpaper')
  assert current()['wallpaper']=='Auto' and current()['theme']=='Dusk Harbor'
  click('Keep a copy');enter('Clean')
  assert count()==2 and 'url' not in current()['workshopSets']['items'][0]['kit']
 assert not errors,errors
 print('Change theme', 'dual' if dual else 'single','passed',flush=True)
 page.close()

with sync_playwright() as p:
 browser=p.chromium.launch(executable_path=os.getenv('CHROME'))
 for i,url in enumerate(sys.argv[1:3]):workshop(browser,url,i==1)
 browser.close()
