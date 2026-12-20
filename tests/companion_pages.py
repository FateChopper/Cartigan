"""Verify touch swipes, local preview tools and wake guarding on the companion."""
from pathlib import Path
import os
import sys
from playwright.sync_api import expect, sync_playwright

base = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1]
uri = (base / 'tools/playmat.html').resolve().as_uri()


def check(browser, w, h, dark):
    page = browser.new_page(
        viewport={'width': w, 'height': h}, offline=True, has_touch=True,
        reduced_motion='reduce', timezone_id='America/New_York'
    )
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.set_default_timeout(3000)
    page.clock.install()
    page.goto(uri)
    page.evaluate("""dark => showPlaymat({
        startedAt:Date.now(), title:'Current title', system:'3DS', dark,
        spotlight:true, tools:true, dim:true, labels:true
    })""", dark)
    cdp = page.context.new_cdp_session(page)

    def swipe(right):
        x0, x1 = (.24, .75) if right else (.75, .24)
        for step in range(5):
            page.wait_for_timeout(55)
            action = 'touchStart' if step == 0 else 'touchMove'
            x = w * (x0 + (x1-x0)*step/4)
            cdp.send('Input.dispatchTouchEvent', {
                'type':action, 'touchPoints':[{'x':x,'y':h*.31}]
            })
        cdp.send('Input.dispatchTouchEvent', {'type':'touchEnd', 'touchPoints':[]})
        page.wait_for_timeout(330)

    def active(button):
        expect(page.locator('#dock button[aria-pressed=true]')).to_have_id(button)
        assert page.evaluate("""() => [...document.querySelectorAll('button')].every(button => {
            if (!button.offsetWidth) return true;
            const r=button.getBoundingClientRect();
            return button.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
        })"""), (w,h,button)

    active('now')
    expect(page.locator('#status .battery')).to_contain_text('Preview')
    expect(page.locator('#wall-time')).to_have_text(page.evaluate("""()=>
        new Intl.DateTimeFormat(undefined,{hour:'numeric',minute:'2-digit'}).format(Date.now())
    """))
    swipe(True)
    active('open-apps')
    page.locator('#notepad').tap()
    page.locator('#note').fill('A short session note')
    page.locator('#app-back').tap()
    page.locator('#watch').tap()
    page.locator('#watch-toggle').tap()
    page.clock.fast_forward(1100)
    expect(page.locator('#timer')).to_have_text('0:01')
    page.locator('#watch-reset').tap()
    expect(page.locator('#timer')).to_have_text('0:00')
    swipe(False)
    active('now')
    expect(page.locator('#cart')).to_be_visible()
    swipe(False)
    active('opener')
    page.locator('#manual-open').tap()
    expect(page.locator('#manual-page')).to_have_text('1 / 5')
    expect(page.locator('#manual-prev')).to_be_disabled()
    expect(page.locator('#dock')).to_be_hidden()
    expect(page.locator('#status')).to_be_hidden()
    expect(page.locator('#guide-import')).to_contain_text('Choose PDF')
    for number in range(1, 6):
        expect(page.locator('#manual-page')).to_have_text(f'{number} / 5')
        expect(page.locator('#manual-pages article:visible')).to_have_count(1)
        assert page.evaluate('''() => ['#manual-panel','#manual-pages'].every(s => {
            const item=document.querySelector(s);
            return item.scrollWidth<=item.clientWidth+1 && item.scrollHeight<=item.clientHeight+1;
        })'''), (w,h,number)
        if number < 5:
            page.locator('#manual-next').tap()
    expect(page.locator('#manual-next')).to_be_disabled()
    page.locator('#manual-prev').tap()
    reader = page.locator('#manual-pages')
    zoom = page.locator('#manual-zoom')

    def drag():
        page.mouse.move(.7*w, .5*h)
        page.mouse.down()
        page.mouse.move(.3*w, .4*h, steps=5)
        page.mouse.up()

    # Fit mode turns one page. Zoomed gestures move the paper on both axes.
    swipe(True)
    expect(page.locator('#manual-page')).to_have_text('3 / 5')
    drag()
    expect(page.locator('#manual-page')).to_have_text('4 / 5')
    reader.tap()
    page.wait_for_timeout(45)
    reader.tap()
    expect(zoom).to_have_accessible_name('Fit page')
    offsets = 'el => [el.scrollLeft,el.scrollTop]'
    x, y = reader.evaluate(offsets)
    assert x > 0 and y > 0
    swipe(True)
    assert reader.evaluate(offsets)[0] < x
    drag()
    new_x, new_y = reader.evaluate(offsets)
    assert new_x > 0 and new_y > y
    expect(page.locator('#manual-page')).to_have_text('4 / 5')
    reader.dblclick()
    expect(zoom).to_have_accessible_name('Zoom to 2×')
    assert reader.evaluate(offsets) == [0, 0]
    reader.focus()
    page.keyboard.press('Enter')
    expect(zoom).to_have_accessible_name('Fit page')
    page.keyboard.press('ArrowRight')
    assert reader.evaluate(offsets)[0] > x
    page.keyboard.press('PageDown')
    expect(page.locator('#manual-page')).to_have_text('5 / 5')
    assert reader.evaluate(offsets) == [0, 0]
    page.keyboard.press('PageUp')
    zoom.tap()
    expect(zoom).to_have_accessible_name('Zoom to 2×')
    expect(page.locator('#manual-page')).to_have_text('4 / 5')
    page.clock.fast_forward(5200)
    expect(page.locator('#veil')).to_have_class('dimmed')
    page.locator('#veil').tap()
    expect(page.locator('#manual-page')).to_have_text('4 / 5')
    page.locator('#manual-back').tap()
    active('opener')
    page.locator('#manual-open').tap()
    expect(page.locator('#manual-page')).to_have_text('4 / 5')
    page.locator('#manual-back').tap()
    page.locator('#now').tap()
    page.locator('#open-apps').tap()
    page.locator('#notepad').tap()
    expect(page.locator('#note')).to_have_value('A short session note')
    page.clock.fast_forward(5200)
    expect(page.locator('#veil')).to_have_class('dimmed')
    page.locator('#veil').tap()
    active('now')
    expect(page.locator('#apps')).to_be_hidden()
    expect(page.locator('#tools')).to_be_hidden()
    page.reload()
    page.evaluate("""()=>showPlaymat({
        startedAt:Date.now(), title:'Running title', system:'Android',
        spotlight:true, tools:false, dim:false, labels:true
    })""")
    expect(page.locator('#dock')).to_be_hidden()
    expect(page.locator('#status strong')).to_have_text('Now running')
    swipe(False)
    expect(page.locator('#tools')).to_be_hidden()
    assert not errors, errors
    page.close()
    print('PASS', w, h, 'local time, Apps, Quick, manual navigation and layout, swipes, wake and hidden controls')


if __name__ == '__main__':
    with sync_playwright() as api:
        browser = api.chromium.launch(executable_path=os.getenv('CHROME'))
        for w, h, dark in [(320,279,False),(480,418,True),(672,378,False)]:
            check(browser,w,h,dark)
        browser.close()
