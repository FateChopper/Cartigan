#!/bin/sh
# Builds a signed APK for 64-bit ARM into target/apk.
#
# Needs ANDROID_NDK_HOME, BUILD_TOOLS (a build-tools folder) and PLATFORM (a platforms folder).
# DISCORD_SDK can name Discord's Social SDK for Android (discord_partner_sdk.aar), which can't be in this repository.
# Without it, everything works except showing the game on Discord.
# KEYSTORE, KEY_ALIAS and KEY_PASS_FILE name the signing key. They never belong in this repository.
set -eu
cd "$(dirname "$0")"
here=$PWD
out=$here/../target/apk
version=${VERSION_NAME:-0.14.0}
code=${VERSION_CODE:-18}
export VERSION_CODE="$code" VERSION_NAME="$version"
rm -rf "$out"
mkdir -p "$out/classes" "$out/dex" "$out/lib/arm64-v8a" "$out/gen"

# CARTIGAN_QA=1 is set only by the QA build. It compiles the QA triggers, which release leaves out.
qa_features=""
if [ "${CARTIGAN_QA:-}" = 1 ]; then
    qa_features="--features qa"
fi
(cd .. && cargo ndk --target arm64-v8a --platform 29 build --release -p cartigan-android $qa_features) &
rust=$!
"$BUILD_TOOLS/aapt2" compile --dir res -o "$out/res.zip"
cp -r assets "$out/assets"
cp ../cartigan-ui/fonts/Title.ttf "$out/assets/"
# For what Java draws in the big themes, as named in over.rs.
for font in ChakraPetch-Bold Jersey10-Regular PatrickHand-Regular VT323-Regular ComicNeue-Bold Poppins-Medium Papercraft-Title Bangers-Regular \
    DMSerifDisplay-Regular Papercraft-Icons VarelaRound-Regular Hind-Regular Rajdhani-SemiBold FiraSans-Medium; do
    cp "../cartigan-ui/fonts/themes/$font.ttf" "$out/assets/"
done
# The word list asks for its credits wherever it goes.
cat ../cartigan-core/data/LICENSE.txt ../cartigan-core/data/SCOWL.txt > "$out/assets/words-license.txt"

sign() {
    "$BUILD_TOOLS/zipalign" -f -P 16 4 "$1" "$1.aligned"
    "$BUILD_TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-key-alias "$KEY_ALIAS" --ks-pass "file:$KEY_PASS_FILE" \
        --out "$2" "$1.aligned"
    rm -f "$1.aligned" "$2.idsig"
}

# The helper for the Thor's own settings travels inside. It is made for Android 5 on purpose.
mkdir -p "$out/below"
"$BUILD_TOOLS/aapt2" link -o "$out/below.zip" -I "$PLATFORM/android.jar" --manifest helper/AndroidManifest.xml \
    --min-sdk-version 22 --target-sdk-version 22 --version-code 3 --version-name 3
javac -Xlint:all,-deprecation,-options -Werror --release 8 -cp "$PLATFORM/android.jar" -d "$out/below" \
    helper/java/dev/thor/cartigan/below/*.java
"$BUILD_TOOLS/d8" --release --min-api 22 --lib "$PLATFORM/android.jar" --output "$out/below" \
    "$out"/below/dev/thor/cartigan/below/*.class
(cd "$out/below" && zip -q "$out/below.zip" classes.dex)
sign "$out/below.zip" "$out/assets/below.apk"

qa_java=""
manifest=AndroidManifest.xml
if [ "${CARTIGAN_QA:-}" = 1 ]; then
    sed 's#</application>#        <receiver android:name="dev.thor.cartigan.QaTriggers" android:exported="true">\n            <intent-filter>\n                <action android:name="dev.thor.cartigan.qa.SHOW" />\n            </intent-filter>\n        </receiver>\n    </application>#' AndroidManifest.xml > "$out/qa-manifest.xml"
    manifest="$out/qa-manifest.xml"
    grep -q QaTriggers "$manifest"
    qa_java="qa/java/dev/thor/cartigan/QaTriggers.java"
fi
"$BUILD_TOOLS/aapt2" link -o "$out/base.apk" -A "$out/assets" -I "$PLATFORM/android.jar" --manifest "$manifest" \
    --min-sdk-version 29 --target-sdk-version 35 --version-code "$code" --version-name "$version" \
    --java "$out/gen" "$out/res.zip"
javac_cp="$PLATFORM/android.jar"
window_jars=
fold_src=stub/dev/thor/cartigan/FoldPosture.java
if [ -n "${WINDOW_SDK:-}" ]; then
    if [ ! -d "$WINDOW_SDK" ]; then
        echo "WINDOW_SDK directory not found: $WINDOW_SDK" >&2
        exit 1
    fi
    for jar in "$WINDOW_SDK"/*.jar; do
        if [ ! -f "$jar" ]; then
            echo "WINDOW_SDK contains no .jar files: $WINDOW_SDK" >&2
            exit 1
        fi
        javac_cp="$javac_cp:$jar"
        window_jars="$window_jars $jar"
    done
    case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) javac_cp=$(cygpath -pw "$javac_cp") ;; esac
    fold_src=window/dev/thor/cartigan/FoldPosture.java
fi
javac -Xlint:all,-deprecation,-options -Werror --release 17 -cp "$javac_cp" -d "$out/classes" \
    java/dev/thor/cartigan/*.java "$fold_src" $qa_java
discord=
if [ -n "${DISCORD_SDK:-}" ]; then
    unzip -q "$DISCORD_SDK" 'libs/*' 'jni/arm64-v8a/*' -d "$out/discord"
    cp "$out/discord/jni/arm64-v8a/libdiscord_partner_sdk.so" "$out/lib/arm64-v8a/"
    discord="$out/discord/libs/discord_partner_sdk.jar $out/discord/libs/libwebrtc.jar"
fi
# One archive, so d8 sees every class at once: find -exec splits long lists into batches, and an
# inner class then misses its nest host.
rm -f "$out/classes.jar"
(cd "$out/classes" && zip -q -r "$out/classes.jar" .)
# shellcheck disable=SC2086
"$BUILD_TOOLS/d8" --release --min-api 29 --lib "$PLATFORM/android.jar" \
    --output "$out/dex" $discord $window_jars "$out/classes.jar"
wait $rust

cp ../target/aarch64-linux-android/release/libcartigan_android.so "$out/lib/arm64-v8a/"
"$(ls -d "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin)/llvm-strip" "$out/lib/arm64-v8a/libcartigan_android.so"
cp "$out/base.apk" "$out/unsigned.apk"
(cd "$out/dex" && zip -q "$out/unsigned.apk" classes*.dex)
# Stored, not compressed, so Android maps the library straight from the APK.
(cd "$out" && zip -q -0 unsigned.apk lib/arm64-v8a/*.so)
sign "$out/unsigned.apk" "$out/cartigan-$version.apk"
"$BUILD_TOOLS/apksigner" verify --verbose "$out/cartigan-$version.apk"
