# Cartigan for AYN Thor


Cartigan 0.0.8 Alpha (R366) updates 0.0.7 in place. Both builds use dev.thor.cartigan and the same signing certificate. The new version code is 387.

The rotating cartridge now has twelve individual contacts and a ribbed grip. The folder gains a recessed face and a moving highlight. Reversing a folder preserves its shape when the game grid differs from Home. Flicks brake before returning, count changes settle the caption and the companion shadow follows the floating case. Music and profile views gain a spindle, rotating edge reflections and a raised medal lens.

Our [software results](VERIFICATION.md) map 41 host tests to 32 acceptance items. The checklist has 90 prior checks and 63 open tasks. The Cocoon-inspired redesign remains open. Rapid navigation can stutter when first opening a folder in the browser preview. The APK has not been installed on a physical Thor.


[What changed](REVISION.md) · [Interactive checklist](checklist.html) · [Requirements](REQUIREMENTS.md) · [Test plan](QA.md) · [Release checks](REVIEW.md)

[Previous 0.0.7 APK](https://github.com/FateChopper/Cartigan/releases/download/v0.0.7-alpha/Cartigan-0.0.7-Alpha-R365.apk) · [Published Classic demo](https://fatechopper.github.io/Cartigan/play.html)

Install Cartigan alongside Alpha 0.0.3. Each app keeps its own settings. Future updates use the 0.0.5 signing certificate. Testing on a physical Thor remains open. Open **Cartigan** for 0.0.5 and **Cartigan Alpha** for 0.0.3. Use separate folders for writable profile data. There is no automatic migration.

## Software updates

In **Settings → System → Software updates**, compare the installed build with the latest published Alpha. **Check now** only checks. **Download update** verifies the APK. Choose **Install update** when ready. Android asks for confirmation. If you cancel, you can retry while the verified download remains available. Automatic downloads are optional.

## R365 · Classic lower screen

Classic keeps its four corner actions and separate shortcut dock. Solid folders have larger symbols, inset counters and a distinct 3DS silhouette. In the default 4 × 3 Pearl grid the floating tab repeats the folder name. Tap it or drag down to close.

[Implementation plan](IMPLEMENTATION.md) covers 63 open acceptance items. The next priority is the [Cocoon-inspired bottom-screen redesign](https://fatechopper.github.io/Cartigan/checklist.html#task-152). Open **Test R365** in [the checklist](checklist.html) to review the grid, grouping, transitions, shortcuts and physical controls. Expand **Implementation & checks** for the source file, procedure and evidence to record. Earlier backup IDs are preserved.

This build uses dev.thor.cartigan, code 386. Physical installation, input, display and audio still need a Thor.

## R364 · Saltglass

Classic remains the default. The folder has molded grip marks, darker counters and a revised landing synced to its sound. Details shows local cover art, hides private history and labels the cartridge return action. The Music room adds Saltglass, a two-part 6/8 score with a sailboat sleeve. Page, favorite and launch sounds have softer envelopes. Held navigation gets quieter while retaining tactile feedback. The standalone desktop preview adds a Music room shortcut and a remaining character count for session notes.

Tested on the host with Chromium, Firefox and Android build tools. The signed package uses dev.thor.cartigan, version code 385 and the 0.0.5 certificate. Physical Thor audio, input, display behavior and installation remain open.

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
bash tools/verify-preview.sh --previous /path/to/Cartigan-0.0.7-Alpha-R365.apk
```

This builds and inspects the unsigned package. For future releases pass the previous signed APK via `--previous`. Keep the package `dev.thor.cartigan`, increment the version code from 386, and use the same signing key. Use tags like `v0.0.8-alpha` and the exact asset name `Cartigan-0.0.8-Alpha-R366.apk`. Mark each Alpha as a GitHub prerelease. Keep signing credentials outside the source tree.
