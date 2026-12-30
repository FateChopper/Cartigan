# Project rules

## What we are building

Cartigan in Rust for one person's AYN Thor. It also runs on devices with one screen, but nothing for them may change how it looks on the Thor. The code is in `rust/`. R370 in `downloads/` is the reference for looks, layout and features.

## Decided by Costis

- R370's 3DS-style interface: the same folders, box, cartridges and colors. This replaced a darker design on December 24, 2026. A day later Costis asked for a better lower screen and new 3DS wallpapers, so those two are new.
- On top of that look come smoother animations and transitions. New ideas must fit the look, not replace it.
- Looks and themes are one thing, picked in a theme store. On December 29, 2026 Costis asked for themes there that change everything. They are the exception to the rule above, and the usual design stays the default.
- `rust/skin/run.js` photographs R370's own parts. Compare every screen side by side with R370 before a build goes out.
- Playing runs the full insert ritual. Any button skips it.
- Home keeps the game inserted. A resumes it and holding A ejects it.
- During a single-screen game the lower screen is a Now Playing panel that dims. DS and 3DS games get both screens.
- Smoothness comes before detail. The top screen is 1920 × 1080 at 120 Hz. The lower one is 1240 × 1080, sold as 60 Hz and overclocked by Costis. Never cap either screen. Draw at the display's own size, so a 4K TV gets 4K.
- Music plays while browsing and never during a game. Games make real cartridge, case and disc sounds, and the interface has soft chimes. Both must be warm: Costis called a first draft "too screechy" and liked `trailer-music-2`.
- The lower screen has three designs that the player can swap. "HOME menu" is the default: large folders to the side, bubbles and a large button at the bottom. Costis chose it later on 2026-12-25 over "All in one", which stays as a choice.
- Keep it calm: one quiet background, one thing that moves at a time. Settings, menus and the tour use both screens. 3D shapes are round and soft.
- Every build comes with an APK, a picture and a short video.
- Missing label art comes from the box art or a screenshot. With no art, the title is printed.
- ES-DE folders come first and are never changed.
- Cartigan is the Home app and has a full app drawer.
- After the core, collection extras come first: opening cases, manuals, custom colors.
- Early builds go out as soon as they work.
- Every named inspiration stays in `rust/INSPIRATIONS.md`. 3DS, Cocoon, iiSU and Tandem weigh most.

## Always

- Never commit keys, accounts, device data or recovery files. Signing keys stay outside Git.
- Never call a browser, emulator or timing estimate a test on a Thor.
- Never write to a ROM or ES-DE folder.
- Never stop Home. Every screen must draw with any library and any input, and every function that Java calls catches panics.
- Never lose an inserted game. It leaves the console only when the player ejects it, swaps it with a second press, or the game closes itself.
- Publishing a release or changing GitHub Pages needs Costis's yes.
- Costis wants SteamGridDB and Discord too, and as many permissions as a console needs. Ask for each one where it is used and say what it is for. Say plainly what needs root, Shizuku or another app.
- Go online by itself only once, for covers and facts right after the very first scan, as Costis asked. Otherwise only when the player starts a search, or for a RetroAchievements account that they entered, and only to the servers that `Web.java` lists. Never ask anything while a game runs. Prefer free sources without an account. Accounts and keys never reach a log, a backup or Git. (Everything but the first search is our choice, not yet confirmed by Costis.)
- No Steam account: Costis had the sign-in, the library, the friends and the Steam hours removed on 2026-12-29. Files for Steam games still open, and Steam's public store still gives covers and facts without an account.
- What notifications say is never saved, logged or sent.
- Take ideas from other frontends, never their code or artwork.
- The player's character is a 3D one in the spirit of the Wii, as Costis asked. Its shapes are our own, sculpted for Cartigan (`cartigan-ui/avatar/`) and put together in `avatar.rs`.

## Gates, in order

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`, then `parity/run.py` when the library code changed
4. `cartigan-web/build.sh` and `cartigan-web/check.js`
5. `cargo deny check`, gitleaks and semgrep
6. Review by someone who did not write the change

## Known traps

- `Presentation` for the lower screen must not take focus, or it steals the controller from the game.
- Cartigan's `Presentation` is no page to Android, so a game behind it plays on. `Curtain.java` goes between them on the lower screen and pauses it.
- Since Android 13 a page that lists the intents it takes gets no others, even by its name. `Launcher.accepted` leaves out what such a page doesn't take.
- Android may call either screen the main one. Tell them apart by size, 1240 × 1080.
- RetroArch reads plain paths in every build, but links only in newer ones. Send it a path.
- RetroArch keeps the same game running when it gets the same intent again. Others start over if their task is cleared.
- Emulators change their package names. ARMSX2 has been `com.armsx2` since its rewrite and `come.nanodata.armsx2` before. ES-DE's `es_find_rules.xml` for Android lists the current ones. Check it before a build that touches `systems.rs`.
- To bring a running emulator back, send the exact same intent without `CLEAR_TASK`. Its launcher intent needs `RESET_TASK_IF_NEEDED`, or the menu opens on top of the game.
- A card that isn't ready can list as an empty folder. An empty scan never replaces a library.
- ES-DE writes a second root element before `<gameList>`. A strict XML parser rejects the file.
- The Thor's AYN button sends Home with scan code 194 from `gpio-keys`. Only an accessibility service sees it.
- Apps, settings and menus each keep their own scroll place. Sharing one made a list come back empty.
