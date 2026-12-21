# Cartigan for AYN Thor

[Download the R370 APK](https://fatechopper.github.io/Cartigan/downloads/Cartigan-0.0.9-Alpha-R370.apk) · [Play in your browser](https://fatechopper.github.io/Cartigan/play.html?rev=370-883590a6) · [Compare revisions](https://fatechopper.github.io/Cartigan/progress/) · [Get the source](downloads/Cartigan-R370-Source.zip)

![Classic launcher with the game library above the folder grid](progress/classic370.webp)

Cartigan is a dual-screen Android home launcher. Browse games and media on one display while the other shows the selected cartridge or cover. Classic is the default. Try the keyboard, touch controls or a gamepad in the web preview.

## Android download

**R370 · 0.0.9 Alpha · version code 391** is a signed development update. It uses the same package and signing certificate as R366. Keep your existing home app available during setup. The app targets Android 8 and later and requires a functioning WebView to show the full interface. The Android 10 emulator rendered separate panels with a 1240 × 1080 secondary display. Physical Thor validation is pending. [Verify the APK checksum](downloads/Cartigan-0.0.9-Alpha-R370.apk.sha256).

The [previous tagged release](https://github.com/FateChopper/Cartigan/releases/tag/v0.0.8-alpha) remains available. A direct development download does not constitute a new tagged release.

## What's in R370

- Browse Grid, Vertical, Horizontal, XMB and Physical views. Change the case finish or the paired wallpaper and glass controls.
- Use a local soundtrack, preview selected Cocoon theme settings or import [custom system definitions](SYSTEM_DEFINITIONS.md).
- Read local ES-DE metadata, M3U playlists and optional RomM and S3 catalog exports.

## Build the offline preview

Extract [Cartigan-R370-Source.zip](downloads/Cartigan-R370-Source.zip). In the Cartigan folder use Python 3.10 or newer, Node.js and npm.

```sh
npm ci --prefix tools
export NODE_PATH="$PWD/tools/node_modules"
python3 tools/export.py build/web
```

Open `build/web/Cartigan-R370-Dual.html` in Chromium. Use the arrow keys and Enter to select, Escape to go back and W to swap the panels.

For browser checks, install Playwright in a Python virtual environment, then run the following commands.

```sh
python3 -m pip install playwright
python3 -m playwright install chromium
python3 tools/check-preview.py --preview-dir build/web
```

For Android builds use a JDK, Android SDK platform 35 and Build Tools 35.0.0. Set `ANDROID_HOME` to the SDK directory. Run `python3 tools/build-preview.py --check-only` to compile and inspect the Android bundle. The source archive excludes signing material.

[Changelog](REVISION.md) · [Testing](VERIFICATION.md) · [Acceptance](ACCEPTANCE.md) · [Checklist](https://fatechopper.github.io/Cartigan/checklist.html) · [Requirements](REQUIREMENTS.md)
