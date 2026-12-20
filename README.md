# Cartigan for AYN Thor

**0.0.4 Alpha · R355 · Cartigan Test**

[What changed](REVISION.md) · [Interactive checklist](checklist.html) · [Requirements](REQUIREMENTS.md) · [Test plan](QA.md) · [Release checks](REVIEW.md)

Cartigan is an Android launcher for the two screens of the AYN Thor. This reconstructed test build combines R354’s browser touchpad, upper-screen AYN shortcut, keyboard and volume changes with R355’s game notes, OLED black option, reversible cartridges, Peanuts Native links and artwork controls. The next iteration is reserved for 0.0.5.

**Keep your installed Alpha or Review app.** Cartigan Test uses its own Android package and storage. The original signing keys were unavailable for this rebuild. Cartigan Test cannot update [Alpha 0.0.3](https://github.com/FateChopper/Cartigan/releases/tag/v0.0.3) or Review R353 and R354. It has no automatic update channel. If you use SD storage, select a separate test folder. No games, emulators or account credentials are included.

## Try it

- Select **Browser** on Home. Move one finger on the lower screen, tap to click and scroll with two fingers. Choose **Address** to type a URL.
- In a game’s details, select **Turn cartridge** on a paired display. Under **Companion style**, try **Start in OLED black**. Tap the lower display to wake it.
- During a game that uses the upper screen, open **Quick → Game notes** on the lower screen.
- Open **Settings → Games → Scrape** to rank sources and manage artwork searches.

Open the checklist in a browser and select **Review latest** for R355 checks or **Thor tests first** for the hardware checks. Import an earlier checklist backup to retain notes. The standalone HTML demo uses simulated data.

## Build locally

Use Linux, JDK 17, Android SDK platform 35 and Build Tools 35.0.0, Python 3, Node.js and npm. Set `JAVA_HOME` and `ANDROID_HOME`. From the source directory, run

```sh
npm ci --prefix tools
python3 tools/export.py
bash tools/build-debug.sh
```

The script creates a local test key on its first run. It writes `build/Cartigan-R355-Test.apk`. The two offline previews are in `build/web/`. Keep the signing key private. A fresh test certificate cannot replace a previously installed test app signed with another key.

## License

Cartigan code is available under the [MIT License](LICENSE). Nunito is distributed under the [SIL Open Font License](FONT-LICENSE.txt).
