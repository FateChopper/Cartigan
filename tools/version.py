"""Set Cartigan's release metadata, then run tools/export.py to rebuild the previews."""
import argparse
from pathlib import Path
import re
import shutil
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]


def release_fields(revision):
    label = f"R{revision}"
    # R353 through R355 share 0.0.4. R356 starts the 0.0.5 iteration.
    patch = revision - 349 if revision < 353 else max(4, revision - 351)
    version = f"0.0.{patch}-alpha" if revision >= 350 else f"{revision}.0-test-r{revision}"
    code = str(revision + 21)
    previews = [(rf"(?<=Cartigan-)R\d+(?=-{kind}\.html)", label) for kind in ("Preview", "Dual")]
    # Match only public labels. R8 names in the bundle scratch directory are permanent.
    return {
        "app/build.gradle": [
            (r"(?<=versionCode )\d+", code),
            (r"""(?<=versionName ['"])(?:\d+\.0-test-r\d+|0\.0\.\d+-alpha)""", version),
        ],
        "tools/build-debug.sh": [
            (r"(?<=--version-code )\d+", code),
            (r"(?<=--version-name )(?:\d+\.0-test-r\d+|0\.0\.\d+-alpha)", version),
            (r"(?<=Cartigan-)R\d+(?=-Test\.apk)", label),
        ],
        "app/src/main/assets/index.html": [(r"(?<=<title>Cartigan • )R\d+", label)],
        "tools/dual.py": [
            (r"(?<=<title>Cartigan )R\d+", label),
            (r"(?<=<small>)R\d+(?=</small></h1>)", label),
        ],
        "tools/export.py": [
            (r"(?<=Make both standalone )R\d+", label),
            (r"(?<=out/\('Cartigan-)R\d+", label),
        ],
        ".github/workflows/android.yml": [(r"(?<=name: Cartigan-)R\d+(?=-Test)", label)],
        "tools/check-preview.py": previews,
        "tests/offline_assets.py": previews,
    }


def update(revision):
    # Validate every field and stage all replacements before touching any source.
    with TemporaryDirectory(dir=ROOT) as tmp:
        staged = []
        for filename, fields in release_fields(revision).items():
            path = ROOT / filename
            original = text = path.read_bytes().decode("utf-8")
            for pattern, value in fields:
                text, count = re.subn(pattern, value, text)
                if count != 1:
                    raise SystemExit(f"{filename}: expected one match for {pattern}, got {count}")
            if text == original:
                continue
            new = Path(tmp) / str(len(staged))
            backup = new.with_suffix(".bak")
            shutil.copy2(path, backup)
            new.write_bytes(text.encode("utf-8"))
            shutil.copymode(path, new)
            staged.append((path, new, backup))

        # Each replace is atomic. Restore earlier files if a later rename fails.
        try:
            for path, new, _ in staged:
                new.replace(path)
        except BaseException:
            for path, new, backup in staged:
                if not new.exists():
                    backup.replace(path)
            raise
        print(f"R{revision} · Android code {revision + 21} · {len(staged)} files changed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision", type=int)
    args = parser.parse_args()
    if not 1 <= args.revision <= 1000:
        parser.error("revision must be between 1 and 1000")
    update(args.revision)
