# Cartigan for AYN Thor

**Alpha 0.0.5 · R356 · Development only**

[What changed](REVISION.md) · [Interactive checklist](checklist.html) · [Requirements](REQUIREMENTS.md) · [Test plan](QA.md) · [Release checks](REVIEW.md)

Cartigan is an Android launcher for the two screens of the AYN Thor. This development branch adds offline PDF game manuals, improves the dock and addresses late AYN, keyboard and volume events. The [0.0.4 update candidate](https://github.com/FateChopper/Cartigan/tree/build/alpha-004-r355) remains separate from this work. No 0.0.5 APK has been released.

**Keep [Alpha 0.0.3](https://github.com/FateChopper/Cartigan/releases/tag/v0.0.3) installed.** The separate Test and Review downloads use different app storage. This branch retains the original Alpha identity. An installable update still requires the original signing key. If Android offers to install a separate app, cancel and keep your current app and data.

## Software updates

In **Settings → System → Software updates**, compare the installed build with the latest published Alpha. **Check now** only checks. **Download update** verifies the APK. Choose **Install update** when ready. Android asks for confirmation. If you cancel, you can retry while the verified download remains available. Automatic downloads are optional.

## Try it

- In a title’s details, choose **Game manual → Choose PDF**. During play, open **Quick → Game manual** below. Swipe to turn, double tap to zoom, then drag to read. Double tap again to fit the page. Each title and profile has its own private copy up to 32 MiB. Removing the copy leaves the original untouched.

- Select **Browser** on Home. Move one finger on the lower screen, tap to click and scroll with two fingers. Choose **Address** to type a URL.
- In a game’s details, select **Turn cartridge** on a paired display. Under **Companion style**, try **Start in OLED black**. Tap the lower display to wake it.
- During a game that uses the upper screen, open **Quick → Game notes** on the lower screen.
- Open **Settings → Games → Scrape** to rank sources and manage artwork searches.

Open the checklist in a browser and select **Review latest** for R356 checks or **Thor tests first** for the hardware checks. Import an earlier checklist backup to retain notes. The standalone HTML demo uses simulated data.

## Check the update

Use Linux, JDK 17, Android SDK platform 35 with Build Tools 35.0.0, Python 3.9+, Node.js and npm. Set JAVA_HOME and ANDROID_HOME.

```sh
npm ci --prefix tools
bash tools/verify-preview.sh
```

This checks the signed R352 APK from GitHub, compiles Alpha and inspects the package, version, services, updater and assets. It discards the unsigned candidate. No private key is needed. The standalone HTML previews stay in build/web.

## Sign on the original build computer

Only the owner of the R352 keystore can produce an installable update. Keep that file on the original computer. The default is build/preview.keystore. For a separate checkout, set CARTIGAN_ALPHA_KEY to its existing local path. The previous CARTIGAN_TEST_KEY setting also works. Run `bash tools/release.sh --check-key` to check a local candidate offline with only Python and a JDK. The release tool checks the public certificate before building and verifies the signed APK again before saving it.

```sh
bash tools/release.sh
```

For an offline check, pass `--previous /path/to/Cartigan-0.0.3-Alpha-R352.apk`. For later versions pass the latest signed Alpha APK. A missing or different key stops the build. Never upload a keystore or a password.

R356 is for development. Before release, confirm that the signed build upgrades the preceding Alpha in place, preserving settings, library access and notes. Keep Test and Review APKs off the Alpha feed.

## License

Cartigan code is available under the [MIT License](LICENSE). Nunito is distributed under the [SIL Open Font License](FONT-LICENSE.txt).
