# Cartigan in Rust

A new Cartigan for the AYN Thor, written from scratch in Rust. The top screen is a dark display case with the selected game under two lamps. The lower screen is your collection as cartridges and discs. It installs next to R370 under its own name, `dev.thor.cartigan.rust`.

This is an early build. It has been tested by automated tests, in a browser, and on an Android 13 emulator with a second display and a stand-in for the game emulator. It has **not** been tested on a Thor or with a real game emulator yet. [CHECKLIST.md](CHECKLIST.md) lists what is done, and [INSPIRATIONS.md](INSPIRATIONS.md) lists where every idea comes from.

## Controls

| Button | In the collection | With a game taken out | With a paused game |
| --- | --- | --- | --- |
| A | Play | Use the selected tool | Resume, hold to eject |
| B | Back to the first page | Put it back | Browse |
| X | Favorite | Favorite | |
| Y | Take the game out | Open or close the case | |
| L1, R1 | Previous or next group | Turn it | |
| L2, R2 | Previous or next favorite, or a page at a time | Change its color | |
| Start | Settings | Play | |
| Select | Apps | | |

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

The bundled font is Barlow, under the [SIL Open Font License](cartigan-ui/fonts/OFL.txt).
