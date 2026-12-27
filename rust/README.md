# Cartigan in Rust

Cartigan for the AYN Thor, rewritten in Rust with the look of R370. The top screen shows a box of games or the selected cartridge above moving waves. The lower screen has the folders, the games in them, and the bar. It installs next to R370 under its own name, `dev.thor.cartigan.rust`.

This is an early build. Earlier versions ran on an Android 13 emulator with a second display and a stand-in game emulator. On a Thor, 0.13.1 confirmed brightness on both screens and the fix for missing letters. The performance changes below still need a Thor test. [CHECKLIST.md](CHECKLIST.md) lists what is done, and [INSPIRATIONS.md](INSPIRATIONS.md) lists where every idea comes from.

## Controls

| Button | Folders | In a folder | With a game in hand | With a paused game |
| --- | --- | --- | --- | --- |
| A | Open | Play | Use the selected tool | Resume, hold to eject |
| B | Back to all games | Close the folder | Put it back | Browse |
| X | Menu | Menu | | |
| Y | Edit the folder | Details, or an app's options | Turn it over | |
| L1, R1 | A page at a time | Previous or next folder | Turn it | |
| L2, R2 | | Jump through the list | Change its color | |
| L3 | Search | Details, and again to close them | Details | |
| R3 | Size of the folders | Size of the grid | | |
| Start | Settings | Settings | Play | |
| Select | Apps | Apps | | |
| AYN | Quick controls | Quick controls | Quick controls | Quick controls |

The lower screen is a HOME menu of 3D folders. Settings, Lower screen swaps it for all in one with the systems on the left, or for a carousel. The bubbles sit at the bottom next to one large button that says what A does.

Settings, Apps chooses what opens each system: an emulator, or RetroArch with one of its cores. Details, and the button with the name of the emulator, does the same for one game. Download a core in RetroArch before you pick it here.

The AYN button and the notification list each need a permission that only the player can turn on in Android's settings. Cartigan says where.

The right stick or a finger also turns a game you took out. When a game starts, it goes into a machine of its own system. Any button skips that.

Your character answers on its own page. Poke it, stroke its head or drag it around, on either screen. With the buttons, Y goes through its gestures and the right stick turns it. The profile picture at the top left answers a poke too.

## Check picture uploads on Android

1. In **Settings → Developer**, turn **Show frame rate** off and back on to start a fresh measurement.
2. Browse several folders with covers, then return to **Developer**. Note **Uploads above** and **Uploads below**. On one display, both views share **Picture uploads**.
3. Start a fresh measurement and choose **Loading animations → Play them all**. Compare the results with browsing. The animation summary names the system with the most missed refreshes if any were missed.

Peak is the longest time within one frame spent sending full-size pictures to the graphics driver, including repeat writes. It measures the drawing thread. The GPU can finish later. At 120 Hz a whole frame has about 8.33 ms.

For example, **2/30 late** means that 2 of 30 upload frames were followed by a missed refresh. The count excludes planned waits and long pauses. Other work can also delay a frame. The readings stay in memory and reset when the display is recreated. The browser preview does not report Android timings.

## Layout

| Crate | What it does |
| --- | --- |
| `cartigan-core` | Reads the library: folders, ES-DE lists and media, systems, playlists |
| `cartigan-ui` | Everything on both screens: state, input, layout, 3D scenes, sounds |
| `cartigan-gl` | Draws it with OpenGL ES 3 or WebGL 2 |
| `cartigan-android` | The Android app. Java handles windows, permissions and intents only |
| `cartigan-web` | A browser preview with made-up games |

## Build and check

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
node cartigan-web/film.js clips.json out.mp4   # films the preview
cargo run --release -p cartigan-ui --example listen -- FOLDER   # every sound and track as WAV
cartigan-web/build.sh        # target/web, serve it with any web server
node cartigan-web/check.js   # needs Playwright
cartigan-android/build.sh    # target/apk, see the notes at the top of the script
```

`parity/run.py` compares the library code with the original Java from R370 on thousands of generated files.

`cartigan-ui/skin` holds pictures of R370's own parts. `skin/run.js` makes them again from an R370 checkout.

The early builds contain Discord's Social SDK, which belongs to Discord and is used under its own terms. It isn't in this repository, and a build works without it.

The words that the keyboard suggests are under [CC BY-SA 4.0](cartigan-core/data/LICENSE.txt), made from [wordfreq](https://github.com/rspeer/wordfreq) and the English Hunspell dictionaries.

The bundled font is M PLUS Rounded 1c, under the [SIL Open Font License](cartigan-ui/fonts/OFL.txt).
