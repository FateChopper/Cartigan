"""Offline Chromium regression for the actual settings and paired Quick menus.

All Android operations are captured by a recording bridge. No device is contacted.
"""
import json
import os
import re
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

index = Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html'
bridge = """window.calls=[];
window.Thor={buzz(){},send(command,text){
  const payload=JSON.parse(text);
  calls.push([command,payload]);
  if(command==='quickSurface' && payload.open)receive('quickReady',payload.ticket);
}};"""


def exercise(page):
    page.add_init_script(bridge)
    page.goto(index.as_uri())
    sheet = page.locator('#sheet')

    def emit(name, value):
        data = value if isinstance(value, str) else json.dumps(value)
        page.evaluate('msg=>receive(...msg)', [name, data])

    def key(*actions):
        for action in actions:
            emit('input', action)

    def row(label):
        return sheet.locator('button').filter(has=page.get_by_text(label, exact=True)).first

    def focus(label):
        expect(row(label)).to_be_focused(timeout=1200)
        assert row(label).evaluate("""button=>{
          const r=button.getBoundingClientRect();
          return button.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
        }"""), label

    def commands(name):
        return page.evaluate("k=>calls.filter(([c])=>c===k).map(([,p])=>p)", name)

    def sent(*wanted):
        values = [p['value'] for p in commands('sleep') if p['value']!='status']
        assert values==list(wanted), values

    def state(**changes):
        live.update(changes)
        emit('sleepState', live)

    live = dict(enabled=False, connected=False, pauseMedia=False, seconds=0)
    profile = dict(boot='Off', music=False, sfx=False, motion=False, tourDone=True)
    emit('profile', profile)
    emit('dual', 'true')
    key('start')
    row('Sleep & standby').tap()
    focus('Sleep controls')
    assert commands('sleep')==[{'value':'status'}]
    state()
    for hidden in ['Sleep now','Device timer','Android Accessibility']:
        expect(row(hidden)).to_have_count(0)
    key('b')
    focus('Sleep & standby')
    key('b','quick','r','down','down')
    focus('System controls')
    key('a')
    focus('Sleep & standby')
    key('a')
    sent()
    key('a')
    sent('on')
    state(enabled=True)
    expect(row('Sleep now')).to_have_count(0)
    key('down','a')
    sent('on','settings')
    state(connected=True)
    focus('Sleep controls')
    key('down','a')
    focus('Keep playing')
    key('a')
    focus('Sleep now')
    sent('on','settings')
    key('a','down')
    focus('Lock screen')
    key('a')
    sent('on','settings','now')
    focus('Sleep now')
    key('down','a')
    focus('30 minutes')
    key('b')
    sent('on','settings','now')
    key('a','up','up','a')
    sent('on','settings','now','5')
    state(seconds=300)
    focus('Device timer')
    clock = row('Cancel timer').locator('small')
    expect(clock).to_have_text('5:00')
    expect(clock).to_have_text(re.compile('4:5[89]'),timeout=2800)
    key('down')
    focus('Cancel timer')
    key('a')
    sent('on','settings','now','5','cancel')
    state(seconds=0,result='cancelled')
    expect(row('Cancel timer')).to_have_count(0)
    expect(sheet.locator('p')).to_contain_text('Timer cancelled')
    pause = 'Pause media on screen off'
    row(pause).tap()
    state(pauseMedia=True, standbySeconds=7200, batteryDrop=3)
    focus(pause)
    expect(sheet.locator('p')).to_contain_text('2h 0m')
    key('a')
    state(pauseMedia=False)
    row('Standby report').tap()
    focus('Start report')
    key('a')
    assert commands('sleep')[-1]=={'value':'startReport'}
    state(reporting=True,cycles=[])
    expect(sheet.locator('p')).to_contain_text('Waiting for screen off')
    samples=[dict(ms=3600000,suspended=2700000,before=88,after=85),
             dict(ms=500,suspended=0,before=None,after=75)]
    state(cycles=samples)
    focus('Latest · 1h 0m')
    key('a')
    expect(sheet.locator('p')).to_contain_text('45m 0s · 75%')
    key('a')
    expect(sheet.locator('p')).to_contain_text('Android uptime')
    key('b','b','down','a')
    expect(sheet.locator('p')).to_contain_text('Unavailable')
    key('b','down','a')
    focus('Keep measuring')
    key('a')
    focus('Stop report')
    assert commands('sleep')[-1]=={'value':'startReport'}
    key('a','down','a')
    assert commands('sleep')[-1]=={'value':'stopReport'}
    state(reporting=False,cycles=[])
    focus('Start report')
    expect(sheet.locator('button')).to_have_count(2)
    key('b')
    focus('Standby report')
    row('Sleep controls').tap()
    state(enabled=False)
    expect(row('Sleep now')).to_have_count(0)
    key('b')
    focus('Sleep & standby')
    key('down','down','down')
    focus('Joystick lighting')
    key('a')
    follow = 'Follow top screen'
    focus(follow)
    assert not any(call['on'] for call in commands('lights'))
    key('down','down','down')
    focus('Preview left and right')
    key('a')
    assert commands('lights')[-1]==dict(region='Accents', on=False, level=40, single=False, eco=False, check=True)
    emit('palette','#ff0033,broken')
    expect(page.locator('#toast div')).to_have_count(0)
    emit('palette','#ff0033,#aa9933')
    expect(page.locator('#toast')).to_contain_text('Preview only')
    expect(page.locator('#toast div')).to_be_visible()
    key('up','a')
    focus('Color mode')
    expect(row('Color mode')).to_contain_text('One color')
    key('up','a')
    focus('Brightness')
    expect(row('Brightness')).to_contain_text('50%')
    assert not any(call['on'] for call in commands('lights'))
    key('up','a')
    emit('lightStatus','Preview only · AYN Thor required')
    focus(follow)
    expect(sheet.locator('p')).to_contain_text('AYN Thor required')
    assert commands('lights')[-1]==dict(region='Accents', on=True, level=50, single=True, eco=False, check=True)
    key('a','b')
    focus('Joystick lighting')
    key('b')
    focus('System controls')
    key('b')
    saved = commands('save')[-1]
    assert not saved['lights'] and saved['lightLevel']==50 and saved['lightSingle']
    assert not {'pauseMedia','sleep','sleepState','volumeScope','reporting','cycles'} & saved.keys()
    emit('profile',saved)
    assert commands('lights')[-1]==dict(region='Accents', on=False, level=50, single=True, eco=False, check=False)
    key('start')
    row('Displays & controls').tap()
    row('Joystick lighting').tap()
    focus(follow)
    expect(row('Color mode')).to_contain_text('One color')
    expect(row('Brightness')).to_contain_text('50%')
    key('b')
    focus('Joystick lighting')
    row('Joystick lighting').tap()
    for value in ['Artwork','Edges','Scene','Accents']:
        row('Color source').tap()
        expect(row('Color source')).to_contain_text(value)
        assert commands('lights')[-1]['region']==value and not commands('lights')[-1]['on']
        assert commands('save')[-1]['lightRegion']==value
    key('b','b','b')
    # Imported values may sit between the menu's brightness steps.
    emit('profile',{**saved, 'lightLevel':95})
    key('start')
    row('Displays & controls').tap()
    row('Joystick lighting').tap()
    key('down')
    for level in (100,10):
        key('a')
        focus('Brightness')
        assert commands('lights')[-1]['level']==level, commands('lights')[-1]
        assert commands('save')[-1]['lightLevel']==level
    sent('on','settings','now','5','cancel','pauseOn','pauseOff','startReport','stopReport','off')
    for separate in ['aynSetup','aynRestore','volumeScope','settings','launch']:
        assert not commands(separate), separate


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport=dict(width=440,height=384))
    page.set_default_timeout(3000)
    errors = []
    page.on('pageerror',lambda e:errors.append(str(e)))
    exercise(page)
    assert not errors, errors
    browser.close()
print('PASS sleep consent, lock confirmation, countdown, cancellation, report consent, Quick focus and LED preferences')
