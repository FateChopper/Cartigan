# Theme store and Papercraft: handover (29 Dec 2026)

**Work in progress, moved to the original Cartigan project. It compiles and draws, but 34 of the 225 tests in `cartigan-ui/tests/app.rs` fail on number 42 (4 when it sits on the work for number 43). The reasons are below. Not reviewed, not public, never run on a handheld or in a real browser.**

| | |
| --- | --- |
| Code | the commit before this note |
| Sits on | number 42: branch claude/release-42, commit f199553c, tree a4222124d4d2274f8250b87cc18a28cd74376128 |
| Tree of the code | 4dc293fe2f40a80c4352225442eca8671b763e25 |
| Later work | A version fitted to the work for number 43 exists too, but isn't on this branch. See "With the other work" |
| Pictures | `pictures/`, six of them, drawn with a software renderer and invented games. No clips were made |
| Tools | `kit/`: how the icon font and the three letter fonts were made |

## What a player gets
- Menu > Themes and Settings > Home > Theme store open the store. Moving onto a card tries that theme on at once, on both screens. A keeps it. B, or leaving in any other way, puts the old look back.
- The first card, "Cartigan, Your own look", is the way back. A theme never changes a choice of the player: color, wallpaper, looks, library and avatar stay as they were underneath.
- Putting on a Look or a picture of your own takes the theme off. The rows for color and wallpaper say "From Papercraft" while it is on.

## How the theme layer works
- One new pref, `outfit: Option<String>`. It lies over the prefs of the player. A name that no longer exists means the usual look.
- `cartigan-ui/src/outfit.rs` reads `cartigan-ui/themes/<id>/theme.json` (format 1, strict): colors for light, dark and black, twelve papers for the folder colors, corners, the kind of keys, folders, scene and sounds, and a song. Beside it are three fonts and one font with 90 icons. All of it is data that is built into the app. Nothing in it runs.
- `Painter` carries the theme (`p.kit`). `Painter::fitted` turns glass and fills into paper and cuts the corners, so most pages needed no change of their own. `hub.rs` has `seal`, `strip` and `label` for buttons, keys and plates behind words.
- `cartigan-gl`: two new sprite kinds (sheet, seal), a card material for folders, and the scene `places/paper.glsl`.
- `audio/foley.rs`: paper sounds, in a number range of their own. The setting "clicks" wins over them.
- `themes.rs`: the store page and its tests. `passage.rs`: the new look spreads out from the card (0.7 s).
- `Look.java` reads the same `theme.json` for the keyboard and the quick menu over a running game. `build.sh` copies it into the assets.
- A new theme needs its folder and its line in `outfit.rs`. A new kind of key, folder or scene needs code: today each of these knows only `paper`, besides Cartigan's own.

## Where themes live
1. **Inside the app (built):** about 280 KB for Papercraft, no network, nothing to check. New themes come with an update.
2. **A list on Cartigan's GitHub page:** new themes without an update. Needs downloading, checksums or a signature, size limits and upkeep. Only described.
3. **Files from anyone:** the most freedom and the most checks. Only described.

## What Papercraft covers
Buttons, keys, icons, folders, lettering, sounds, the wallpaper on both screens (day, night, black), the keyboard, the passport, the paused page, the page beside a running game, notices and the store itself. Seen in pictures on about 45 pages. Games, consoles and avatars keep their own look. Letters: Commissioner, SIL Open Font License 1.1 (`OFL.txt` beside the fonts). The icons and the scene are Cartigan's own drawings.

## With the other work
Tried with `git apply --3way`, this work second:

| With | Result |
| --- | --- |
| quick resume, sounds, one-screen words | no conflicts |
| gallery | conflicts in `hub.rs`, `rooms.rs`, `check.js` |
| folders | conflicts in `paint.rs`, `stage.rs` |
| avatars, stage 1 | conflicts in `rooms.rs`, `sheets.rs`, `check.js`. Not solved |

A second version of this work has the gallery and folder conflicts solved. It isn't on this branch. It was made on number 42 plus sounds, gallery, folders, quick resume and one-screen words. Quick resume has changed since and the Steam integration is to go, so expect to solve the conflicts once more. In that version the store also plays its own song, "Fresh Paint", and the song before goes on afterwards. On number 42 alone that song doesn't exist, and the store just keeps the music that plays.

## Tests
| Check | On number 42, exactly this code | The version with number 43 |
| --- | --- | --- |
| Unit tests of `cartigan-ui` | 212 pass, 2 ignored | 235 pass, 2 ignored |
| `cartigan-ui/tests/app.rs` | **191 pass, 34 fail** | **221 pass, 4 fail** |
| The four test programs before those | 63 pass, 1 ignored | 64 pass, 1 ignored |
| Test programs after `tests/app.rs` | not reached: cargo stops at the failure | not reached |
| `cargo fmt --check` | clean | clean |
| clippy, host and Wasm | clean, but before the last small edits in `draw.rs` | clean, but before the last one-line edit in `stage.rs` |
| Scenes of `check.js` in Node | 147, one wrong because of its own pattern; that was corrected and run again alone. Before the last edits in `draw.rs` and other files | 157, 0 wrong, before the one-line edit in `stage.rs` |
| `Look.java` | compiles and picks the right colors against small stand-ins for Android's classes | the same file |

**Why they fail.** These tests press a fixed number of buttons.
- 30 of them walk through the menu, which is six across now and was five. They pass with number 43, where the gallery already brings the new paths for `tests/app.rs`.
- 4 fail in both: `a_tap_counts_while_a_card_slides_in`, `another_size_in_the_settings_keeps_what_is_chosen_in_sight`, `changing_the_density_keeps_the_selected_game`, `the_round_buttons_are_five_different_ones_of_your_choice`. They count rows in Settings, and there is one more, "Theme store". That is read from the tests and not proven by a fix.

## Unfinished
- The failing tests above.
- Not run: Android build, clippy for Android, the whole Java code, cargo deny, gitleaks, semgrep, drawing cost before and now, a real browser, any handheld. Nobody has heard the paper sounds.
- The wish that Looks and themes become the same thing: here they are still two pages.
- Only one theme exists. The store has room for more cards.
- Cartigan's normal selection light is cyan. Papercraft uses its own: blue by day, orange at night and in black. That is a choice to confirm.
- Clips, and before and now pictures side by side for every page.

## Ideas for more themes, none started
- Neon arcade: black glass, glowing tubes, buzzing switches.
- Blueprint: white lines on blue, parts drawn as plans.
- Clay: soft thumb-pressed shapes and warm light.
- Pixel garden: chunky pixels, tiny sounds, a garden that grows.
- Brass and walnut: old radio dials, wood and warm lamps.
