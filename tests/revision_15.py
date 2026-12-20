"""Offline, simulated action receipt. Does not exercise Android key dispatch."""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
single=Path(sys.argv[1]).resolve().as_uri()+'#setup'

def open_lab(page):
    page.evaluate("act('settings')")
    page.get_by_text("Controller lab",exact=True).click()
    lab=page.locator('section.thor-lab')
    expect(lab).to_be_visible()
    expect(lab.locator('.tl-count')).to_have_text('0/15 checked')
    return lab

def dimensions(lab):
    assert lab.evaluate("""s=>s.scrollWidth<=s.clientWidth+1 && s.scrollHeight<=s.clientHeight+1 &&
      Array.from(s.querySelectorAll('button')).every(b=>b.clientWidth>=b.scrollWidth-1)""")

with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ['CHROME'])
    errors=[]
    def load(url,w,h):
        p=b.new_page(offline=True,reduced_motion='reduce',viewport={'width':w,'height':h})
        p.set_default_timeout(3800)
        p.on('pageerror',lambda e:errors.append(str(e)))
        p.goto(url)
        return p
    p=load(single,1240,1080)
    p.get_by_text('Skip setup',exact=True).click()
    lab=open_lab(p)
    expect(lab.locator('.tl-state')).to_have_text('Preview')
    press=p.keyboard.press
    press('ArrowUp');press('ArrowUp')
    expect(lab.locator('.tl-count')).to_have_text('1/15 checked')
    expect(lab.locator('.tl-tally')).to_have_text('2 inputs')
    for i,k in enumerate(('ArrowLeft','ArrowDown','ArrowRight','Enter','x','y','q','e','[',']','c','v','/','s'),2):
        press(k)
        expect(lab.locator('.tl-chip.tl-seen')).to_have_count(i)
        expect(lab.locator('svg g.tl-hot')).to_have_count(1)
    expect(lab.locator('.tl-state')).to_have_text('Paused')
    expect(lab.locator('.tl-key')).to_have_text('Start')
    expect(lab.locator('.tl-score')).to_have_text('15/15')
    press('ArrowRight');press('Enter')
    expect(lab.locator('.tl-score')).to_have_text('0/15')
    expect(lab.locator('.tl-chip.tl-seen')).to_have_count(0)
    press('s');press('x')
    expect(lab.locator('.tl-count')).to_have_text('1/15 checked')
    lab.get_by_role('button',name='Pause listening').click()
    press('x')
    expect(lab.locator('.tl-tally')).to_have_text('1 input')
    lab.get_by_role('button',name='Resume listening').click()
    p.evaluate("receive('input','select')")
    expect(lab.locator('[data-pad=select]')).to_have_class('tl-seen tl-hot')
    for w,h in [(1240,1080),(1920,1080),(540,405),(480,300),(390,844),(320,568),(320,240)]:
        p.set_viewport_size({'width':w,'height':h})
        dimensions(lab)
    press('Escape')
    expect(lab).to_have_count(0)
    expect(p.locator('#sheet button.current span').first).to_have_text('Controller lab')
    press('Enter')
    expect(lab.locator('.tl-count')).to_have_text('0/15 checked')
    lab.get_by_role('button',name='Test AYN button').click()
    expect(p.locator('#sheet h2')).to_have_text('Test AYN button')
    press('m')
    expect(p.get_by_text('Simulated input only',exact=True)).to_be_visible()
    p.evaluate("receive('input','b')")
    lab=open_lab(p)
    lab.get_by_role('button',name='Displays & controls').click()
    expect(p.locator('#sheet h2')).to_have_text('Displays & controls')
    expect(p.locator('#sheet button.current span').first).to_have_text('Map buttons')
    lab=open_lab(p)
    press('m')
    expect(p.locator('#sheet')).to_be_hidden()
    press('m')
    expect(p.locator('.cq')).to_be_visible()
    p.close()
    print('PASS 15 mapped actions, repeats, pause, reset, Back, 7 sizes, AYN probe, settings and Quick')
    if len(sys.argv)>2:
        p=load(Path(sys.argv[2]).resolve().as_uri()+'#setup',864,1080)
        g=p.frame(name='cartigan-preview')
        g.get_by_text('Skip setup',exact=True).click()
        for swap in (False,True):
            if swap:p.locator('#swap').click()
            lab=open_lab(g)
            for k in ('l3','select','x','a'):
                p.locator('[data-key="'+k+'"]').first.click()
            expect(lab.locator('.tl-count')).to_have_text('4/15 checked')
            dimensions(lab)
            p.locator('#sim-ayn').click()
            expect(g.locator('#sheet')).to_be_hidden()
            p.locator('#sim-ayn').click()
            expect(g.locator('.cq')).to_be_visible()
            assert p.locator('#grid').bounding_box()['y']<p.locator('#stage').bounding_box()['y']
            p.locator('[data-key="b"]').first.click()
            expect(g.locator('#sheet')).to_be_hidden()
        print('PASS paired controls and upper Quick in both orientations')
    assert not errors,errors
    b.close()
