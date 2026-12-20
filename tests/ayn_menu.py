"""AYN setup, restore and capture feedback with a mock Android bridge and the browser preview."""
from pathlib import Path
import os

from playwright.sync_api import expect, sync_playwright


INDEX = (Path(__file__).resolve().parents[1] / 'app/src/main/assets/index.html').as_uri()


def check(browser, native):
    page = browser.new_page(offline=True, viewport=dict(width=640, height=360), reduced_motion='reduce')
    page.set_default_timeout(3200)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""window.calls = [];
        window.profile = JSON.stringify({boot:'Off', tourDone:true, music:false, motion:false});
        localStorage.setItem('thorbit-r3', profile);
    """)
    if native:
        page.add_init_script("""window.Thor = {
          send(name, data) { calls.push([name, JSON.parse(data)]); },
          buzz() {}
        };""")
    page.goto(INDEX)

    def emit(event, data):
        page.evaluate('([name, value]) => receive(name, value)', [event, data])

    def row(label):
        return page.locator('#sheet button').get_by_text(label, exact=True).first

    def calls():
        return page.evaluate("""calls.filter(([name]) =>
          ['aynSetup','aynRestore','learn','testKey','cancelTestKey'].includes(name))""")

    if native:
        page.evaluate("receive('profile',profile)")
    page.locator('.ld-folder.chosen').first.wait_for()
    emit('input', 'start')
    page.locator('.settings-header nav').get_by_text('Device',exact=True).click()
    row('Displays & controls').click()
    buttons = page.locator('#sheet button')
    setup, probe = buttons.nth(4), buttons.nth(5)
    heading = page.locator('#sheet h2').first
    expect(probe.locator('span').first).to_have_text('Test AYN button')
    assert calls() == []

    if native:
        expect(setup.locator('span').first).to_have_text('AYN button')
        emit('aynState', 'off')
        inactive = setup.inner_text()
        setup.click()
        expect(heading).to_have_text('AYN button')
        expect(row('Restore stock button')).to_have_count(0)
        row('Android Accessibility').click()
        assert [name for name, _ in calls()] == ['aynSetup']
        emit('input', 'unknown')
        emit('aynState', 'invalid')
        expect(row('Restore stock button')).to_have_count(0)
        emit('pause', '')
        emit('resume', '')
        emit('aynState', 'on')
        expect(row('Restore stock button')).to_be_visible()
        emit('input', 'b')
        expect(setup).to_be_focused()
        expect(setup).to_contain_text('Connected')
        setup.click()
        row('Restore stock button').click()
        assert [name for name, _ in calls()] == ['aynSetup', 'aynRestore']
        emit('aynState', 'off')
        expect(row('Restore stock button')).to_have_count(0)
        emit('input', 'b')
        expect(setup).to_be_focused()
        assert setup.inner_text() == inactive

        emit('aynState', 'on')
        expect(setup).to_contain_text('Connected')
        emit('aynState', 'invalid')
        expect(setup).to_contain_text('Connected')
        probe.click()
        emit('input', 'unknown')
        emit('keyTest', '__proto__')
        expect(heading).to_have_text('Test AYN button')
        emit('keyTest', 'filtered')
        expect(probe).to_be_focused()
        expect(probe).to_contain_text('Cartigan captured AYN')
        emit('keyTest', 'timeout')
        expect(probe).to_contain_text('Cartigan captured AYN')
        assert [name for name, _ in calls()] == ['aynSetup', 'aynRestore', 'testKey']
        setup.click()
        row('Assign a spare button').click()
        assert calls()[-1] == ['learn', {'value': 'quick'}]
    else:
        emit('aynState', 'on')
        expect(setup.locator('span').first).to_have_text('Assign AYN / shortcut button')
        setup.click()
        expect(page.locator('#toast')).to_contain_text('Available in the Android build')
        expect(row('Android Accessibility')).to_have_count(0)
        expect(row('Restore stock button')).to_have_count(0)
        probe.click()
        emit('keyTest', 'filtered')
        expect(heading).to_have_text('Test AYN button')
        emit('input', 'quick')
        expect(probe).to_be_focused()
        expect(probe).to_contain_text('Simulated input only')
        assert 'Cartigan captured AYN' not in page.locator('#sheet').inner_text()
        assert calls() == []
    assert not errors, errors
    print('PASS', 'Mock Android AYN setup and restore' if native else 'Browser preview stays simulated')
    page.close()


if __name__ == '__main__':
    with sync_playwright() as pw:
        chromium = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
        for native in (False, True):
            check(chromium, native)
        chromium.close()
