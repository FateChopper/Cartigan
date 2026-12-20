"""Regenerate the embedded offline browser classifier after changing Android mappings."""
from pathlib import Path
import json, re, sys

root = Path(__file__).resolve().parents[1] / "app/src/main"
source = (root / "java/dev/thor/home/Emulators.java").read_text()
output = root / "assets/preview.js"
systems = re.findall(r'^\s*add\("([^"]+)",\s*"([^"]*)",\s*"([^"]*)",',source,re.M)
assert systems and len(systems)==len(re.findall(r'^\s*add\(',source,re.M))
shared = re.search(r'shared = new HashSet<>\(Arrays.asList\(\s*"([^"]+)"',source)[1]
scoped = dict(re.findall(r'^\s*allow\("([^"]+)",\s*"([^"]+)"\);',source,re.M))
assert scoped and set(scoped).issubset({s[0] for s in systems})
data = json.dumps([systems, shared, scoped],ensure_ascii=False)
old = output.read_text()
new = re.sub(r'^const rules = .*;$',lambda m:'const rules = '+data+';',old,flags=re.M)
if '--check' in sys.argv:
    assert old==new and data in old, 'Rebuild preview.js with python tools/preview_rules.py'
else:
    output.write_text(new)
