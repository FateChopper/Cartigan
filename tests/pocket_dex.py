from pathlib import Path
import subprocess,re
import sys
root=Path(__file__).resolve().parents[1]
apk=Path(sys.argv[1]) if len(sys.argv)>1 else next((root/'build').glob('Cartigan-R*-Test.apk'))
# A DEX string can contain a NUL encoded in modified UTF-8. Normalize
# only that code point and retain strict decoding for every other byte.
raw=subprocess.check_output(["dexdump","-d",apk])
dex=raw.replace(b"\xc0\x80", b"\x00").decode("utf-8")
classes=re.split(r"(?m)^  Class descriptor\s+: 'L([^;]+);'",dex)
assert len(classes)>20
classes=dict(zip(classes[1::2],classes[2::2]))
base="dev/thor/home/"
root=base+"PocketActivity"
seen=set()
todo={root}
while todo:
    name=todo.pop()
    if name in seen: continue
    seen.add(name)
    body=classes[name]
    refs=set(re.findall(r"L(dev/thor/home/[^; ()]+);",body))
    unknown=sorted(x for x in refs if not x.startswith(base+'Pocket') and x.split('$')[0]!=base+'KeyDeck')
    assert not unknown,(name,unknown)
    for p in ["Landroid/webkit/", "Ljava/net/", "Landroid/app/role/", "Landroid/content/SharedPreferences;", "Landroid/content/ContentResolver;", "Ljava/lang/reflect/"]:
        assert p not in body,(name,p)
    todo.update(refs-seen)
assert all(base+c in seen for c in ('PocketActivity','PocketApps','PocketStyle','PocketSearch','KeyDeck'))
print("PASS DEX closure of direct app type references,",len(seen),"classes reachable from PocketActivity")
print("No links to WebView, launcher Activity, shared preferences, network, roles, resolver or reflection in this APK subgraph")
print("No runtime or platform transitive behavior inferred")
