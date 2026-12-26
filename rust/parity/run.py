"""Compare the Rust core with the R370 Java sources on generated cases.

Needs a JDK 17+, cargo, and JSON_JAR and GSON_JAR pointing to org.json and Gson jars.
"""
import argparse
import json
import os
import random
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ARCHIVE = HERE.parents[1] / "downloads/Cartigan-R370-Source.zip"
JAVA = "Cartigan/app/src/main/java/dev/thor/home/"

SYSTEM_NAMES = ["GBA", "GB", "NDS", "PS1", "Switch", "Genesis", "N64", "MSX", "Pokémon Mini", "Doom", "Peanuts Native", "None"]
FOLDERS = ["gba", "GBA", "Nintendo DS", "nds", "psx", "PS1", "roms", "ROMs", "Wii", "peanuts", "pico8", "Pico-8", "misc",
           "msx", "megadrive", "Atari ST", "Amiga", "Pokémon Mini", "gw", "Game & Watch", "3DO", "a", ".hidden", ".."]
EXTENSIONS = ["gba", "GBA", "nds", "zip", "7z", "chd", "cue", "bin", "md", "rom", "p8", "wad", "d88", "xci", "nup", "txt",
              "png", "m3u", "sg", "z64", "dsk", "ST", "exe", ""]
WORDS = ["Alpine Rush", "Legend, The", "Orbital Drift", "Pokémon", "Ōkami", "ドラゴン", "がんばれ", "X-Men", "2 + 2", "Rock 'n’ Roll",
         "Zelda, The - Link", "Game_Name", "Star™", "A", ", The", "İzmir", "ΣΑΣ", "Кирилл", "🎮 Party", "Vol.2", "Sonic: CD",
         "readme", "NOTES", "...", "Zelda, THE: Two", "a\u00a0b", "a–b"]
TAGS = ["(USA)", "(usa, Europe)", "[!]", "(En,Fr,De)", "(En)", "(It)", "(Hu)", "(Hu,Th)", "(Rev A)", "(Rev 1.2b)", "(Revision 3)",
        "(Disc 1)", "(Disc 2 of 3)", "(Beta)", "(Zh-Hans,Ja)", "(en-US, ja)", "(United Kingdom)", "(World) ", "(rev. 2)",
        "[Hack]", "(U)", "(J,E)", "(Rev", "( Europe )", "(uſa)", "(En,Fr-XX)", "()", "(USA,)"]


# What Cartigan keeps about a game and R370 didn't. R370 also cut descriptions after 820 characters.
ADDED = {"logo", "backdrop", "shots", "video", "players", "rating"}


def as_r370(result):
    """Leaves out of a merge what R370 didn't have, so that only real differences are left."""
    if len(result) < 2 or not isinstance(result[1], list):
        return result
    games = [{key: value for key, value in game.items() if key not in ADDED} for game in result[1]]
    for game in games:
        if "description" in game:
            game["description"] = game["description"].encode("utf-16-le")[:1640].decode("utf-16-le", "ignore")
    return [result[0], games, *result[2:]]


def name(r):
    return " ".join([r.choice(WORDS)] + r.choices(TAGS, k=r.randrange(4)))


def path(r):
    parts = r.choices(FOLDERS, k=r.randrange(4))
    ext = r.choice(EXTENSIONS)
    return "/".join(parts + [r.choice(["", ".", "x"]) * (r.random() < .1) + name(r) + ("." + ext if ext else "")])


def mutate(r, text):
    """Damage a document in a small way."""
    if not text or r.random() < .6:
        return text
    at = r.randrange(len(text))
    return r.choice([text[:at], text[:at] + text[at + 1:], text[:at] + r.choice('{}[]",:0<>&\\x') + text[at:], text + " ", "\ufeff" + text])


def user_case(r):
    def rule():
        row = {"name": r.choice(["PICO-8", "Pico-8", "Tic", "GBA", "Switch", "ROMs", "constructor", "a", "New One", "Peanuts Native"]),
               "folders": r.sample(["pico8", "Pico-8", "tic80", "PICO8", "psx", "bios", "new one", "x_1", "-a"], r.randint(1, 3)),
               "extensions": r.sample(["p8", "rom", "tic", "bin", "z5", "apk", "gba", "P8"], r.randint(1, 3)),
               "packages": r.sample(["org.example.player", "com.a.b_c", "com.android.x", "dev.thor.x", "bad", "org.1a", "A.b"], r.randint(1, 2))}
        for key in list(row)[1:]:
            if r.random() < .25:
                del row[key]
        return row
    rows = [rule() for _ in range(r.choice([0, 1, 1, 1, 2, 3]))]
    if r.random() < .5:  # A file that should be accepted.
        rows = [{"name": "PICO-8", "folders": ["pico8", "Pico-8"], "extensions": ["p8", "rom"]}, {"name": "GBA", "packages": ["org.example.x"]}]
    document = {"version": r.choice([1, 1, 1, 1, 1, "1", 1.0, 2]), "systems": rows}
    return {"op": "user", "file": mutate(r, json.dumps(document)), "root": r.choice(["Tree", "pico8", "PICO-8", "gba", "Roms"]),
            "paths": [path(r) for _ in range(6)] + ["pico8/a.p8", "ROMs/Pico-8/x/a.ROM", "x/pico8/a.p8", "pico8/pico-8/a.p8"]}


def merge_case(r):
    root = r.choice(["", "ROMs/", "Tree/ROMs/"])
    files = ["Disc1.chd", "Disc2.chd", "Set.m3u", "North (US).gba", "Óne.gba", "Copy.chd", "copy.CHD"]
    games = []
    for index, file in enumerate(r.sample(files, r.randint(2, len(files)))):
        folder = r.choice(["psx", "psx", "psx", "gba"])
        game = {"id": f"id{index}", "title": file, "system": folder, "path": f"{root}{folder}/{file}", "uri": f"rom:{index}", "addedAt": 5}
        if r.random() < .15:
            game.update(adjacent="own", libraryTitle="Own")
        games.append(game)
    documents = {}
    for game in games:
        if game["path"].endswith("m3u"):
            lines = r.choices(["#EXTM3U", "Disc1.chd", "./Disc2.chd", "disc1.CHD", "Copy.chd", "../psx/Disc1.chd", "Set.m3u", "", "http://x/y"], k=r.randint(1, 5))
            documents[game["uri"]] = mutate(r, r.choice(["", "\ufeff"]) + r.choice(["\n", "\r\n"]).join(r.choice([lines, ["Disc1.chd", "Disc2.chd"]])))
    offers = []
    for list_path in r.sample(["psx/gamelist.xml", "ES-DE/gamelists/psx/gamelist.xml", "gamelists/gba/gamelist.xml", root + "psx/gamelist.xml"], r.randint(0, 2)):
        offers.append(list_path)
        rows = "".join(
            f"<game><path>{r.choice(['./', '', '../', '/'])}{r.choice(files)}</path><name>{r.choice(['Alpine &amp; Co.', ' N ', 'A<b>x</b>c', '', 'é' * 161, '<![CDATA[R&D]]>', 'a<!-- x -->b'])}</name>"
            f"<desc>{r.choice(['Text', 'd' * 900, 'e' * 2047 + '🎮'])}</desc><genre>{r.choice(['Sport', 'g' * 129, ''])}</genre><developer>Dev</developer>"
            f"<releasedate>19990101T000000</releasedate><timeToBeatMinutes>{r.choice(['127', '0', '012', '9999999', 'x', ''])}</timeToBeatMinutes></game>"
            for _ in range(r.randint(1, 5)))
        documents[list_path] = mutate(r, r.choice(["", '<?xml version="1.0"?>\n', "<!DOCTYPE gameList>"][:2 + (r.random() < .1)]) + f"<gameList>{rows}<folder><path>x</path></folder></gameList>")
    for kind in ["covers", "miximages", "titlescreens", "screenshots", "videos"]:
        for file in files:
            if r.random() < .1:
                offers.append(f"ES-DE/downloaded_media/{r.choice(['psx', 'gba'])}/{kind}/{file.rsplit('.', 1)[0]}.{r.choice(['png', 'JPG', 'mp4'])}")

    def record():
        folder, file = r.choice(["psx", "gba"]), r.choice(files)
        row = {"platform_fs_slug": folder, "fs_name": file, "fs_path": f"roms/{folder}", "full_path": f"roms/{folder}/{file}",
               "name": r.choice(["North", "see https://x", "a\u0000b", "n" * 200, 5, None, "🎮" * 90]), "summary": r.choice(["Sum", "Bearer abc", "", "\u200bq", "s" * 819 + "🎮"]),
               "metadatum": r.choice([{"genres": ["", 4, "Sport", "Two"]}, {"genres": "x"}, None, []]),
               "hltb_metadata": r.choice([{"main_story": 3601}, {"main_story": 1.5}, {"main_story": "7"}, {"main_story": 10**15}, {"main_story": 60000000}, 3]),
               "has_file_on_disk": True, "is_physical": False, "other": {"deep": [1, {"x": "\\\""}]}}
        for _ in range(r.randrange(3)):
            change = r.choice([("platform_fs_slug", "nds"), ("fs_path", ""), ("full_path", ""), ("fs_name", "Other.gba"), ("is_physical", True),
                               ("has_file_on_disk", False), ("missing_from_fs", "no"), ("full_path", f"./{folder}/{file}"), ("full_path", f"{folder}/../{file}"), ("platform_slug", folder)])
            row[change[0]] = change[1]
        if r.random() < .2:
            row.pop(r.choice(list(row)))
        return row
    for sidecar in r.sample(["cartigan-romm.json", root + "cartigan-romm.json"], r.randrange(3)):
        rows = [record() for _ in range(r.randint(1, 5))]
        offers.append(sidecar)
        documents[sidecar] = mutate(r, json.dumps(r.choice([rows, {"items": rows, "total": 3}, {"items": {}}, 5][:2 + 2 * (r.random() < .1)]), ensure_ascii=False))
    if r.random() < .5:
        rows = [{"Key": r.choice(["backup/ROMs/", "", "/", "a//"]) + r.choice(["psx/", "gba/"]) + r.choice(files), "Size": r.choice([321, 0, -1, "9", 8200, 1.5])} for _ in range(4)]
        offers.append(root + "cartigan-s3.json")
        documents[root + "cartigan-s3.json"] = mutate(r, json.dumps({"Contents": rows, "NextContinuationToken": "x"}))
    for file in files:
        if r.random() < .25:
            offers.append(f"{root}cartigan-covers/{r.choice(['psx', 'GBA'])}/{r.choice([file, file.rsplit('.', 1)[0]])}.{r.choice(['WebP', 'jpg', 'gif'])}")
    return {"op": "merge", "games": games, "offers": offers, "files": documents}


def generate(r, count):
    installed = ["com.retroarch", "com.retroarch.aarch64", "org.ppsspp.ppsspp", "me.magnum.melonds", "com.dsemu.drastic", "dev.nxnative.android", "x.y"]
    for _ in range(count):
        yield {"op": "title", "name": r.choice(["", " ", "/", "\t", "z" * 150]) * (r.random() < .1) + name(r)}
        yield {"op": "system", "path": path(r)}
        yield {"op": "players", "system": r.choice(SYSTEM_NAMES), "installed": r.sample(installed, r.randrange(len(installed))),
               "core": r.choice(["", " mgba ", "mgba_libretro_android.so", "MGBA_LIBRETRO", "x/y", "_libretro", "a.so"])}
        game = name(r)
        covers = [name(r) + r.choice([".png", ".JPG", ".webp", ".gif"]) for _ in range(3)] + [game[:r.randrange(len(game) + 1)].strip() + r.choice([".png", ".jpeg"])]
        yield {"op": "cover", "game": game + ".gba", "files": covers}
        yield {"op": "id", "name": path(r), "system": r.choice(SYSTEM_NAMES)}
        yield user_case(r)
        yield merge_case(r)


def java_sources(folder):
    with zipfile.ZipFile(ARCHIVE) as archive:
        source = {n: archive.read(f"{JAVA}{n}.java").decode() for n in
                  ["Covers", "CompanionIndex", "OfflineCatalog", "UserSystems", "ScrapeNames", "RomFingerprint", "Emulators"]}
    for reader in ["OfflineCatalog", "UserSystems"]:  # Gson has the same streaming API as Android.
        source[reader] = source[reader].replace("import android.util.Json", "import com.google.gson.stream.Json")
    rules = source["Emulators"]
    rules = rules[rules.index("    private static final Map"):rules.index("    private static List<String> suggested")]
    rules = re.sub(r"    Emulators\(Activity.*?\n    }\n", "", rules, flags=re.S)
    source["Emulators"] = ("package dev.thor.home; import java.util.*; final class Emulators {\n" + rules +
                           "static List<String> players(String s,Set<String> i,boolean m){return choosePackages(s,i,m);}\n"
                           "static String core(String s,String c){return coreFilename(s,c);}\n}")
    digest = source["RomFingerprint"]
    source["RomFingerprint"] = ("package dev.thor.home; import java.util.Locale; final class RomFingerprint {\n" +
                                digest[digest.index("    static boolean supported("):digest.index("    static String read(")] + "}")
    for file, text in source.items():
        (folder / f"{file}.java").write_text(text, encoding="utf-8")
    return [str(folder / f"{file}.java") for file in source]


def main():
    options = argparse.ArgumentParser(description=__doc__)
    options.add_argument("--count", type=int, default=3000, help="rounds of seven cases")
    options.add_argument("--seed", type=int, default=370)
    options = options.parse_args()
    if not (os.environ.get("JSON_JAR") and os.environ.get("GSON_JAR")):
        sys.exit("Set JSON_JAR and GSON_JAR")
    classpath = os.pathsep.join([os.environ["JSON_JAR"], os.environ["GSON_JAR"]])
    cases = list(generate(random.Random(options.seed), options.count))
    data = "".join(json.dumps(case) + "\n" for case in cases).encode()
    subprocess.run(["cargo", "build", "--quiet", "--release", "--example", "parity"], cwd=HERE.parent, check=True)
    rust = subprocess.run([HERE.parent / "target/release/examples/parity"], input=data, stdout=subprocess.PIPE, check=True)
    with tempfile.TemporaryDirectory() as folder:
        sources = java_sources(Path(folder))
        subprocess.run(["javac", "-encoding", "UTF-8", "-cp", classpath, "-d", folder, *sources, str(HERE / "Parity.java")], check=True)
        java = subprocess.run(["java", "-cp", classpath + os.pathsep + folder, "dev.thor.home.Parity"], input=data, stdout=subprocess.PIPE, check=True)
    results = [[json.loads(line) for line in run.stdout.decode().split("\n") if line] for run in (java, rust)]
    assert len(results[0]) == len(results[1]) == len(cases)
    totals, failures = {}, []
    for case, old, new in zip(cases, *results):
        if not isinstance(new, list):
            new = [new]
        if case["op"] == "merge":
            new = as_r370(new)
        totals[case["op"]] = totals.get(case["op"], 0) + 1
        if old != new:
            failures.append((case, old, new))
    for case, old, new in failures[:8]:
        print(json.dumps(case, ensure_ascii=False)[:3000], "\n  R370:", json.dumps(old, ensure_ascii=False)[:1500], "\n  Rust:", json.dumps(new, ensure_ascii=False)[:1500])
    matched = sum(len(old) > 1 and any("offlineCatalog" in g for g in old[1]) for c, old in zip(cases, results[0]) if c["op"] == "merge")
    grouped = sum(any("discCount" in g for g in old[1]) for c, old in zip(cases, results[0]) if c["op"] == "merge")
    accepted = sum(old != ["invalid"] for c, old in zip(cases, results[0]) if c["op"] == "user")
    print(f"{len(cases) - len(failures)} of {len(cases)} cases match: {totals}")
    print(f"Coverage: {accepted} accepted system files, {matched} catalog matches, {grouped} playlists grouped")
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()
