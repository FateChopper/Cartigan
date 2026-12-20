#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="${JAVA_HOME:?Set JAVA_HOME to JDK 17}/bin:${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/35.0.0:$PATH"
android="$ANDROID_HOME/platforms/android-35/android.jar"
out="$PWD/build"
mkdir -p "$out"
work=$(mktemp -d "$out/tmp.XXXXXX")
trap 'rm -rf "$work"' EXIT
src=app/src/main
sed 's/<manifest /<manifest package="dev.thor.home" /' "$src/AndroidManifest.xml" > "$work/AndroidManifest.xml"
sed -i 's/android:label="Cartigan"/android:label="Cartigan Test"/g;s/dev.thor.home.remote/dev.thor.cartigantest.remote/g' "$work/AndroidManifest.xml"
aapt2 compile --dir "$src/res" -o "$work/resources.zip"
aapt2 link -I "$android" --manifest "$work/AndroidManifest.xml" --min-sdk-version 29 --target-sdk-version 35 --rename-manifest-package dev.thor.cartigantest --version-code 373 --version-name 0.0.3-alpha -A "$src/assets" -o "$work/app.apk" "$work/resources.zip"
find "$src/java" -name '*.java' > "$work/sources"
javac --release 17 -classpath "$android" -d "$work/classes" @"$work/sources"
jar cf "$work/classes.jar" -C "$work/classes" .
d8 --lib "$android" --min-api 29 --output "$work" "$work/classes.jar"
# Append the compiled program before alignment and signing.
python3 - "$work" <<'PYTHON'
from pathlib import Path
import sys, zipfile
work=Path(sys.argv[1])
with zipfile.ZipFile(work/'app.apk','a',compression=zipfile.ZIP_DEFLATED) as archive:
    for dex in sorted(work.glob('classes*.dex')):
        archive.write(dex,dex.name)
PYTHON
zipalign -f -P 16 4 "$work/app.apk" "$work/aligned.apk"
key="${CARTIGAN_TEST_KEY:-$out/debug.keystore}"
if [[ ! -f "$key" ]]; then
 umask 077
 keytool -genkeypair -keystore "$key" -alias androiddebugkey -storepass android -keypass android -keyalg RSA -keysize 2048 -validity 3650 -dname "CN=Android Debug,O=Android,C=US"
fi
apk="$out/Cartigan-R352-Test.apk"
apksigner sign --ks "$key" --ks-pass pass:android --out "$apk" "$work/aligned.apk"
apksigner verify --verbose "$apk"
zipalign -c -P 16 4 "$apk"
aapt dump badging "$apk" | head -n 7 || true
