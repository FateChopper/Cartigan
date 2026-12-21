# Cartigan for AYN Thor

**0.0.3 Alpha · R352** &nbsp; [Download the APK](https://github.com/FateChopper/Cartigan/releases/download/v0.0.3/Cartigan-0.0.3-Alpha-R352.apk) · [Release notes](https://github.com/FateChopper/Cartigan/releases/tag/v0.0.3) · [Checklist](REQUIREMENTS.md)

Cartigan is an Android launcher for the two screens of the AYN Thor. Browse system folders and animated cartridges on the touch screen while the upper display shows your selection. Turn off wallpaper motion independently, or listen to the new Harbor Lights and Bamboo Rain arrangements.

[Try the dual-screen demo](https://fatechopper.github.io/Cartigan/play.html) · [Open the interactive checklist](https://fatechopper.github.io/Cartigan/checklist.html)

## R362 browser preview

[Open Classic](https://fatechopper.github.io/Cartigan/play.html) · [Download the preview source](https://github.com/FateChopper/Cartigan/raw/main/Cartigan-R362-Source.zip) · [Review the browser checks](https://fatechopper.github.io/Cartigan/checklist.html)

Classic opens with color-coded folders. Use the arrow keys to select a folder, Enter to open it and Escape to go back. Move down from the last row for the four shortcuts. On a phone, use the gamepad icon to switch to Showcase and try the 30-second Tropic Rally demo.

The archive contains the frontend snapshot, tests, build instructions and a patch for the R356 development branch. This browser update leaves the Android download unchanged. Hardware testing is still open.

## Changes in 0.0.3

The Quick panel now reserves space for each icon and highlights the selected control on older WebViews. A compact layout keeps both the title and status inside each row.

Press Left from any control on the wide Quick panel. Return with Right, A or Start. Switching between Connections, Console and Library through the side menu restores the row in each group until you close Quick. L and R still switch groups at the same row.

## Try it

1. Download the APK on Android 10 or later. Keep your usual Home app installed and back up any existing SD card profile before testing.
2. Open **Cartigan Alpha**. Pick a folder of your own games and choose an installed emulator. No games or emulators are included.
3. Use the D-pad to move, A to open and B to go back. Drag the large cartridge to rotate it.
4. Under **Settings → System → Software updates**, check for a newer alpha or switch off daily checks. Home checks GitHub once a day by default and downloads eligible updates. Cartigan verifies the APK and Android asks before installation.

Cartigan requests up to 120 Hz on each panel when Android offers that mode. Check **Settings → System → Displays & controls → Display report**. Real Thor frame pacing, HDMI and live upgrades still need device testing.

## Build locally

Unpack [the source archive](https://github.com/FateChopper/Cartigan/releases/download/v0.0.3/Cartigan-0.0.3-Source.zip) in an empty directory. Use a Linux shell, JDK 17, Android SDK platform 35 and Build Tools 35.0.0, Python 3, Node.js and npm. Set JAVA_HOME and ANDROID_HOME, then run from the project root.

```sh
npm ci --prefix tools
python3 tools/build-preview.py
```

The build creates a local signing key and verifies the package. A local build cannot update the published APK with a different key. Use a separate device or emulator for development. See [QA](QA.md) for the release checks.

## License

Cartigan code is available under the [MIT License](LICENSE). Nunito is distributed under the [SIL Open Font License](FONT-LICENSE.txt).
