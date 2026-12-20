"""Compile the single-color mark into Android and both WebView documents.

Run after editing design/Cartigan-Handheld.svg. Requires Inkscape and ImageMagick.
"""
from base64 import b64encode
from pathlib import Path
import re
import subprocess
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'app/src/main/assets'


def update(file, pattern, value):
    source = file.read_text()
    output, matches = re.subn(pattern, lambda found: found[1] + value, source)
    if matches != 1:
        raise ValueError(f'Expected one mark in {file.name}, found {matches}')
    if output != source:
        file.write_text(output)


def sync():
    master = ROOT / 'design/Cartigan-Handheld.svg'
    svg = master.read_bytes()
    drawing = ElementTree.fromstring(svg)
    path, = drawing
    assert drawing.get('viewBox') == '0 0 40 40' and path.get('fill-rule') == 'evenodd'
    shape = path.attrib['d']
    png = subprocess.check_output(['inkscape', str(master), '--export-type=png', '--export-filename=-'])
    webp = subprocess.check_output(['magick', 'png:-', '-strip', '-define',
                                    'webp:lossless=true', 'webp:-'], input=png)
    update(ASSETS / 'ui.js', r'(data-pocket="\$\{kind\}" viewBox="0 0 40 40"[^>]+><path d=")[^"]+', shape)
    update(ROOT / 'tools/playmat.html', r'(<svg class="brand"[^>]+><path [^>]* d=")[^"]+', shape)
    update(ASSETS / 'type.css', r'(--handheld:url\("data:image/svg\+xml;base64,)[^"]+', b64encode(svg).decode())
    for target in [ASSETS / 'brand.webp', ASSETS.parent / 'res/drawable-nodpi/brand.webp']:
        target.write_bytes(webp)


if __name__ == '__main__':
    sync()
