# Review handoff

For a reviewer who did not write this code, ideally from another model family.

**Scope:** `rust/`. Start with `cartigan-ui/src/app.rs` and `app/` (state), `cartigan-android/src/bridge.rs` and `bridge/` (JNI) and `cartigan-android/java/dev/thor/cartigan/{HomeActivity,Launcher}.java`.

The look comes from R370. `cartigan-ui/src/{home,stage,skin}.rs` draw its parts.

**What must hold:** see "Always" in `PROJECT_RULES.md`. Above all, an inserted game is never lost by accident.

**Please challenge**

1. `Launcher.repeatable` and `bringBack`: do the real emulators for the Thor come back to the running game? Dolphin, melonDS, Azahar and Eden first.
2. `App::withdraw`, `started` and `wanted`: any order of Home, launch and failure that loses the older game.
3. Games on both screens (`yielded` in `HomeActivity`). Only read, never run.
4. Memory during a game. Full-size pictures are dropped and one manual page is kept, but nobody has measured it on a Thor.
5. PDF manuals are parsed in the Home process. A crash in Android's PDF code would close Home.
6. The first pull of a trigger may count twice on a controller that sends both keys and axes.
7. Heat and battery while a wallpaper moves at 120 Hz or more. Nobody has measured it on a Thor. `scene.rs` in `cartigan-gl` draws them, and `pace.rs` decides when.
8. `Folders.settle`: any order of choosing folders, scans and restarts that loses access to a folder that is still in use.
9. `Music.java` and `HomeActivity.settled`: any order of pausing, starting a game and focus changes that leaves music on or a silent thread running.
10. `Web.java` and `Files.save_account`: any way for the RetroAchievements key to reach a log, a backup or another host.
11. `avatar.rs` and `figures` in `cartigan-gl`: how long a page with 20 faces takes to build and draw on the Thor's own graphics chip.
12. `passage.rs`: any order of quick page changes that shows a wrong or empty page, or keeps drawing.
13. `Prefs::note_play` in `diary.rs`: clocks that jump, midnight and very long games.
14. `AynKeys.java`: any way for the service to swallow a Home press that isn't the AYN button, or to leave the strip open.
15. `Levels.java` and `App::keep_nudging`: any lost key release that leaves the volume running.
16. `Notices.java`: any way for the text of a notification to reach a file or a log.
17. `finds.rs` and `Web.java`: any order of stopping, leaving, rescanning and launching that loses a cover, gives it to the wrong game, or asks a server while a game runs.

18. `pair_prepared` in `app/library.rs` and `Launcher.peanuts`: any name that pairs two different Switch games, and any version of Peanuts Native that answers differently.
19. `systems::cores`: names of cores that RetroArch for Android doesn't offer.
20. `Renderer::send`: any order in which an older upload lands on top of a newer one, or drawing never rests.
21. `keeps`, `blurry` and `unsure` in `finds.rs`: any order of answers that loses an old cover or asks for the same scan forever.
22. `stack_discs` and `join` in `app/library.rs`, `disc_in` in `app/game.rs`: any order of scans, missing discs, restores and restarts that starts another disc than the one in the console, or loses notes and play time.
23. `Files::keep_before` and `goBack`: any order of updates, going back and restarts that loses the only copy of something.
24. `Tones.java` and `sync_tone`: any order of plugging in headphones, closing and restarting that leaves the wrong equalizer on, or none while the page says On.
25. `Device.report`: any name or value in the report that says something about the person.
26. `start_meter` and `stop_meter` in `power.rs`: any order that charges the battery use of browsing to a game.
27. `steam_games` and `same_on_steam`: any order of scans, sign-outs and hiding that ejects an inserted game or loses its notes.
28. `Light.java`: any order of permission, service, automatic brightness and restarts that leaves a screen dark.
29. `QuickMenu.java`: any press that reaches the game while it is open, or a way for it to stay.
30. `Keyboard.java`: any order of fields, services and screens that leaves it invisible, or takes a button from an app.
28. `Web.java` for `api.steampowered.com`: any way for the key to reach a redirect, a log or a backup.
29. `makeRoom`, `cover` and `onTopResumedActivityChanged` in `HomeActivity`: any order that leaves the lower screen to an app with no way back.
30. `Widgets.java`: any order of asking, closing and restarting that loses a widget or keeps a stray one.
31. `Below.java` and `helper/`: any app but Cartigan that moves the volume through it, and any order of answers that asks the player again and again.

**Known gaps:** the repair of missing letters was never seen on a Thor. A playlist that is added for a game with history takes its discs away, and their play time and notes stay under the old entries. Peanuts Native was never tried with the real app and semgrep has not run.

Commands for every gate are in `rust/README.md`.
