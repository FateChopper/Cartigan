"""Build a portable preview in the chosen output directory. Python 3.9+."""
from pathlib import Path
import sys, re, zipfile, base64, hashlib
root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else root.parent/'outputs'
out.mkdir(parents=True,exist_ok=True)
assets=root/'app/src/main/assets'
html=(assets/'index.html').read_text()
hashes=[]
def inline(match):
    script=(assets/match[1]).read_text().replace('brand.webp','data:image/webp;base64,'+base64.b64encode((assets/'brand.webp').read_bytes()).decode())
    assert '</script' not in script.lower()
    hashes.append("'sha256-"+base64.b64encode(hashlib.sha256(script.encode()).digest()).decode()+"'")
    return '<script>'+script+'</script>'
html=re.sub(r'<script src="(.*?\.js)"></script>',inline,html)
html=html.replace("script-src 'self'","script-src "+' '.join(hashes))
html=re.sub(r'<link rel="stylesheet" href="(.*?\.css)">',lambda m:'<style>'+(assets/m[1]).read_text()+'</style>',html)
preview=out/'Cartigan-R8-Preview.html'
preview.write_text(html)
if '--html-only' in sys.argv:
    sys.exit(0)
with zipfile.ZipFile(out/'Cartigan-R8-Source.zip','w',compression=zipfile.ZIP_DEFLATED) as z:
    for file in sorted(root.rglob('*')):
        if not file.is_file():continue
        rel=file.relative_to(root)
        if rel.parts[0] not in ['app','tests','.github','tools','.gitignore','settings.gradle'] and rel.suffix!='.md':continue
        if ('build' in rel.parts or '__pycache__' in rel.parts or file.suffix in ['.keystore','.jks','.apk','.aab','.pem','.key','.p12']):continue
        z.write(file,'Cartigan/'+str(rel))
    z.write(preview,'Cartigan/'+preview.name)
