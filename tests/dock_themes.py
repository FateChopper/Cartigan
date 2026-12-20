"""Check the Home shortcuts, live sample and TV legend. Supply Dual.html."""
import os
import sys
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

CHECK = """bar => {
  const ctx = document.createElement('canvas').getContext('2d',{willReadFrequently:true});
  function luminance(css) {
    ctx.fillStyle = css;
    ctx.fillRect(0,0,1,1);
    const [r,g,b] = [...ctx.getImageData(0,0,1,1).data].map(v => {
      v /= 255;
      return v <= .04045 ? v / 12.92 : ((v+.055)/1.055)**2.4;
    });
    return .2126*r+.7152*g+.0722*b+.05;
  }
  const color = getComputedStyle(bar,'::before').backgroundColor;
  const bg = luminance(color);
  const contrast = [...bar.querySelectorAll('svg')].map(svg => {
    const fg = luminance(getComputedStyle(svg).color);
    return Math.max(fg/bg,bg/fg);
  });
  const reachable = [...bar.children].filter(key => {
    const a = key.getBoundingClientRect();
    return key.contains(document.elementFromPoint(a.x+a.width/2,a.y+a.height/2));
  });
  return [color, Math.min(...contrast), reachable.length];
}"""


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, viewport=dict(width=1366,height=900), reduced_motion='reduce')
    page.set_default_timeout(5000)
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    frame = page.frame(name='cartigan-preview')
    ribbon = frame.locator('.home-ribbon')
    ribbon.wait_for()
    themes = frame.evaluate('Themes.names')
    def keys(*names):
        frame.evaluate("names=>names.forEach(key=>receive('input',key))",names)

    frame.evaluate('''receive('profile',JSON.stringify({
      tourDone:true,theme:'Pocket Glass',wallpaper:'Auto',boot:'Off',music:false
    }))''')
    keys('start')
    frame.locator('#sheet button').get_by_text('Appearance',exact=True).first.click()
    keys('a','down')
    expect(frame.locator('#sheet .current span')).to_have_text('Moonlit Glass')
    keys('a','down','a','up','up')
    expect(frame.locator('#sheet .current span')).to_have_text('Moonlit Glass')
    keys('a')
    saved=frame.evaluate("JSON.parse(localStorage.getItem('thorbit-r3'))")
    assert saved['theme']==saved['wallpaper']=='Moonlit Glass'
    keys('b','b')
    stage=page.frame(name='cartigan-stage')
    for panel in (frame,stage):
        expect(panel.locator('html')).to_have_attribute('data-tone','dark')
        expect(panel.locator('html')).to_have_attribute('data-wallpaper','Moonlit Glass')
    expect(frame.locator('.ld-folder:not(.chosen) .ld-caption').first).to_have_css('color','rgb(248, 249, 255)')
    keys('up')
    expect(ribbon.locator('button:focus')).to_have_count(1)
    index=ribbon.evaluate('r=>[...r.children].indexOf(document.activeElement)')
    keys('right')
    assert ribbon.evaluate('r=>[...r.children].indexOf(document.activeElement)')==(index+1)%4
    keys('b')
    colors = set()
    for theme in themes:
        frame.evaluate("""name => receive('profile',JSON.stringify({
          tourDone:true, theme:name, boot:'Off', music:false
        }))""", theme)
        expect(ribbon).to_have_attribute('data-material', 'Theme')
        color, ratio, targets = ribbon.evaluate(CHECK)
        assert targets == 4 and ratio >= 3, (theme, color, targets, ratio)
        if theme=='Opal Tide':
            assert color=='rgb(203, 244, 230)' and ratio>=3, (color,ratio)
        if theme=='Pocket Glass':
            assert color=='rgb(190, 249, 239)' and ratio>=3, (color,ratio)
        if theme=='Moonlit Glass':
            assert color=='rgb(38, 52, 98)' and ratio>=4.5, (color,ratio)
        colors.add(color)
    assert len(colors) >= 20, colors

    def choose(label):
        frame.locator('#sheet button').get_by_text(label, exact=True).first.click()

    frame.evaluate("receive('input','start')")
    for label in ['Home ribbon', 'Ribbon style', 'Icon tint', 'Spacing', 'Material']:
        choose(label)
    sample = frame.locator('.ribbon-sample')
    expect(sample).to_have_attribute('data-material','Pearl')
    choose('Material')
    expect(sample).to_have_attribute('data-material','Graphite')
    color = sample.evaluate(CHECK)[0]
    expect(ribbon).to_have_attribute('data-material','Theme')
    choose('Apply')
    page.locator('#sim-home').click()
    expect(ribbon).to_have_attribute('data-material','Graphite')
    expect(ribbon).to_have_attribute('data-tint','Ink')
    expect(ribbon).to_have_attribute('data-spacing','Wide')
    assert ribbon.evaluate(CHECK)[0] == color
    frame.evaluate("receive('input','up')")
    expect(ribbon.locator('button:focus')).to_have_count(1)
    frame.evaluate("receive('input','b')")
    page.locator('#sim-tv').click()
    expect(frame.locator('.tv-guide')).to_have_css('background-color', color)
    browser.close()
    print('PASS Home and TV dock,', len(themes), 'themes, contrast, hit targets, preview and overrides')
