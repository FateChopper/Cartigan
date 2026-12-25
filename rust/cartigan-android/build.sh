#!/bin/sh
# Builds a signed APK for 64-bit ARM into target/apk.
#
# Needs ANDROID_NDK_HOME, BUILD_TOOLS (a build-tools folder) and PLATFORM (a platforms folder).
# KEYSTORE, KEY_ALIAS and KEY_PASS_FILE name the signing key. They never belong in this repository.
set -eu
cd "$(dirname "$0")"
here=$PWD
out=$here/../target/apk
version=${VERSION_NAME:-0.13.0}
code=${VERSION_CODE:-15}
export VERSION_CODE="$code"
rm -rf "$out"
mkdir -p "$out/classes" "$out/dex" "$out/lib/arm64-v8a" "$out/gen"

(cd .. && cargo ndk --target arm64-v8a --platform 29 build --release -p cartigan-android) &
rust=$!
"$BUILD_TOOLS/aapt2" compile --dir res -o "$out/res.zip"
cp -r assets "$out/assets"
cp ../cartigan-ui/fonts/Nunito-Bold.ttf "$out/assets/"
"$BUILD_TOOLS/aapt2" link -o "$out/base.apk" -A "$out/assets" -I "$PLATFORM/android.jar" --manifest AndroidManifest.xml \
    --min-sdk-version 29 --target-sdk-version 35 --version-code "$code" --version-name "$version" \
    --java "$out/gen" "$out/res.zip"
javac -Xlint:all,-deprecation,-options -Werror --release 17 -cp "$PLATFORM/android.jar" -d "$out/classes" \
    java/dev/thor/cartigan/*.java
find "$out/classes" -name '*.class' -exec "$BUILD_TOOLS/d8" --release --min-api 29 --lib "$PLATFORM/android.jar" \
    --output "$out/dex" {} +
wait $rust

cp ../target/aarch64-linux-android/release/libcartigan_android.so "$out/lib/arm64-v8a/"
"$(ls -d "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin)/llvm-strip" "$out/lib/arm64-v8a/libcartigan_android.so"
cp "$out/base.apk" "$out/unsigned.apk"
(cd "$out/dex" && zip -q "$out/unsigned.apk" classes.dex)
# Stored, not compressed, so Android maps the library straight from the APK.
(cd "$out" && zip -q -0 unsigned.apk lib/arm64-v8a/libcartigan_android.so)
"$BUILD_TOOLS/zipalign" -f -P 16 4 "$out/unsigned.apk" "$out/aligned.apk"
"$BUILD_TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-key-alias "$KEY_ALIAS" --ks-pass "file:$KEY_PASS_FILE" \
    --out "$out/cartigan-$version.apk" "$out/aligned.apk"
"$BUILD_TOOLS/apksigner" verify --verbose "$out/cartigan-$version.apk"
