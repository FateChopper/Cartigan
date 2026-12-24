# Cartigan in Rust

Cartigan for the AYN Thor, rewritten in Rust with the look of R370. The top screen shows a box of games or the selected cartridge above moving waves. The lower screen has the folders, the games in them, and the bar. It installs next to R370 under its own name, `dev.thor.cartigan.rust`.

This is an early build. It has been tested by automated tests, in a browser, and on an Android 13 emulator with a second display and a stand-in for the game emulator. It has **not** been tested on a Thor or with a real game emulator yet. [CHECKLIST.md](CHECKLIST.md) lists what is done, and [INSPIRATIONS.md](INSPIRATIONS.md) lists where every idea comes from.

## Controls

| Button | Folders | In a folder | With a game in hand | With a paused game |
| --- | --- | --- | --- | --- |
| A | Open | Play | Use the selected tool | Resume, hold to eject |
| B | Back to all games | Close the folder | Put it back | Browse |
| X | Color and place | Favorite | Favorite | |
| Y | Search | Take the game in hand | Turn it over | |
| L1, R1 | A page at a time | Previous or next folder | Turn it | |
| L2, R2 | | Jump through the list | Change its color | |
| Start | Settings | Settings | Play | |
| Select | Apps | Apps | | |

Down from the last row reaches the bar. A game in hand also has shelves and notes. Notes and the manual open during a game too, on the lower screen by touch, while the game keeps the controller.

The right stick or a finger also turns a game you took out. Any button skips the insert.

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
cartigan-web/build.sh        # target/web, serve it with any web server
node cartigan-web/check.js   # needs Playwright
cartigan-android/build.sh    # target/apk, see the notes at the top of the script
```

`parity/run.py` compares the library code with the original Java from R370 on thousands of generated files.

`cartigan-ui/skin` holds pictures of R370's own parts. `skin/run.js` makes them again from an R370 checkout.

The bundled font is Nunito, the one R370 uses, under the [SIL Open Font License](cartigan-ui/fonts/OFL.txt).
