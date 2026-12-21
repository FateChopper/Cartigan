#!/usr/bin/env bash
# This test owns the entire emulator, including its user data and audio settings.
set -Eeuo pipefail
if [[ $GITHUB_ACTIONS != true || $RUNNER_ENVIRONMENT != github-hosted ||
      $GITHUB_REPOSITORY != FateChopper/Cartigan || $RUNNER_OS != Linux ||
      $GITHUB_REF != refs/heads/build/alpha-005-r356 ]]; then
  echo 'Requires the dedicated disposable GitHub-hosted Android runner.' >&2
  exit 1
fi
umask 077
lab=$(mktemp -d "$RUNNER_TEMP/cartigan-vm.XXXXXXXX")
export ANDROID_AVD_HOME="$lab/avd"
export PATH="$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools:$ANDROID_HOME/build-tools/35.0.0:$PATH"
android="$ANDROID_HOME/platforms/android-35/android.jar"
probe=dev.thor.cartiganvmprobe
target=dev.thor.cartiganpreview316
device() { timeout 180 adb -s emulator-5554 "$@"; }

pid=
logger=
cleanup() {
  result=$?
  trap - EXIT ERR
  if [[ -n $logger ]]; then kill "$logger" 2>/dev/null || true; fi
  if [[ -n $pid ]] && kill -0 "$pid" 2>/dev/null; then
    if (( result != 0 )); then
      if [[ -f $lab/guest.log ]]; then tail -32 "$lab/guest.log"; fi
      timeout 8 adb -s emulator-5554 logcat -d -b crash | tail -60 || true
    fi
    kill "$pid" 2>/dev/null || true
  fi
  if (( result != 0 )) && [[ -f $lab/emulator.log ]]; then tail -32 "$lab/emulator.log"; fi
  rm -rf -- "$lab"
  exit "$result"
}
trap cleanup EXIT
trap 'echo "Android test failed at run.sh line $LINENO" >&2' ERR
adb start-server
[[ -z $(adb devices | tail -n +2) ]] || { echo "Expected an empty runner"; exit 1; }
mkdir "$ANDROID_AVD_HOME"
echo no | avdmanager create avd -n cartigan -k 'system-images;android-35;default;x86_64'
config="$ANDROID_AVD_HOME/cartigan.avd/config.ini"
sed -i -E '/^(hw.lcd.(width|height|density)|hw.keyboard|hw.ramSize)[[:space:]]*=/d' "$config"
cat >> "$config" <<'END'
hw.lcd.width=540
hw.lcd.height=960
hw.lcd.density=160
hw.keyboard=no
hw.ramSize=3072
END
emulator -avd cartigan -port 5554 -accel on -no-window -no-snapshot -no-audio \
  -no-boot-anim -camera-front none -camera-back none -gpu swiftshader -feature -Vulkan \
  -cores 2 -memory 3072 -no-metrics > "$lab/emulator.log" 2>&1 &
pid=$!

echo "Assembling R355 and R356 and compiling the test APK"
python3 tests/androidvm/stage.py "$lab"
find app/src/main/java -name '*.java' > "$lab/sources"
javac --release 17 -classpath "$android" -d "$lab/app" @"$lab/sources"
jar cf "$lab/compile-only.jar" -C "$lab/app" .
javac --release 17 -classpath "$android:$lab/compile-only.jar" -d "$lab/probe" tests/androidvm/*.java
jar cf "$lab/probe.jar" -C "$lab/probe" .
mkdir "$lab/dex"
d8 --lib "$android" --classpath "$lab/compile-only.jar" --min-api 29 --output "$lab/dex" "$lab/probe.jar"
aapt2 link -I "$android" --manifest tests/androidvm/AndroidManifest.xml --min-sdk-version 29 \
  --target-sdk-version 35 --version-code 1 --version-name 1 -o "$lab/raw.apk"
(cd "$lab/dex" && zip -q -0 "$lab/raw.apk" classes.dex)
zipalign -f -P 16 4 "$lab/raw.apk" "$lab/probe-unsigned.apk"

# A single throwaway identity only for this two-install test. No release credentials.
export VM_SIGN_PASS=$(openssl rand -hex 24)
keytool -genkeypair -keystore "$lab/test.p12" -storepass:env VM_SIGN_PASS -storetype PKCS12 \
  -alias lab -dname "CN=Disposable Cartigan VM only" -validity 1 -keyalg RSA -keysize 3072
sign_for_vm() {
  apksigner sign --ks "$lab/test.p12" --ks-pass env:VM_SIGN_PASS --out "$lab/$2.apk" "$1"
}
for rev in 355 356; do sign_for_vm "$lab/$rev/build/unsigned.apk" "$rev"; done
sign_for_vm "$lab/probe-unsigned.apk" probe
unset VM_SIGN_PASS
rm "$lab/test.p12"

kill -0 "$pid"
timeout 120 adb -s emulator-5554 wait-for-device
end=$((SECONDS+150))
until [[ $(device shell getprop sys.boot_completed) == 1 ]]; do
  (( SECONDS < end )) || { echo 'Boot timed out'; exit 1; }
  sleep 2
done
echo "Checking emulator identity"
device emu avd name | tr -d '\r' | grep -Fx cartigan
[[ $(device shell getprop ro.boot.qemu) == 1 || $(device shell getprop ro.kernel.qemu) == 1 ]]
[[ $(device shell getprop ro.build.version.sdk) == 35 ]]
device shell cmd connectivity airplane-mode enable
device shell svc wifi disable
device shell svc data disable
# Avoid the stock first-use fullscreen tutorial and screen-off timeout
# obscuring Cartigan. Only after the isolated guest identity is verified.
device shell settings put secure immersive_mode_confirmations confirmed
device shell settings put system screen_off_timeout 600000
device shell wm user-rotation lock 1
device shell input keyevent KEYCODE_WAKEUP
device shell wm dismiss-keyguard
echo "API 35 guest ready"
adb -s emulator-5554 logcat -v brief -s ActivityTaskManager:I WebViewFactory:I AndroidRuntime:E \
  CartiganVM:I chromium:E ActivityManager:W > "$lab/guest.log" 2>&1 &
logger=$!

exercise() {
  local check
  device shell am instrument -w -e revision "$1" "$probe/dev.thor.home.Check" > "$lab/log-$1" &
  check=$!
  while kill -0 "$check" 2>/dev/null; do
    sleep 5
    if kill -0 "$check" 2>/dev/null; then
      timeout 5 adb -s emulator-5554 shell dumpsys window displays | grep -E 'mCurrentFocus|mFocusedApp' >> "$lab/focus-$1" || true
    fi
  done
  wait "$check" || return 1
  cat "$lab/log-$1"
  if [[ -f $lab/focus-$1 ]]; then sort -u "$lab/focus-$1" | head -10; fi
  grep -q "CARTIGAN_VM_OK R$1" "$lab/log-$1"
}

check_ime() {
  local service="$target/dev.thor.home.CartiganIme" status end tapped=false since
  since=$(device shell date +%s.000)
  device shell ime enable "$service"
  device shell ime set "$service"
  [[ $(device shell settings get secure default_input_method) == "$service" ]] || return 1
  device shell am start -W -n "$probe/dev.thor.home.TypingActivity"
  end=$((SECONDS+65))
  while (( SECONDS < end )); do
    status=$(device logcat -d -v raw -t "$since" -s CartiganTyping:I | tail -1)
    if [[ $status == FAIL_* ]]; then echo "$status"; return 1; fi
    if [[ $status == PASS && $tapped == true ]]; then
      echo "PASS Android IME held open after editor restarts and received keycap tap"
      return 0
    fi
    if [[ $tapped == false && $status =~ ^TAP\ ([0-9]+)\ ([0-9]+)$ ]]; then
      device shell input tap "${BASH_REMATCH[1]}" "${BASH_REMATCH[2]}"
      tapped=true
    fi
    sleep 1
  done
  echo "IME check timed out, tapped=$tapped"
  return 1
}

device install --no-incremental "$lab/355.apk"
device install --no-incremental "$lab/probe.apk"
# Check the Android keyboard in a different process before starting Home.
failed=false
check_ime || failed=true
device shell ime reset
exercise 355 || failed=true
device install --no-incremental -r "$lab/356.apk"
exercise 356 || failed=true
check_ime
[[ $failed == false ]]
