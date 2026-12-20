# Checking Home on Android

## Evidence from the alpha lab

Both earlier guests used software CPU translation. On Android 13, the standalone offline page and Cartigan R112 exited in the same WebView 101.0.4951.61 renderer build, at offset `0x17b026d`. On Android 15, R113 encountered SIGTRAP in WebView 124.0.6367.219 at `0x17971cc` while system components also stalled. R130 upgraded successfully in that guest. The native Console controls and Keyboard menus opened. A first-run system overlay interrupted the typing check. Full Home startup remains unverified.

These observations point first to the guest or its provider. The Android 13 control reproduces the fault without Cartigan content. A common root cause across provider versions is unproven. Chromium can [issue an explicit trap on x86](https://chromium.googlesource.com/chromium/src/+/HEAD/base/immediate_crash.h). A raw offset without the matching symbols and preceding diagnostics cannot identify which check failed. Neither a memory shortage nor a specific unsupported CPU instruction was established.

Android documents [software CPU emulation as unsupported](https://developer.android.com/studio/run/emulator-commandline) and distinguishes [CPU acceleration from graphics rendering](https://developer.android.com/studio/run/emulator-acceleration). The old guests used SwiftShader graphics and no KVM. For the next comparison, keep SwiftShader, require KVM and record the actual provider. This workspace exposed no KVM device during the investigation.

## Current release comparison

The historical VM kit pins old APKs and includes references to archived observations omitted from source distributions. The current preparation script validates the six required kit sources against the original manifest, plus the matching release receipt, APK contents, SDK checks and signing certificate. It creates a new directory containing just the control, one signed candidate and test scripts. It never starts ADB or a VM.

From an extracted signed source release, with Python 3.9+, JDK 17 and Android Build Tools 35.0.0 on PATH, run the following with the corresponding APK and a new directory.

```sh
python3 -B tests/vm_preflight.py "$APK"
python3 -B tools/prepare_vm.py "$APK" "$STAGE"
```

The separate lab command requires an isolated Linux x86-64 test host with usable KVM, a clean local ADB server and no personal devices attached. Set JAVA_HOME and ANDROID_HOME. Preinstall the Android emulator, platform-tools, Android 35 platform, Build Tools 35.0.0 and an API 35 default x86-64 system image. The lab uses a random new AVD, requires CPU acceleration and refuses to install missing SDK packages. No first-run settings or Android defaults are changed.

```sh
"$ANDROID_HOME/emulator/emulator" -accel-check
bash "$STAGE/compare.sh"
```

- First require the independent control to finish its page, run JavaScript and signal visual readiness. On failure the comparison stops before installing Cartigan.
- With a passing control, verify the installed package digest and use the expected foreground activity, Home text, Settings, Quick and return navigation to assess the launcher. A recovery panel alone cannot pass. An Android tip, lost foreground or unavailable accessibility tree can interrupt verification. Inspect the private logs before classifying such a result.
- Keep raw diagnostics local. Compare the provider, guest image, host acceleration, display geometry and control log before attributing a failure to Cartigan. Compare cold and warm starts separately. This single-display check cannot verify the Thor’s paired panels or physical controls.

Android’s [WebView recovery guidance](https://developer.android.com/develop/ui/views/layout/webapps/managing-webview) supports retaining the native fallback and removing failed WebViews before retry. Cartigan already handles renderer loss and waits for a committed library frame. Keep retry deliberate and avoid a repeated crash loop.
