"""Exercise actual Cartigan DSP menus, key routing and the Android bridge boundary."""
from pathlib import Path
import os
import json
import sys

from playwright.sync_api import expect, sync_playwright

root = Path(sys.argv[1] if len(sys.argv)>1 else Path(__file__).resolve().parents[1]).resolve()
index = (root/'app/src/main/assets/index.html').as_uri()


def exercise(browser, native):
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=412, height=360))
    page.set_default_timeout(3500)
    errors = []
    page.on('pageerror', lambda exc: errors.append(str(exc)))
    page.add_init_script("""window.calls = [];
        window.profile = JSON.stringify({boot:'Off',tourDone:true,music:false,motion:false});
        localStorage.setItem('thorbit-r3',profile);
    """)
    if native:
        page.add_init_script("""window.Thor = {buzz(){}, send(name, payload){
            if(name==='audioDsp') calls.push(JSON.parse(payload));
        }}""")
    page.goto(index)
    if native:
        page.evaluate("receive('profile',profile)")
    page.locator('.ld-folder.chosen').first.wait_for()

    def row(text):
        return page.locator('#sheet button').filter(has=page.get_by_text(text, exact=True)).first

    def selected(text):
        expect(row(text)).to_be_focused(timeout=1200)

    def key(action):
        if native:
            page.evaluate("key=>receive('input',key)",action)
        else:
            page.keyboard.press(dict(a='Enter', b='Escape', down='ArrowDown', start='s')[action])

    def verify(preset):
        assert page.evaluate("Sound.getDSP()")==preset

    def receive(**changes):
        page.evaluate("payload=>receive('audioDsp',payload)",json.dumps({**state,**changes}))

    profiles = dict(speaker='speaker',wired='off',bluetooth='off',usb='off',hdmi='off')
    state = dict(enabled=False,route='speaker',status='off',active=0,profiles=profiles)
    key('start')
    row('Sound & haptics').click()
    expect(row('Audio DSP')).to_contain_text('Off')
    row('Audio DSP').click()
    selected('Use audio DSP')
    verify('off')
    expect(row('Compare mixes')).to_have_count(0)
    if native:
        assert page.evaluate("calls")==[{}]
        receive()
        expect(row('Preview output')).to_have_count(0)
    key('a')
    if native:
        assert page.evaluate("calls.at(-1)")==dict(enabled=True)
        verify('off')  # Real processing starts after Android confirms the change.
        # A slow DSP reply must not let an unrelated profile write undo opt-in.
        row('USB audio').click()
        row('Clarity').click()
        assert page.evaluate("calls.at(-1)")==dict(usb='clarity')
        row('USB audio').click()
        row('Bypass').click()
        assert page.evaluate("calls.at(-1)")==dict(usb='off')
        row('Use audio DSP').focus()
        state.update(enabled=True,status='waiting')
        receive()
        expect(page.locator('#sheet p')).to_contain_text('Restart playback')
    verify('speaker')
    selected('Use audio DSP')
    key('down')
    key('down')
    selected('Wired headphones')
    key('a')
    expect(row('Thor speakers')).to_have_count(0)
    selected('Bypass')
    key('down')
    key('down')
    selected('Warm')
    if native:
        # A session starting in the background should not override a pending D-pad choice.
        state.update(active=1,status='active')
        receive()
        selected('Warm')
    key('a')
    profiles.update(wired='warm')
    if native:
        assert page.evaluate("calls.at(-1)")==dict(wired='warm')
        receive()
        expect(page.locator('#sheet p')).to_contain_text('1 connected session')
    selected('Wired headphones')
    expect(row('Wired headphones')).to_contain_text('Warm')
    verify('speaker')
    expect(row('TV / HDMI')).to_contain_text('Bypass')
    row('TV / HDMI').click()
    expect(row('Thor speakers')).to_have_count(0)
    row('Game detail').click()
    profiles.update(hdmi='detail')
    if native:
        assert page.evaluate("calls.at(-1)")==dict(hdmi='detail')
        receive()
    verify('speaker')
    selected('TV / HDMI')
    for route, preset in [('wired','warm'),('bluetooth','off'),('usb','off'),('hdmi','detail'),('speaker','speaker')]:
        if native:
            receive(route=route,active=0,status='bypass' if preset=='off' else 'waiting')
            selected('TV / HDMI')
        else:
            row('Preview output').click()
            selected('Preview output')
        verify(preset)
    if native:
        for invalid in [dict(route='tv'),dict(profiles={**profiles,'usb':'speaker'}),
                        dict(enabled='yes'),dict(status='unknown'),dict(active=-1)]:
            receive(**{'route':'wired',**invalid})
            verify('speaker')
        receive(route='other', active=0, status='bypass')
        verify('off')
        expect(page.locator('#sheet p')).to_contain_text('Other output')
        receive(route='wired', active=0, status='unavailable')
        verify('warm')
        expect(page.locator('#sheet p')).to_contain_text('Cartigan only')
    before = page.evaluate('calls.length')
    row('Compare mixes').click()
    for name, preset in [('Bass focus','bass'), ('Game detail','detail'), ('Soft highs','soft'), ('Arcade','arcade')]:
        row(name).click()
        verify(preset)
        expect(row('Save to output')).to_contain_text(name)
    assert page.evaluate('calls.length') == before, 'An audition must never reach other players'
    key('b')
    selected('Compare mixes')
    verify('warm' if native else 'speaker')
    row('Compare mixes').click()
    row('Bass focus').click()
    if native:
        # An identical state refresh preserves the preview. A changed route cancels it.
        receive(route='wired',active=0,status='unavailable')
        verify('bass')
        # A concurrent player opening or closing must not change the audition.
        receive(route='wired',active=2,status='active')
        verify('bass')
        expect(row('Save to output')).to_contain_text('Bass focus')
        receive(route='wired',active=0,status='waiting')
        verify('bass')
        before=page.evaluate("calls.length")
        old_save=row('Save to output').element_handle()
        old_choice=row('Clarity').element_handle()
        receive(route='hdmi',active=1,status='active')
        selected('Compare mixes')
        verify('detail')
        old_save.evaluate("b=>b.click()")
        old_choice.evaluate("b=>b.click()")
        assert page.evaluate("calls.length")==before
        verify('detail')
        row('Compare mixes').click()
        row('Clarity').click()
        verify('clarity')
        receive(route='usb',active=0,status='bypass')
        selected('Compare mixes')
        verify('off')
        row('Compare mixes').click()
        row('Bass focus').click()
    row('Save to output').click()
    if native:
        assert page.evaluate('calls.at(-1)') == dict(usb='bass')
        verify('off')
        profiles.update(usb='bass')
        receive(route='usb',active=0,status='waiting')
    verify('bass')
    row('Use audio DSP').click()
    if native:
        assert page.evaluate("calls.at(-1)")==dict(enabled=False)
        receive(enabled=False,status='off',active=0)
    verify('off')
    key('b')
    selected('Audio DSP')
    key('b')
    selected('Sound & haptics')
    assert not errors, errors
    page.close()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    for mode in [False,True]:
        exercise(browser,mode)
        print('PASS', 'Android bridge double' if mode else 'Browser preview', 'DSP opt-in, profiles, bypass and controls')
    browser.close()
