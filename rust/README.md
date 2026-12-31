# Cartigan in Rust

Cartigan for Android handhelds, rewritten in Rust with the look of R370. It was made on the AYN Thor and fits every handheld with two screens. The top screen shows a box of games or the selected cartridge above moving waves. The lower screen has the folders, the games in them, and the bar. It installs next to R370 under its own name, `dev.thor.cartigan.rust`.

This is an early build. It has been tested by automated tests, in a browser, and on an Android 13 emulator with a second display and a stand-in for the game emulator. It has **not** been tested on a Thor or with a real game emulator yet. [CHECKLIST.md](CHECKLIST.md) lists what is done, and [INSPIRATIONS.md](INSPIRATIONS.md) lists where every idea comes from.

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

Settings, Theme opens the theme store. The whole interface wears the theme under the light, and A keeps it. Big changes bring their own letters, shapes, folders, wallpaper and layout. Colors has the usual design in other colors. Yours keeps four of the player's own, and Y goes back to the theme before.

The AYN button and the notification list each need a permission that only the player can turn on in Android's settings. Cartigan says where.

The right stick or a finger also turns a game you took out. When a game starts, it goes into a machine of its own system. Any button skips that.

Your character answers on its own page. Poke it, stroke its head or drag it around, on either screen. With the buttons, Y goes through its gestures and the right stick turns it. A tap on the profile picture at the top left opens that page.

## Check picture uploads on Android

1. In **Settings → Developer**, turn **Show frame rate** off and back on to start a fresh measurement.
2. Browse several folders with covers, then return to **Developer**. Note **Uploads above** and **Uploads below**. On one display, both views share **Picture uploads**.
3. Start a fresh measurement and choose **Loading animations → Play them all**. Compare the results with browsing.

Peak is the longest time within one frame spent sending full-size pictures to the graphics driver, repeats included. It measures the drawing thread, and the chip can finish later. At 120 Hz a whole frame has about 8.33 ms.

**2/30 late** means that 2 of 30 such frames were followed by a missed refresh. Planned waits and long pauses don't count. Other work can also delay a frame. The browser preview does not report these.

## Layout

| Crate | What it does |
| --- | --- |
| `cartigan-core` | Reads the library: folders, ES-DE lists and media, systems, playlists |
| `cartigan-ui` | Everything on both screens: state, input, layout, 3D scenes, sounds |
| `cartigan-gl` | Draws it with OpenGL ES 3 or WebGL 2 |
| `cartigan-android` | The Android app. Java handles windows, permissions and intents only |
| `cartigan-web` | A browser preview with made-up games |

Inside `cartigan-ui`, `app/` holds state and input, `avatar/` the character, `stage/` the upper-screen objects, `draw/` the two screens, `songs/` the music player, and `finds/` online covers. Wallpaper shaders sit in `cartigan-gl/places/`. The sprite and plane shaders sit in `cartigan-gl/shaders/`. A fuller map is in [`../CODEMAP.md`](../CODEMAP.md).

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

The bundled font is M PLUS Rounded 1c, under the [SIL Open Font License](cartigan-ui/fonts/OFL.txt). The themes that change everything bring [their own fonts](cartigan-ui/fonts/themes/OFL.txt) under the same license.
