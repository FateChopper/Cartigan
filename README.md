<div align="center">

# Cartigan

**A 3DS-style Android front end for your emulators, written in Rust and built for dual-screen handhelds like the AYN Thor.**

[![Latest release](https://img.shields.io/github/v/release/FateChopper/Cartigan?label=latest%20release&color=8a5cf6)](https://github.com/FateChopper/Cartigan/releases/latest) [![Downloads](https://img.shields.io/github/downloads/FateChopper/Cartigan/total?label=downloads&color=3b82f6)](https://github.com/FateChopper/Cartigan/releases) [![License: MIT](https://img.shields.io/github/license/FateChopper/Cartigan?label=license&color=22c55e)](LICENSE) ![Platform: Android](https://img.shields.io/badge/platform-Android%2010%2B-3DDC84?logo=android&logoColor=white) ![Built with Rust](https://img.shields.io/badge/built%20with-Rust-dea584?logo=rust&logoColor=white)

<img src="docs/images/hero-home.png" alt="Cartigan 0.44.0 on an AYN Thor in the Nightdrive theme: the selected game on the top screen, the Home folder grid on the bottom screen" width="640">

<sub>Cartigan 0.44.0 on a real AYN Thor, Nightdrive theme. Top screen above, bottom screen below.</sub>

</div>

## Contents

- [Download](#download)
- [What's new in 0.44.0](#whats-new-in-0440)
- [Features](#features)
- [Screenshots and themes](#screenshots-and-themes)
- [What it does](#what-it-does)
- [Install](#install)
- [Where it stands](#where-it-stands)
- [Build it](#build-it)
- [What is where](#what-is-where)
- [Something doesn't work?](#something-doesnt-work)
- [License](#license)
- [Changelog](CHANGELOG.md)

## Download

| | Build | File | Notes |
| --- | --- | --- | --- |
| **Latest** | **0.44.0** | **[cartigan-0.44.0.apk](https://github.com/FateChopper/Cartigan/releases/download/v0.44.0/cartigan-0.44.0.apk)** (30 MB) · [SHA256SUMS](https://github.com/FateChopper/Cartigan/releases/download/v0.44.0/SHA256SUMS) | Signed with a local key. See the note below. |
| Alternative | 0.42.0 early build | [Cartigan-0.42.0-Early-Build.apk](https://github.com/FateChopper/Cartigan/raw/legacy/web-classic/downloads/Cartigan-0.42.0-Early-Build.apk) (37 MB) · [SHA-256](https://github.com/FateChopper/Cartigan/blob/legacy/web-classic/downloads/Cartigan-0.42.0-Early-Build.apk.sha256) | Signed with the "Cartigan early builds" key. |

> [!WARNING]
> 0.44.0 is signed with a local key, not the "Cartigan early builds" key used by 0.42.0 and earlier builds. Android doesn't install an update signed with a different key. If you already have an early build installed and want to keep its data, stay on [0.42.0](https://github.com/FateChopper/Cartigan/raw/legacy/web-classic/downloads/Cartigan-0.42.0-Early-Build.apk). Otherwise, uninstall the early build before installing 0.44.0. 0.44.0 doesn't include the Discord Social SDK.

For 64-bit ARM devices with Android 10 or later. Cartigan comes without games and without emulators. See [all releases](https://github.com/FateChopper/Cartigan/releases) and the [release notes for 0.44.0](https://github.com/FateChopper/Cartigan/releases/tag/v0.44.0).

## What's new in 0.44.0

- **Pin from anywhere.** Open a game's own menu inside a folder and pin it to Home, or unpin it.
- **Day-night cycle.** An optional cycle, off by default, tints backgrounds and lighting by the hour.
- **Errors that explain themselves.** When a game doesn't start, its emulator closes right away, a resume fails, or Cartigan itself fails, a themed screen says what happened and what to try.
- **Foldables.** Layouts adapt to different screen sizes and split into upper and lower screens in book and tabletop positions.
- Nightdrive Home uses the folder grid, and toasts and notifications use the panels and colors of the active theme.

Full details, with screenshots, are in the [0.44.0 release notes](https://github.com/FateChopper/Cartigan/releases/tag/v0.44.0) and the [changelog](CHANGELOG.md).

## Features

- **Two screens, 3DS-style.** On dual-screen handhelds the top screen shows the selected game or folder and the bottom screen shows your library. On a handheld with one screen, Cartigan uses that one.
- **A folder for every system.** Each folder has its own color and a front that swings open. Your last game gets a folder of its own, and pinned games start with one press from Home.
- **Games that go in.** Press A, and the cartridge or disc goes into a machine modeled on its own system.
- **Your emulators.** Each system or game opens in the emulator you choose, or in RetroArch with one of its cores. You can switch between games kept waiting in different emulators.
- **A page for every game.** Story, facts, pictures and video, from your ES-DE folder or a free search. Library health lists missing covers, unidentified games and duplicate files.
- **Themes and wallpapers.** Seven big themes and six console themes change letters, buttons, folders and layout. Wallpapers span both screens.
- **Day-night cycle.** Optional, off by default: backgrounds and lighting follow the hour.
- **Launch errors explained.** A themed error screen says what happened and what to try when a game doesn't start.
- **Foldable layouts.** Layouts adapt to screen size and split into upper and lower screens in book and tabletop positions.
- **Your files stay as they are.** Cartigan reads ROM, ES-DE and Pegasus folders and never writes to them.

## Screenshots and themes

All screenshots are from a real AYN Thor running 0.44.0, top screen above, bottom screen below.

<table>
  <tr>
    <td align="center"><img src="docs/images/pin-to-home.png" alt="Pinning a game to Home from its menu inside a folder" width="380"><br><sub>Pin to Home from a game's own menu</sub></td>
    <td align="center"><img src="docs/images/day-night-night.png" alt="Day-night cycle at night" width="380"><br><sub>Day-night cycle, night</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/images/error-screen.png" alt="Themed error screen when no emulator is found" width="380"><br><sub>Error screen when a game doesn't start</sub></td>
    <td align="center"><img src="docs/images/themed-toast.png" alt="Toast using the Nightdrive theme's panels and colors" width="380"><br><sub>Toasts follow the active theme</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/images/cartridge-rear-label.png" alt="Back of a DS cartridge with its printed rear label" width="380"><br><sub>Cartridge backs with printed labels</sub></td>
    <td align="center"><img src="docs/images/folder-picker-lock.png" alt="Bottom screen locked while Android's folder picker is open on the top screen" width="380"><br><sub>Bottom screen locked while the folder picker is open</sub></td>
  </tr>
</table>

### Themes

<p align="center">
  <img src="docs/images/themes.png" alt="Home in 13 themes: Blades, Channels, Comic, Crossbar, Drops, Gallery, Nightdrive, Notebook, Papercraft, Pixel Quest, Side Rails, Terminal and Town Square" width="900">
</p>

## What it does

- **A folder for every system.** Each has its own color and a front that swings open, with your games looking out. Press the right stick to go from one large game to a grid of 25.
- **Games that go in.** Press A, and the cartridge or disc goes into its own machine. There are 65 of them.
- **A page for every game.** Its story, facts, pictures and video, from your ES-DE folder or a free search.
- **Your last game comes first.** It has a folder of its own before all others, and one press starts it.
- **Home pauses your game.** A takes you back in. With two screens, the lower one shows your game and your time.
- **Your game, live.** For more than 200 older games in RetroArch, the lower screen can show your map, team, health or items while you play. It needs Network Commands turned on in RetroArch, and others on your Wi-Fi could then control RetroArch, so turn that off on a Wi-Fi you share with strangers. It has only run with made-up numbers so far.
- **Your own avatar.** 44 hairstyles, 20 outfits, 32 poses, and a page that comes close to whatever you change.
- **Seven big themes.** They change letters, buttons, folders and layout. Move over one, and both screens wear it. A keeps it.
- **Twelve wallpapers over both screens.** The upper screen looks into the distance, and the lower one shows what is right in front of you. Touch one and a wave runs through it.
- **Power and lights.** On an AYN Thor: performance mode, fan and stick lights, also from a menu over any app.
- **Off until you choose them.** Speaker fix makes small speakers clearer or fuller. Underclock lowers the processor's top speed. Deep rest turns off Wi-Fi and Bluetooth while the device is closed. Underclock and Deep rest need a service that only some handhelds have, and have never run on a real device.
- **Your files stay as they are.** Cartigan reads ROM, ES-DE and Pegasus folders and never writes to them.

There is more in [the archived website](https://github.com/FateChopper/Cartigan/blob/legacy/web-classic/index.html): music, your screenshots, manuals and TVs.

![Back of a DS cartridge with its printed rear label, top screen above, bottom screen below](docs/images/cartridge-rear-label.png)

## Install

You need a 64-bit device with Android 10 or later. Two screens: tested on the AYN Thor, made to fit the Retroid Pocket Duo, AYANEO Pocket DS, Anbernic RG DS and RG DDS, and ONEXSUGAR Sugar 1. On a handheld with one screen, Cartigan uses that one. Cartigan comes without games and without emulators.

1. Download [the APK](https://github.com/FateChopper/Cartigan/releases/download/v0.44.0/cartigan-0.44.0.apk) on your device. You can check it against [its SHA-256](https://github.com/FateChopper/Cartigan/releases/download/v0.44.0/SHA256SUMS).
2. Open it. Android may ask you to allow installs from your browser first.
3. Choose your ROMs folder, and your ES-DE folder if you have one.
4. To make it your home screen, open **Android Home app** in Cartigan's settings and choose Cartigan. You can go back in Android's settings at any time.

## Where it stands

This is an early build.

| | Which versions and parts |
| --- | --- |
| Tried on an AYN Thor | Not 0.42.0 yet. 0.34.0 runs smoothly there. The keyboard fix works, and the music comes back after you eject a game. Not every part has been tried yet |
| Tried in a browser | 0.42.0 |
| Not tried yet | A handheld with one screen, a TV, a real emulator, the fix for RetroArch games that stayed black, real screenshots, the live lower screen with a real game, the volume slider over other apps, Speaker fix, Underclock, Deep rest, Discord, updating from inside the app, and two screens or the keyboard fix on any handheld besides the AYN Thor |

The [checklist](rust/CHECKLIST.md) says it for every single feature.

## Build it

Cartigan is written in Rust and draws both screens with OpenGL ES 3, or WebGL 2 in a browser. Its source is in the folder [`rust`](rust), on the latest release branch of `integration/*` (`integration/0.45` is next). [`claude/project-thread-6ovkhf`](https://github.com/FateChopper/Cartigan/tree/claude/project-thread-6ovkhf) is only the old updater feed for installed 0.42 builds.

```sh
git clone --branch integration/0.45 --single-branch https://github.com/FateChopper/Cartigan.git
cd Cartigan/rust
cargo test --workspace
cartigan-web/build.sh        # makes target/web, serve it with any web server
cartigan-android/build.sh    # makes target/apk, its needs are at the top of the script
```

The browser version also needs the `wasm32-unknown-unknown` target and `wasm-bindgen`. [The guide in that folder](rust/README.md) has the controls, the parts of the code and every check.

## What is where

| Place | What it holds |
| --- | --- |
| [`index.html`](https://github.com/FateChopper/Cartigan/blob/legacy/web-classic/index.html), `site/` (on [`legacy/web-classic`](https://github.com/FateChopper/Cartigan/tree/legacy/web-classic/site)) | The website |
| [`progress/`](https://github.com/FateChopper/Cartigan/tree/legacy/web-classic/progress) | The development log |
| [`downloads/`](https://github.com/FateChopper/Cartigan/tree/legacy/web-classic/downloads) | Every early build with its checksum, and the trailer |
| Branches `integration/*` ([`rust/`](rust)) | The source of the app, on the latest release branch (`integration/0.45` next) |
| Branch [`claude/project-thread-6ovkhf`](https://github.com/FateChopper/Cartigan/tree/claude/project-thread-6ovkhf) | Only the old updater feed for installed 0.42 builds |
| `development/` (on [`legacy/web-classic`](https://github.com/FateChopper/Cartigan/tree/legacy/web-classic/development)), [`tests/`](tests) and the other files here | Cartigan Classic |

### Cartigan Classic

Classic is the first Cartigan, made with web pages inside an Android app. Its last signed version is R370. It has a name of its own on your device, so both can be installed.

[Play it](https://github.com/FateChopper/Cartigan/blob/legacy/web-classic/play.html) · [Download R370](https://github.com/FateChopper/Cartigan/raw/legacy/web-classic/downloads/Cartigan-0.0.9-Alpha-R370.apk) · [Source](rust/parity/fixtures/Cartigan-R370-Source.zip) · [Changes](docs/legacy/classic/REVISION.md) · [Tests](docs/legacy/classic/VERIFICATION.md) · [Requirements](docs/legacy/classic/REQUIREMENTS.md) · [Your own systems](docs/legacy/classic/SYSTEM_DEFINITIONS.md)

## Something doesn't work?

In Cartigan, open **Settings**, then **System**, then **Report an issue**. You can read all of it before you send it. Or [open an issue](https://github.com/FateChopper/Cartigan/issues) here and say which version and which device you have.

## License

[MIT](LICENSE). The font is Nunito, under the [SIL Open Font License](FONT-LICENSE.txt). Cartigan is an independent project and not made by AYN or any other handheld maker. The names, covers and pictures of games belong to their owners.
