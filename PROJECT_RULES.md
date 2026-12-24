# Project rules

## What we are building

Cartigan in Rust for one person's AYN Thor. Other devices come later. The code is in `rust/`. R370 in `downloads/` is a reference for features, not for looks.

## Decided by Costis

- A fresh design. The physical collection is the interface: cartridges, discs and cases you insert, eject and inspect.
- The top screen is a dark collector's display case with soft spotlights, in every theme.
- The lower screen opens on a grid of cartridges and discs, recent games and favorites first.
- Playing runs the full insert ritual. Any button skips it.
- Home keeps the game inserted. A resumes it and holding A ejects it.
- During a single-screen game the lower screen is a Now Playing panel that dims. DS and 3DS games get both screens.
- Smoothness comes before detail. Aim for 120 Hz on the top screen.
- Real cartridge, case and disc sounds only. No music and no chimes by default.
- Missing label art comes from the box art or a screenshot. With no art, the title is printed.
- ES-DE folders come first and are never changed.
- Cartigan is the Home app and has a full app drawer.
- After the core, collection extras come first: opening cases, manuals, custom colors, shelf and spine views.
- Early builds go out as soon as they work.
- Every named inspiration stays in `rust/INSPIRATIONS.md`. 3DS, Cocoon, iiSU and Tandem weigh most.

## Always

- Never commit keys, accounts, device data or recovery files. Signing keys stay outside Git.
- Never call a browser, emulator or timing estimate a test on a Thor.
- Never write to a ROM or ES-DE folder.
- Never stop Home. Every screen must draw with any library and any input, and every function that Java calls catches panics.
- Never lose an inserted game. It leaves the console only when the player ejects it, swaps it with a second press, or the game closes itself.
- Publishing a release or changing GitHub Pages needs Costis's yes.
- Take ideas from other frontends, never their code or artwork.

## Gates, in order

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`, then `parity/run.py` when the library code changed
4. `cartigan-web/build.sh` and `cartigan-web/check.js`
5. `cargo deny check`, gitleaks and semgrep
6. Review by someone who did not write the change

## Known traps

- `Presentation` for the lower screen must not take focus, or it steals the controller from the game.
- Android may call either screen the main one. Tell them apart by size, 1240 × 1080.
- RetroArch reads plain paths in every build, but links only in newer ones. Send it a path.
- RetroArch keeps the same game running when it gets the same intent again. Others start over if their task is cleared.
- To bring a running emulator back, send the exact same intent without `CLEAR_TASK`. Its launcher intent needs `RESET_TASK_IF_NEEDED`, or the menu opens on top of the game.
- A card that isn't ready can list as an empty folder. An empty scan never replaces a library.
- ES-DE writes a second root element before `<gameList>`. A strict XML parser rejects the file.
