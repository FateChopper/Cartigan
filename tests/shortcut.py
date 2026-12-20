"""Host checks for the app drawer and game shelf shortcuts. Requires Android SDK aapt.

By default inspect source and the actual signed Test APK under evidence/.
Use --source-only during development. No device, installation or build required.
"""
import argparse
from pathlib import Path
import re
import subprocess
from xml.etree import ElementTree as ET

BASE = Path(__file__).resolve().parents[1]
MAIN = BASE / "app/src/main"
PACKAGE = "dev.thor.cartiganpreview316"
HOME = "dev.thor.home."
ALIAS = HOME + "OpenApps"
POCKET = HOME + "PocketActivity"
ANDROID = "{http://schemas.android.com/apk/res/android}"
PERMISSIONS = {"android.permission." + name for name in (
    "ACCESS_WIFI_STATE", "INTERNET", "VIBRATE", "WRITE_SETTINGS", "MODIFY_AUDIO_SETTINGS")}


def check(ok, problem):
    if not ok:
        raise SystemExit("Shortcut check failed: " + problem)


def source_xml(path):
    root = ET.parse(path).getroot()
    for element in root.iter():
        element.attrib = {k.removeprefix(ANDROID): v for k, v in element.attrib.items()}
    return root


def aapt(*args):
    return subprocess.check_output(["aapt", "dump", *args], text=True)


def binary_xml(apk, name, resources):
    # Retain element nesting. A launcher entry under queries is not an activity.
    stack = []
    for line in aapt("xmltree", apk, name).splitlines():
        tag = re.match(r"^( *)E: ([\w-]+)", line)
        if tag:
            depth = len(tag[1])
            while stack and stack[-1][0] >= depth:
                stack.pop()
            node = ET.Element(tag[2])
            if stack:
                stack[-1][1].append(node)
            stack.append((depth, node))
            continue
        attr = re.match(r'^ +A: (?:android:)?([\w-]+)(?:\(0x[0-9a-f]+\))?=(.*)', line)
        if attr:
            key, value = attr.groups()
            if value.startswith('"'):
                value = value.split('"')[1]
            elif value.startswith("(type 0x12)"):
                value = "false" if int(value.split(")")[1], 16) == 0 else "true"
            elif value.startswith("@"):
                value = resources.get(value, value)
            stack[-1][1].set(key, value)
    check(stack, "empty compiled XML " + name)
    return stack[0][1]


def manifest(root, packaged):
    if packaged:
        check(root.get("package")==PACKAGE, "incorrect APK package")
    requested = [n.get("name") for n in root if n.tag.startswith("uses-permission")]
    check(len(requested)==len(PERMISSIONS) and set(requested)==PERMISSIONS, "permission delta")
    app = root.find("application")
    components = [n for n in app if n.tag in ("activity", "activity-alias")]
    def full(name):
        return HOME + name[1:] if not packaged and name.startswith(".") else name
    names = [full(c.get("name")) for c in components]
    check(len(names)==len(set(names)) and {HOME+"MainActivity", ALIAS, POCKET} <= set(names),
          f"unexpected components {names}")
    main, alias, drawer = (components[names.index(n)] for n in (HOME+"MainActivity", ALIAS, POCKET))
    for category in ("LAUNCHER","HOME"):
        filters = [(c,f) for c in components for f in c.findall("intent-filter")
                   if f.find(f"category[@name='android.intent.category.{category}']") is not None]
        check(len(filters)==1 and filters[0][0] is main and main.get("exported")=="true" and
              filters[0][1].find("action[@name='android.intent.action.MAIN']") is not None,
              "unexpected MAIN/"+category+" owner")
    check(names.index(POCKET)<names.index(ALIAS) and full(alias.get("targetActivity",""))==POCKET,
          "alias must follow and name the drawer")
    check(alias.get("exported")=="true" and drawer.get("exported")=="false" and
          alias.get("enabled")!="false" and drawer.get("enabled")!="false", "component visibility")
    check(not alias.findall("intent-filter") and not drawer.findall("intent-filter"),
          "drawer must be explicit-only")
    check(drawer.get("process")==":pocket" and drawer.get("taskAffinity")==PACKAGE+".apps",
          "drawer must isolate its process and task")
    check(alias.get("label")=="@string/apps_title", "incorrect alias label")
    games=components[names.index(HOME+"GamesActivity")]
    browser=components[names.index(HOME+"BrowseGames")]
    check(names.index(HOME+"GamesActivity")<names.index(HOME+"BrowseGames") and
          full(browser.get("targetActivity",""))==HOME+"GamesActivity","game alias destination")
    check(games.get("exported")=="false" and browser.get("exported")=="true" and
          games.get("taskAffinity")==PACKAGE+".games" and games.get("excludeFromRecents")=="true"
          and not games.findall("intent-filter") and not browser.findall("intent-filter"),"game shelf isolation")
    startup=components[names.index(HOME+"StartupMode")]
    check(startup.get("taskAffinity")==PACKAGE+".startup" and startup.get("exported")=="true" and
          startup.get("excludeFromRecents")=="true" and not startup.findall("intent-filter"),"startup task")
    meta = root.findall(".//meta-data[@name='android.app.shortcuts']")
    check(len(meta)==1 and meta[0] in list(main), "shortcuts metadata must belong to MainActivity")
    resource = meta[0].get("resource","")
    check(re.fullmatch(r"@xml/\w+",resource), "unresolved shortcuts XML")
    return "res/" + resource[1:] + ".xml"


def shortcut(root):
    check(root.tag=="shortcuts" and [n.tag for n in root]==["shortcut"]*3, "expected three shortcuts")
    mode=root[2]
    check(mode.attrib==dict(shortcutId="startup_mode",enabled="true",icon="@drawable/mode_shortcut",
          shortcutShortLabel="@string/startup_mode",shortcutLongLabel="@string/startup_mode_long"),
          "startup shortcut resources")
    check(len(mode)==1 and mode[0].tag=="intent" and not len(mode[0]) and
          mode[0].attrib==dict(action="android.intent.action.VIEW",targetPackage=PACKAGE,
          targetClass=HOME+"StartupMode"),"startup shortcut accepts no extras")
    games=root[1]
    check(games.attrib==dict(shortcutId="browse_games",enabled="true",icon="@drawable/games_shortcut",
          shortcutShortLabel="@string/browse_games",shortcutLongLabel="@string/browse_games_long"),
          "game shortcut resources")
    check(len(games)==1 and games[0].tag=="intent" and not len(games[0]) and
          games[0].attrib==dict(action="android.intent.action.VIEW",targetPackage=PACKAGE,
          targetClass=HOME+"BrowseGames"),"game shortcut accepts no extras")
    item = root[0]
    check(item.get("enabled")!="false" and item.get("shortcutId")=="open_apps",
          "disabled or invalid shortcut ID")
    check([n.tag for n in item]==["intent"], "unexpected shortcut categories, extras or intent stack")
    intent = item[0]
    check(not len(intent) and intent.attrib==dict(action="android.intent.action.VIEW",
          targetPackage=PACKAGE, targetClass=ALIAS), f"unexpected intent {intent.attrib}")
    label = item.get("shortcutShortLabel","")
    check(label=="@string/open_apps" and item.get("shortcutLongLabel")=="@string/open_apps_long" and item.get("icon")=="@drawable/apps_shortcut",
          "incorrect shortcut label or icon")
    return item.attrib


def drawer_guards():
    folder = MAIN / "java/dev/thor/home"
    internal = (folder/"MainActivity.java").read_text().split("private void openPocket()",1)[1].split("private void",1)[0]
    check("FLAG_ACTIVITY_NEW_TASK" in internal and "PocketActivity.class" in internal,
          "internal drawer launch must use an explicit separate task")
    drawer = (folder/"PocketActivity.java").read_text()
    catalog = (folder/"PocketApps.java").read_text()
    code = re.sub(r"/\*.*?\*/|//[^\n]*", "", drawer+"\n"+catalog, flags=re.S)
    check(not re.search(r"\b(?:getIntent|onNewIntent|setResult|sendBroadcast|getCallingPackage|"
                        r"getReferrer|setIntent|putExtra|getExtras|getData|startActivityForResult)\s*\(", code),
          "review inbound intent handling or outward results")
    check(not re.search(r"\b(?:WebView|ClipData|ContentResolver|Log|NotificationManager)\b", code),
          "review private data access")
    check("apps.resolve(entry)" in drawer and "entry.component.equals(eligible(info))" in catalog and
          "Intent.makeMainActivity(entry.component)" in catalog and "Intent.CATEGORY_LAUNCHER" in catalog
          and "!a.exported" in catalog and "a.packageName.equals(context.getPackageName())" in catalog,
          "drawer lost explicit launcher revalidation")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-only",action="store_true")
    parser.add_argument("apk", nargs="?", type=Path, default=BASE/"evidence/Cartigan-R8-Test.apk")
    args = parser.parse_args()
    path = manifest(source_xml(MAIN/"AndroidManifest.xml"),False)
    data = shortcut(source_xml(MAIN/path))
    strings = {s.get("name"):s.text for xml in (MAIN/"res/values").glob("*.xml")
               for s in source_xml(xml).findall("string")}
    label = strings.get(data["shortcutShortLabel"].split("/")[1])
    check(label=="Open apps" and strings.get("apps_title")=="Cartigan Apps" and
          strings.get("open_apps_long")=="Open Android apps", "unexpected labels")
    drawer_guards()
    print("Source PASS: explicit drawer, isolated task/process, sole launcher, unchanged permissions and caller-data guards")
    if args.source_only:
        return
    table = aapt("--values","resources",args.apk)
    resources = {"@"+key:"@"+value for key,value in
                 re.findall(r"spec resource (0x[0-9a-f]+) [\w.]+:([\w/]+):",table)}
    packaged_path = manifest(binary_xml(args.apk,"AndroidManifest.xml",resources),True)
    check(packaged_path==path,"APK points to different shortcut XML")
    compiled = shortcut(binary_xml(args.apk,path,resources))
    check(compiled==data, f"packaged shortcut changed: {compiled}")
    for key in ("open_apps","apps_title","open_apps_long","games_title","browse_games","browse_games_long","startup_mode","startup_mode_long"):
        check(re.search(r"resource 0x[0-9a-f]+ [\w.]+:string/"+key+
                        r":[^\n]*\n\s+\(string(?:8|16)?\) "+re.escape('"'+strings[key]+'"'),table),
              "missing packaged string " + key)
    print("Packaged manifest and static shortcut PASS:",label,"->",PACKAGE+"/"+ALIAS)
    print("Host inspection only. Launcher discovery, actual tasks and Android access checks require a device.")


if __name__=="__main__":
    main()
