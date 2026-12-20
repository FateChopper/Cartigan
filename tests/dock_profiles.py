"""Exercise shared and theme-specific dock silhouettes on both launcher layouts."""
import os
from pathlib import Path
import sys

from playwright.sync_api import expect, sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, has_touch=True, reduced_motion='reduce',
                            viewport=dict(width=920, height=1080))
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.set_default_timeout(5000)
    page.add_init_script("""if (window===top&&!localStorage.getItem('thorbit-r3'))
      localStorage.setItem('thorbit-r3',JSON.stringify({
        theme:'Mint Waves',boot:'Off',motion:false,music:false,tourDone:true,
        ribbonStyle:{tint:'Ink',material:'Pearl'}
      }))""")
    url = 'https://cartigan.test/Dual.html'
    page.route(url, lambda r: r.fulfill(body=Path(sys.argv[1]).read_bytes(), content_type='text/html'))
    page.goto(url)

    def capture(name):
        if len(sys.argv)>2:
            page.locator('#grid').screenshot(path=Path(sys.argv[2])/(name+'.png'))

    def choose(label):
        grid.locator('#sheet button').get_by_text(label, exact=True).first.tap()

    def pad(*keys):
        grid.evaluate("ks=>ks.forEach(k=>receive('input',k))", keys)

    def homescreen(shape, finish):
        expect(bar).to_have_attribute('data-shape', shape)
        expect(bar).to_have_attribute('data-material', finish)
        expect(bar.locator('button')).to_have_count(4)

    def editor():
        pad('start')
        choose('Home ribbon')
        choose('Ribbon style')

    def theme(name):
        pad('start')
        choose('Appearance')
        choose('Theme')
        choose(name)
        pad('b','b')

    grid = page.frame(name='cartigan-preview')
    bar = grid.locator('.home-ribbon')
    sample = grid.locator('.ribbon-sample')
    homescreen('Rail','Pearl')
    editor()
    choose('Shape')
    choose('Save for')
    expect(sample).to_have_attribute('data-shape','Keys')
    pad('b','b','b')
    homescreen('Rail','Pearl')
    editor()
    pad('down','down','down','right','down','right','down','left')
    expect(sample).to_have_attribute('data-shape','Keys')
    expect(sample).to_have_attribute('data-material','Graphite')
    capture('preview')
    choose('Apply')
    pad('b','b')
    homescreen('Keys','Graphite')
    page.reload()
    grid = page.frame(name='cartigan-preview')
    bar = grid.locator('.home-ribbon')
    homescreen('Keys','Graphite')
    capture('keys')
    pad('up','right')
    key = bar.locator('[data-dock-key]')
    expect(key).to_have_count(1)
    assert key.evaluate("""b=>getComputedStyle(b,'::after').content.includes(b.dataset.label)&&
      getComputedStyle(b,'::before').boxShadow.includes('2px')""")
    capture('focus')
    pad('b')
    page.locator('#sim-tv').click()
    legend = grid.locator('.tv-guide')
    expect(legend).to_be_visible()
    assert legend.evaluate("""el=>getComputedStyle(el,'::before').content==='none' &&
      [...el.children].every(s=>getComputedStyle(s,'::after').backgroundColor==='rgb(32, 46, 58)')""")
    capture('tv-keys')
    page.locator('#sim-tv').click()
    theme('Cosmos')
    homescreen('Rail','Pearl')
    editor()
    choose('Shape')
    choose('Shape')
    choose('Apply')
    pad('b','b')
    homescreen('Round','Pearl')
    capture('round')
    def stored():
        return grid.evaluate("JSON.parse(localStorage.getItem('thorbit-r3')).ribbonStyle")
    previous = stored()
    editor()
    choose('Copy style from')
    choose('Mint Waves')
    expect(grid.locator('.ribbon-sample')).to_have_attribute('data-shape','Keys')
    assert stored()==previous
    pad('b','b','b')
    homescreen('Round','Pearl')
    editor()
    choose('Copy style from')
    choose('Mint Waves')
    choose('Apply')
    pad('b','b')
    homescreen('Keys','Graphite')
    assert stored()['byTheme']['Cosmos']==stored()['byTheme']['Mint Waves']
    pad('start')
    choose('Home ribbon')
    choose('Use shared style')
    choose('Restore defaults')
    pad('a')
    assert stored()==previous
    choose('Restore defaults')
    choose('Reset shortcuts')
    assert stored()==previous
    pad('b','b')
    theme('Mint Waves')
    homescreen('Keys','Graphite')
    pad('start')
    choose('Home ribbon')
    choose('Use shared style')
    pad('b','b')
    homescreen('Round','Pearl')
    grid.evaluate("""receive('profile', JSON.stringify({
      theme:'Mint Waves',boot:'Off',music:false,tourDone:true,
      ribbonStyle:{shape:'Keys',byTheme:{'Mint Waves':{shape:'<bad>',material:'unknown'}}}
    }))""")
    homescreen('Keys','Theme')
    pad('start')
    choose('Home ribbon')
    choose('Restore defaults')
    choose('Reset shared style')
    assert 'shape' not in stored() and 'Mint Waves' in stored()['byTheme']
    assert not errors, errors
    browser.close()
    print('PASS theme dock inheritance, cancel, controller preview, reload, TV labels and fallback')
