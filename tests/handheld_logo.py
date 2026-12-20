"""Check the minimal dual-screen handheld logo across the APK and both portable previews.

Usage: python tests/handheld_logo.py Cartigan-R8-Dual.html [screenshots] [--apk PATH] [--preview PATH]
The filenames default to those used by the local build scripts.
"""
from argparse import ArgumentParser
from base64 import b64decode, b64encode
from hashlib import sha256
from pathlib import Path
import os
import re
from zipfile import ZipFile
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
args = ArgumentParser(description=__doc__)
args.add_argument('dual', type=Path)
args.add_argument('screenshots', type=Path, nargs='?')
args.add_argument('--apk', type=Path, default=root/'evidence/Cartigan-R8-Test.apk')
args.add_argument('--preview', type=Path)
opts = args.parse_args()
html = opts.dual.resolve()
shots = opts.screenshots
single = opts.preview or html.with_name(html.name.replace('-Dual.html', '-Preview.html'))
assets = root/'app/src/main/assets'
icon = (assets/'brand.webp').read_bytes()
assert icon[:4] == b'RIFF' and icon[8:12] == b'WEBP'
assert icon == (root/'app/src/main/res/drawable-nodpi/brand.webp').read_bytes()
assert 'android:icon="@drawable/brand"' in (root/'app/src/main/AndroidManifest.xml').read_text()
legacy = {
    'afe4a85be621acb4523dda6dd751ad24b453c0106bd35e9c06cdae73533d0134',  # R344
    '3f553b58de88fbd629d6822754863c2e0d26f50353e1d0bfd2d904e99166c8e1',  # R11–19
    'a50d52359b90231bad91090a73ce6dd1197222e1f1fb4b6747d54155a5df1b3a',  # C21
    '7b24cf81abd702fe5c91b5c944d0ea5acc0dfd1ab4061173fae50567f84bb0e4',  # C20 mascot
    '21f823176da53fd747d2fabcff840aedcc850a783af94a5774f27ec7c2e4000c',  # earlier pocket
}
master = (root/'design/Cartigan-Handheld.svg').read_bytes()
shape = re.search(rb' d="([^"]+)"',master)[1]
assert shape in (assets/'ui.js').read_bytes() and shape in (root/'tools/playmat.html').read_bytes()
assert b64encode(master) in (assets/'type.css').read_bytes()
for sheet in ['controls.css','refinestage.css']:
    assert 'var(--handheld)' in (assets/sheet).read_text()

url = 'data:image/webp;base64,' + b64encode(icon).decode()


def exclude_legacy(label, blob):
    assert sha256(blob).hexdigest() not in legacy, f'{label} contains a retired logo'
    for image in re.findall(rb'data:image/webp;base64,([a-zA-Z0-9+/=]+)', blob):
        assert sha256(b64decode(image, validate=True)).hexdigest() not in legacy, label


exclude_legacy('source brand.webp', icon)
with ZipFile(opts.apk) as archive:
    names = archive.namelist()
    # Android packaging may append a resource API level to drawable-nodpi.
    icons = [n for n in names if re.fullmatch(r'res/drawable-nodpi(?:-v[0-9]+)?/brand\.webp', n)]
    assert len(icons) == 1 and names.count('assets/brand.webp') == 1, icons
    for name in icons + ['assets/brand.webp']:
        assert archive.read(name) == icon, f'Stale handheld logo in APK {name}'
    for name in names:
        if name.startswith(('assets/', 'res/')):
            exclude_legacy(name, archive.read(name))

dual = html.read_bytes()
preview = single.read_bytes()
frames = re.findall(rb"(stage|grid)\.srcdoc=page\('([a-zA-Z0-9+/=]+)'\)", dual)
assert len(frames) == 2
pages = {name: b64decode(data, validate=True) for name, data in frames}
assert pages[b'grid'] == preview, 'Embedded launcher and standalone preview differ'
for label, blob in [('Dual header', dual), ('Standalone', preview), ('Stage', pages[b'stage'])]:
    assert url.encode() in blob, f'Handheld logo bytes absent in {label}'
    exclude_legacy(label, blob)

print('Dual-screen handheld logo', sha256(icon).hexdigest(), 'Dual', sha256(dual).hexdigest(),
      'Standalone', sha256(preview).hexdigest(), 'APK', sha256(opts.apk.read_bytes()).hexdigest())
print('APK, resource, header, stage and launcher logos match. Retired icon check passed.')
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path=os.getenv('CHROME'))
 page=browser.new_page(offline=True,viewport=dict(width=980,height=1100),reduced_motion='reduce')
 page.set_default_timeout(5000)
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.goto(html.as_uri()+'#setup')
 grid=page.frame(name='cartigan-preview')
 stage=page.frame(name='cartigan-stage')
 def pic(frame,selector):
  node=frame.locator(selector).first
  node.wait_for(state='attached')
  assert node.evaluate("async (img,src)=>{await img.decode();return img.src===src&&img.naturalWidth===384&&img.naturalHeight===384}",url)
 def snap(name):
  if shots:
   page.wait_for_timeout(200)
   page.screenshot(path=shots/(name+'.jpg'),quality=94)
 def key(k):grid.evaluate("k=>receive('input',k)",k)
 def click(s):grid.get_by_text(s,exact=True).first.click()
 pic(page,'header h1 img')
 pic(grid,'.tour-card img')
 pic(stage,'.pocket img')
 pic(stage,'.cover-back img')
 click('Skip setup')
 grid.locator('.ld-folder.chosen').first.wait_for()
 assert grid.locator('.ld-folder').count()==11
 for kind in ('all', 'three'):
  glyph=grid.locator('.ld-folder [data-pocket='+kind+']').first
  assert glyph.locator('path').get_attribute('d')==shape.decode()
  assert glyph.evaluate("el=>getComputedStyle(el).transform==='none' && getComputedStyle(el).filter==='none'")
 assert stage.locator('.pocket img').evaluate("el=>!getComputedStyle(el).filter.includes('drop-shadow')")
 assert stage.locator('.pocket').evaluate("el=>getComputedStyle(el,'::after').backgroundImage==='none'")
 snap('Home')
 for label in ('Media lounge','Player lounge'):
  key('start'); click(label)
  grid.get_by_text(label,exact=True).first.wait_for()
  snap(label.split()[0])
  page.locator('#sim-home').click()
 key('start'); click('Grid layout'); click('Large folders')
 assert grid.locator('.ld-folder').count()==4
 snap('Large')
 page.reload()
 grid=page.frame(name='cartigan-preview')
 grid.locator('.ld-folder.chosen').first.wait_for()
 assert grid.locator('.ld-folder').count()==4
 page.locator('#sim-ayn').click()
 grid.locator('section.cq').wait_for()
 assert page.locator('#grid').bounding_box()['y']<page.locator('#stage').bounding_box()['y']
 snap('Quick')
 key('b')
 page.emulate_media(reduced_motion='no-preference')
 for swapped in (False, True):
  grid.evaluate("cfg=>localStorage.setItem('thorbit-r3',JSON.stringify(cfg))",dict(boot='Bloom',swapped=swapped,tourDone=True,music=False))
  page.reload()
  grid=page.frame(name='cartigan-preview')
  stage=page.frame(name='cartigan-stage')
  top,other=(grid,stage) if swapped else (stage,grid)
  mark=top.locator('[data-opening] .mark')
  mark.wait_for(state='attached')
  assert mark.get_attribute('href')==url
  assert not other.locator('[data-opening] .mark').count()
  if not swapped:
   page.wait_for_timeout(770)
   snap('Intro')
  mark.wait_for(state='detached')
 assert not errors,errors
 print('Header, tour, pocket, reverse, boot on each upper assignment, 4x3 to saved 2x2, both lounges and top-only Quick passed')
 browser.close()
