"""Check production Steam lookup with recorded responses. Optional --live uses three public samples only."""
from pathlib import Path
import json, re, subprocess, sys, tempfile
from urllib.parse import quote,parse_qs,urlsplit

src=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/Services.java').read_text()
def method(signature):
    start=src.index("    "+signature)
    return src[start:src.index("\n    }",start)+6]
lookup=method("private byte[] matchSteam(")
prefix=re.search(r'JSONObject store=json\("([^"]+)"\+Uri.encode\(title\),null\);',lookup)[1]
samples={'Portal':400,'Stardew Valley':413150,'Half-Life':70}
for title in samples:
    url=urlsplit(prefix+quote(title))
    assert url.scheme=='https' and url.netloc=='store.steampowered.com' and url.path=='/api/storesearch/'
    assert parse_qs(url.query)==dict(term=[title],cc=['US'],l=['english'])
assert 'item=exact(store.optJSONArray("items"),title,"name")' in lookup
assert '!"app".equals(item.optString("type"))' in lookup
assert 'return steamCover(app,ticket)' in lookup
print('PASS explicit Steam catalog, encoded title, unique ID and app-only gates')
if '--live' not in sys.argv:
    sys.exit(0)

# This probe never opens a library or makes any authenticated requests.
def get(url):
    return subprocess.check_output(['curl','--max-time','15','-sSf','-A','Cartigan/8 Android',url])
from io import BytesIO
from PIL import Image
for title,expected in samples.items():
    term=quote(title)
    control=json.loads(get(prefix.replace('&cc=US','')+term))
    result=json.loads(get(prefix+term))
    exact=[i for i in result['items'] if i.get('name')==title]
    assert len(exact)==1 and exact[0]['type']=='app' and exact[0]['id']==expected, (title,exact)
    blob=get(f'https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{expected}/library_600x900.jpg')
    assert len(blob)<=5*1024**2
    with Image.open(BytesIO(blob)) as im:
        im.load()
        assert im.format in ('JPEG','PNG') and max(im.size)<=4096 and im.height>im.width
        print(f'{title}  control {len(control["items"])}  candidates {len(result["items"])}  exact ID {expected}  image {im.size}')
