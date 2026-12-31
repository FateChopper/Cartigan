# Where things live

Cartigan's current app is the Rust workspace in `rust/`. Cartigan Classic, the first web-page app, stays at the repo root. The public website is published from `main`.

## App

| Place | What it holds |
| --- | --- |
| `rust/cartigan-core` | The library: folders, ES-DE lists, systems, playlists, live game maps |
| `rust/cartigan-ui` | Both screens: state, input, layout, scenes, sound |
| `rust/cartigan-ui/src/app/` | App state, buttons, folders, navigation, panels |
| `rust/cartigan-ui/src/avatar/` | The player's character: look, mesh, face, model, pose |
| `rust/cartigan-ui/src/stage/` | Upper-screen objects: cartridge, disc, folder, scene |
| `rust/cartigan-ui/src/draw/` | Painting the upper and lower screens |
| `rust/cartigan-ui/src/songs/` | Music catalog, playback, pages, drawing |
| `rust/cartigan-ui/src/finds/` | Online covers and facts, and the cover picker |
| `rust/cartigan-ui/src/scene.rs` | Wallpaper names, colors, and the twelve places |
| `rust/cartigan-gl` | OpenGL ES 3 / WebGL 2 renderer |
| `rust/cartigan-gl/places/` | Wallpaper shaders and Blender plates |
| `rust/cartigan-gl/shaders/` | Sprite and plane shaders |
| `rust/cartigan-android` | The Android app. Java owns windows, permissions, and intents |
| `rust/cartigan-android/build.sh` | Signed APK. Needs the NDK, SDK, and the existing key |
| `rust/cartigan-web` | Browser preview |

## Build and check

From `rust/`:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cartigan-web/build.sh
cartigan-android/build.sh
```

The version name and code come from `VERSION_NAME` and `VERSION_CODE` in the Android build. Do not reuse a published code.

## Repo

| Place | What it holds |
| --- | --- |
| `downloads/` | Early builds and checksums |
| `progress/` | Development log |
| `docs/agents/` | Issue tracker, triage labels, domain docs |
| `GLOSSARY.md` | Shared names |
| Classic files at the root | R370 and its recovery work |
