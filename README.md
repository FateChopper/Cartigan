# Cartigan

**The home screen for your Android handheld.** Pick a game below and see it up top, on one screen or two. Cartigan puts your whole collection in folders and opens each game in the emulator you already use.

**[Try it in your browser](https://fatechopper.github.io/Cartigan/)** · **[Download for Android](https://fatechopper.github.io/Cartigan/downloads/Cartigan-0.42.0-Early-Build.apk)** (0.42.0, 37 MB) · [Development log](https://fatechopper.github.io/Cartigan/progress/)

![Cartigan on two screens: the chosen folder large on the upper one, all folders on the lower one](site/img/readme.webp)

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

There is more on [the website](https://fatechopper.github.io/Cartigan/#inside): music, your screenshots, manuals and TVs.

![Three features, each on both screens: a game about to go in, the page of a game, and the music player](site/img/readme-features.webp)

## Install

You need a 64-bit device with Android 10 or later. Two screens: tested on the AYN Thor, made to fit the Retroid Pocket Duo, AYANEO Pocket DS, Anbernic RG DS and RG DDS, and ONEXSUGAR Sugar 1. On a handheld with one screen, Cartigan uses that one. Cartigan comes without games and without emulators.

1. Download [the APK](https://fatechopper.github.io/Cartigan/downloads/Cartigan-0.42.0-Early-Build.apk) on your device. You can check it against [its SHA-256](downloads/Cartigan-0.42.0-Early-Build.apk.sha256).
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

The [checklist](https://github.com/FateChopper/Cartigan/blob/claude/project-thread-6ovkhf/rust/CHECKLIST.md) says it for every single feature.

## Build it

Cartigan is written in Rust and draws both screens with OpenGL ES 3, or WebGL 2 in a browser. Its source is on the branch [`claude/project-thread-6ovkhf`](https://github.com/FateChopper/Cartigan/tree/claude/project-thread-6ovkhf/rust), in the folder `rust`.

```sh
git clone --branch claude/project-thread-6ovkhf --single-branch https://github.com/FateChopper/Cartigan.git
cd Cartigan/rust
cargo test --workspace
cartigan-web/build.sh        # makes target/web, serve it with any web server
cartigan-android/build.sh    # makes target/apk, its needs are at the top of the script
```

The browser version also needs the `wasm32-unknown-unknown` target and `wasm-bindgen`. [The guide in that folder](https://github.com/FateChopper/Cartigan/blob/claude/project-thread-6ovkhf/rust/README.md) has the controls, the parts of the code and every check.

## What is where

| Place | What it holds |
| --- | --- |
| [`index.html`](index.html), [`site/`](site) | The website |
| [`progress/`](progress) | The development log |
| [`downloads/`](downloads) | Every early build with its checksum, and the trailer |
| Branch [`claude/project-thread-6ovkhf`](https://github.com/FateChopper/Cartigan/tree/claude/project-thread-6ovkhf/rust) | The source of the app |
| [`development/`](development), [`tests/`](tests) and the other files here | Cartigan Classic |

### Cartigan Classic

Classic is the first Cartigan, made with web pages inside an Android app. Its last signed version is R370. It has a name of its own on your device, so both can be installed.

[Play it](https://fatechopper.github.io/Cartigan/play.html?rev=370-883590a6) · [Download R370](https://fatechopper.github.io/Cartigan/downloads/Cartigan-0.0.9-Alpha-R370.apk) · [Source](downloads/Cartigan-R370-Source.zip) · [Changes](REVISION.md) · [Tests](VERIFICATION.md) · [Requirements](REQUIREMENTS.md) · [Your own systems](SYSTEM_DEFINITIONS.md)

## Something doesn't work?

In Cartigan, open **Settings**, then **System**, then **Report an issue**. You can read all of it before you send it. Or [open an issue](https://github.com/FateChopper/Cartigan/issues) here and say which version and which device you have.

## License

[MIT](LICENSE). The font is Nunito, under the [SIL Open Font License](FONT-LICENSE.txt). Cartigan is an independent project and not made by AYN or any other handheld maker. The names, covers and pictures of games belong to their owners.
