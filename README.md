# Cartigan for AYN Thor

**Alpha 0.0.5 · R363 · Official Alpha**

[What changed](REVISION.md) · [Interactive checklist](checklist.html) · [Requirements](REQUIREMENTS.md) · [Test plan](QA.md) · [Release checks](REVIEW.md)

[Download the Android APK](https://github.com/FateChopper/Cartigan/releases/download/v0.0.5-alpha/Cartigan-0.0.5-Alpha-R363.apk) · [Try Classic](https://fatechopper.github.io/Cartigan/play.html)

Install Cartigan alongside Alpha 0.0.3. Each app keeps its own settings. Future updates use the 0.0.5 signing certificate. Testing on a physical Thor remains open. Open **Cartigan** for 0.0.5 and **Cartigan Alpha** for 0.0.3. Use separate folders for writable profile data. There is no automatic migration.

## Software updates

In **Settings → System → Software updates**, compare the installed build with the latest published Alpha. **Check now** only checks. **Download update** verifies the APK. Choose **Install update** when ready. Android asks for confirmation. If you cancel, you can retry while the verified download remains available. Automatic downloads are optional.

## R363 · Classic folders

Classic is the default. The open drawer carries the selected folder color and shows a close indicator. Press Escape or B to return to the selected folder. The browser companion hides the note on idle and preserves the text for the current session. In the checklist select **Release checks** for the four distribution tasks or **With notes** to revisit earlier findings.

Only publish in-place Alpha updates with the 0.0.5 certificate. Do not generate another key, change the application ID, or publish separate Test or Review packages. This source archive contains no signing material or installable APK.

## Try it

- In a title’s details, choose **Game manual → Choose PDF**. During play, open **Quick → Game manual** below. Swipe to turn, double tap to zoom, then drag to read. Double tap again to fit the page. Each title and profile has its own private copy up to 32 MiB. Removing the copy leaves the original untouched.

- Select **Browser** on Home. Move one finger on the lower screen, tap to click and scroll with two fingers. Choose **Address** to type a URL.
- In a game’s details, select **Turn cartridge** on a paired display. Under **Companion style**, try **Start in OLED black**. Tap the lower display to wake it.
- During a game that uses the upper screen, open **Quick → Game notes** on the lower screen.
- Open **Settings → Games → Scrape** to rank sources and manage artwork searches.

Open the checklist in a browser and select **Review R363** for R363 checks or **Thor tests first** for the hardware checks. Import an earlier checklist backup to retain notes. The standalone HTML demo uses simulated data.

## Check the update

Use Linux, JDK 17, Android SDK platform 35 with Build Tools 35.0.0, Python 3.9+, Node.js and npm. Set JAVA_HOME and ANDROID_HOME.

```sh
npm ci --prefix tools
bash tools/verify-preview.sh
```

This builds and inspects the unsigned package. For future releases pass the previous signed APK via `--previous`. Keep the package `dev.thor.cartigan`, increment the version code from 384, and use the same signing key. Use tags like `v0.0.6-alpha` and the exact asset name `Cartigan-0.0.6-Alpha-R364.apk`. Mark each Alpha as a GitHub prerelease. Keep signing credentials outside the source tree.
