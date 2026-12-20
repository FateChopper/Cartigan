#!/usr/bin/env bash
# Usage: tools/release.sh [--same-signer path/to/previous-test.apk]
# Set CARTIGAN_TEST_KEY to reuse a private test key across workspaces.
set -euo pipefail

fail() { printf '%s\n' "$1" >&2; exit 1; }
tool_root() {
  local bin
  bin=$(command -v "$1") || fail "Set $2 or put $1 on PATH."
  realpath "$(dirname "$(realpath "$bin")")/$3"
}

previous=()
if (( $# )); then
  [[ $# == 2 && $1 == --same-signer && -f $2 ]] ||
    fail "Usage: $0 [--same-signer path/to/previous-test.apk]"
  previous=(--same-signer "$(realpath "$2")")
fi
if [[ -n ${CARTIGAN_TEST_KEY:-} ]]; then
  [[ -f $CARTIGAN_TEST_KEY ]] || fail 'CARTIGAN_TEST_KEY must point to an existing test keystore.'
  CARTIGAN_TEST_KEY=$(realpath "$CARTIGAN_TEST_KEY")
fi

JAVA_HOME=${JAVA_HOME:-$(tool_root javac JAVA_HOME ..)}
ANDROID_HOME=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$(tool_root aapt2 ANDROID_HOME ../..)}}
export JAVA_HOME ANDROID_HOME
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/build-tools/35.0.0:$PATH"
[[ -f $ANDROID_HOME/platforms/android-35/android.jar ]] || fail 'Install Android SDK platform 35.'

cd "$(dirname "$0")/.."
revision=$(sed -nE "s/^[[:space:]]*versionName[[:space:]]+['\"]([0-9]+)\..*/\1/p" app/build.gradle)
[[ $revision =~ ^[0-9]+$ ]] || fail 'Expected a numeric major version in app/build.gradle.'
name="Cartigan-R$revision"
mkdir -p build/release
out=$(mktemp -d "$PWD/build/release/R$revision-XXXXXX")
trap 'rm -rf -- "$out"' EXIT

python3 tools/export.py "$out"
python3 tests/offline_assets.py "$out"
node tests/frontend.cjs "$out/$name-Preview.html"

# Copy only the APK. The test keystore and signing sidecars stay outside the release.
bash tools/build-debug.sh
apk="$name-Test.apk"
cp "build/$apk" "$out/$apk"
python3 tests/apk_verify.py . "$out/$apk" --require-sdk "${previous[@]}"
trap - EXIT
printf 'Verified release in %s\n' "$out"
