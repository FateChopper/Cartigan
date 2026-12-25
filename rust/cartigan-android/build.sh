#!/bin/sh
# Builds a signed APK for 64-bit ARM into target/apk.
#
# Needs ANDROID_NDK_HOME, BUILD_TOOLS (a build-tools folder) and PLATFORM (a platforms folder).
# KEYSTORE, KEY_ALIAS and KEY_PASS_FILE name the signing key. They never belong in this repository.
set -eu
cd "$(dirname "$0")"
here=$PWD
out=$here/../target/apk
version=${VERSION_NAME:-0.13.2}
code=${VERSION_CODE:-17}
export VERSION_CODE="$code" VERSION_NAME="$version"
rm -rf "$out"
mkdir -p "$out/classes" "$out/dex" "$out/lib/arm64-v8a" "$out/gen"

(cd .. && cargo ndk --target arm64-v8a --platform 29 build --release -p cartigan-android) &
rust=$!
"$BUILD_TOOLS/aapt2" compile --dir res -o "$out/res.zip"
cp -r assets "$out/assets"
cp ../cartigan-ui/fonts/Nunito-Bold.ttf "$out/assets/"

sign() {
    "$BUILD_TOOLS/zipalign" -f -P 16 4 "$1" "$1.aligned"
    "$BUILD_TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-key-alias "$KEY_ALIAS" --ks-pass "file:$KEY_PASS_FILE" \
        --out "$2" "$1.aligned"
    rm -f "$1.aligned" "$2.idsig"
}

# The helper for the volume of the lower screen travels inside. It is made for Android 5 on purpose.
mkdir -p "$out/below"
"$BUILD_TOOLS/aapt2" link -o "$out/below.zip" -I "$PLATFORM/android.jar" --manifest helper/AndroidManifest.xml \
    --min-sdk-version 22 --target-sdk-version 22 --version-code 1 --version-name 1
javac -Xlint:all,-deprecation,-options -Werror --release 8 -cp "$PLATFORM/android.jar" -d "$out/below" \
    helper/java/dev/thor/cartigan/below/*.java
"$BUILD_TOOLS/d8" --release --min-api 22 --lib "$PLATFORM/android.jar" --output "$out/below" \
    "$out"/below/dev/thor/cartigan/below/*.class
(cd "$out/below" && zip -q "$out/below.zip" classes.dex)
sign "$out/below.zip" "$out/assets/below.apk"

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
sign "$out/unsigned.apk" "$out/cartigan-$version.apk"
"$BUILD_TOOLS/apksigner" verify --verbose "$out/cartigan-$version.apk"
