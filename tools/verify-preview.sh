#!/usr/bin/env bash
# Side-by-side preview build. Keep generated files and local keys under build/.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="${JAVA_HOME:?Set JAVA_HOME to JDK 17}/bin:${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/35.0.0:$PATH"
export PYTHONDONTWRITEBYTECODE=1
rev=$(python3 -c 'import runpy; print(runpy.run_path("tools/build-preview.py")["REV"])')
[[ $rev =~ ^[0-9]+$ ]]
base="Cartigan-R${rev}"
python3 tools/export.py
python3 tests/offline_assets.py build/web
python3 tests/checkpoint.py
python3 tests/audio_discontinuity.py
python3 tests/turntable.py
python3 tests/companion_art.py
python3 tools/build-preview.py
python3 tests/handheld_logo.py "build/web/$base-Dual.html" --apk "build/$base-Preview.apk" --preview "build/web/$base-Preview.html"
sha256sum "build/$base-Preview.apk" "build/web/$base-Dual.html" "build/web/$base-Preview.html"
