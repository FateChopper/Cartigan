# Audit log

Newest entry last. Times are UTC.

## 2026-12-24, first cycle

### Decisions

- The Rust build lives in `rust/` and installs next to R370 as `dev.thor.cartigan.rust`. Costis's design answers are in `PROJECT_RULES.md`.
- Java handles windows, permissions and intents. Everything else is Rust.
- The lower screen is a `Presentation` that can't take focus, as in R370.

### Tools and skills

- Used after reading it: `frontend-design`. It shaped the direction: display case, Barlow type, one bold element.
- Available but not used: `superdesign`, because it sends designs to an outside service.
- Not installed: ui-ux-pro-max, design-taste-frontend, web-design-guidelines, accessibility-compliance, accesslint, responsive-design, playwright-skill, impeccable, shared-bug-investigation, multi-reviewer-patterns, code-review-excellence and the Trail of Bits skills. They are not in this environment and none was needed, because Playwright, clippy, cargo-deny and gitleaks cover the gates.
- No MCP server or hook was added.

### Gates

| Gate | Result |
| --- | --- |
| `cargo fmt --check` | Pass |
| clippy, warnings as errors, on Linux and arm64 Android | Pass |
| `cargo test --workspace` | 39 passed |
| Parity with R370, seeds 370 and 24 | 42,000 of 42,000 cases match |
| Browser, 16 scenes and the live page | Pass |
| cargo-deny: advisories, licenses, bans, sources | Pass |
| gitleaks on `rust/` | No leaks |
| semgrep | **Not run.** Its rules come from semgrep.dev, which this environment's network blocks |
| osv-scanner | Not run. cargo-deny checks the same Rust advisories |

### Android 13 emulator

A software emulator, 1920 × 1080 with a 1240 × 1080 second display, x86_64. It says nothing about speed on a Thor. A small stand-in app took the place of PPSSPP.

- Both screens drew, and Android accepted Cartigan as the Home app.
- Picking a ROMs folder found every game. The same folder picked twice gave no duplicates. An ES-DE folder added title, genre and cover.
- The stand-in received the game and could read the file.
- Home paused the game and A brought back the same running activity, also after an app update.
- A game that closed itself went back to the collection.
- After Cartigan was killed during a game, the game was still inserted with its time.

Not tried: real emulators, a real controller, sound, vibration, a microSD card, DS and 3DS games on both screens, sleep, restarts.

### Accessibility

- Every text color is tested for contrast in all three themes.
- Reduce motion skips the ritual and the movement. Every action works with buttons and with touch.
- Open: TalkBack only hears which screen it is on, because Cartigan draws its own interface.

### Sentinel review

Codex is not available here, so a separate Claude reviewer did both rounds. `HANDOFF_REVIEW.md` is ready for a reviewer from another model family.

- Round 1: 1 critical, 5 high, 9 medium, 5 low. All fixed except PDF manuals, which are still read inside the Home process.
- Round 2: 1 high, 1 medium, 3 low. All fixed. The author retested them, with no third review.
- The random input test, once extended, found one more: a rescan that dropped the inserted game left an empty console page. Fixed.

### Not done

- `70352423.html` is not in the repository, and the audit of R369 has not started.
- The two Reddit posts can't be read from here.

## 2026-12-24, build 0.2.0: back to the look of R370

Costis turned down the dark display case and asked for the previous 3DS style, unchanged, with smoother animations on top.

- `rust/skin/run.js` photographs R370's own folders, box, cartridges, icons and frames from its web page at three times the size. The Rust app draws those pictures as planes in 3D, with R370's camera.
- Compared side by side with R370 in a browser: folders, an open folder, a cartridge, quick controls and settings.
- Added on top: folders open and close as one movement on both screens, the frame around the choice glides, sheets slide in, and the cartridge goes into the slot at the hinge.
- Not back yet: avatar and passport, music room, RetroAchievements account, folder names, covers and music, R370's other layouts, opening the case.
- Sentinel review: no critical, 3 high, 5 medium and 7 low findings. All fixed, and seven of them have a new test. Two in `HomeActivity` and `Folders` were fixed by reading only.
- Parity with R370's library code was not run again, because that code did not change.
- Software Android 13: updates over 0.1.0 and keeps its data, opens folders, starts, pauses and resumes a game in a stand-in emulator. It found that a game left in after a restart needed A twice. Fixed and tried again.
- Not tried: a Thor, real emulators, heat and battery with the waves moving.

## 2026-12-24, build 0.2.1: clean edges on the box and the games

Costis saw artifacts on the folder on the upper screen, at the top, while it moves.

- Causes: R370's parts were photographed with half empty outer lines, which showed as broken lines where two parts meet. Every part was a flat plane, so round corners were three flat pieces with gaps. Planes were pushed up to 8 units toward the eye by their order, so a slot behind the lid blinked. The app also got the smallest depth buffer that the device offers, often 16 bits.
- The box now consists of solid parts whose front, back and rim share the same points, lit by R370's own formula. Thin lines seen from the side are averaged. Discs have one round rim. The app asks for 24 bits of depth.
- Two small changes to the look: the corners are round instead of cut, and the shine along the front's upper edge fades out where R370 cut it off.
- Checked in the browser at 1920 x 1080: swaying, changing folders, opening and closing, all five kinds of game, and the back of a disc.
- Sentinel review: 1 medium and 2 low findings, all fixed. The author retested them.
- Software Android 13: updates over the older build and keeps its data. The box and a cartridge look right there.
- Not tried on a Thor.

## 2026-12-25, build 0.3.0: what R370 had and the Rust app did not

Costis asked to continue. The pages that were still missing came back in R370's style.

- Avatar studio with the player passport, music room, folder studio (name, color, front cover, music, sorting) and the shelf, list, category and physical layouts. The parts are photographed from R370, like the others.
- The three tracks are new and made in code while they play. Music starts only in the music room or with folder music after that, and stops for games, sleep, other apps and when Cartigan is covered.
- RetroAchievements is optional. Nothing goes online before an account is entered. `Web.java` reaches `https://retroachievements.org/API/` only and follows no redirects. The account is in a file of its own in Android's no-backup folder. The choice to go online for this alone was made without Costis and can be changed.
- Sentinel review: no critical, 1 high, 3 medium and 3 low findings. All fixed. Four of them have a new test. The other three are in Java or in the locking between Java and Rust and were fixed by reading.
- Also found while testing: "Surprise me" could have hung if it drew the same face, and the layout button did nothing while the bar had the focus.
- Checked: 74 tests, 31 browser scenes, cargo deny and gitleaks. Semgrep is blocked by the network settings.
- Software Android 13: updates over the older build, keeps the inserted game, says so when RetroAchievements can't be reached, removes the account, plays music, and gives the speakers back when another app covers it.
- Not tried: a Thor, a real RetroAchievements account, and how the music sounds through real speakers.

## 2026-12-25, build 0.4.0: a character like on the Wii

Costis asked for the avatar to be a Mii, like on the Wii. The flat portrait with six choices is gone.

- `avatar.rs` makes a small 3D person out of 27 choices: body, face, hair, eyebrows, eyes, nose, mouth, glasses, beard and marks, with sizes and places. The shapes are our own. Nothing was taken from Nintendo, and Miis can't be imported.
- The maker has a page for each part, with the player's own character in every small picture. The character stands on both screens, breathes, blinks, waves and hops after a change. It stands still with reduced motion or still scenes.
- The portrait chosen in 0.3.0 can't be carried over, so the character starts from the standard one. The nickname stays.
- Sentinel review: no critical, 5 smaller findings: notices behind the faces, a wave that froze halfway, Surprise that lost the place, rough edges on the lower screen, and memory kept after leaving. All fixed. Four are covered by tests or a check of the code, and the edges were changed by reading only.
- Checked: 80 tests, 31 browser scenes, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: updates over 0.3.0, keeps the library, shows the character on both screens, and keeps a new haircut after a restart.
- Not tried: a Thor. How long the page with 20 haircuts takes on its graphics chip is unknown.

## 2026-12-25, build 0.5.0: a new lower screen, live wallpapers, motion, sound and an activity log

Costis called the lower screen awful and the wallpapers bad, and asked for game tracking, app categories, 120 Hz on both screens, smooth transitions, music and sound effects, and a profile picture with poses.

- Lower screen: a 3DS tray, a row of buttons above it and a bar that says what A does. Android apps are sorted into seven kinds.
- Six new wallpapers are drawn by shaders at the display's own size. R370's waves stay as a choice.
- Pages move into each other: the old page is kept as a picture and passes the new one. Each screen gets even frame times, measured from the screen itself.
- Music plays while browsing by default, which reverses an earlier choice. It leaves the speakers to an app that already plays. All sounds are stereo with a small room and softened highs, compared by spectrum with the trailer music that Costis liked.
- The activity log keeps the time per day and game, on the device and in the player's own backup only.
- Sentinel review: no critical, 2 high, 4 medium and 6 low findings. All changed. The worst were our own sounds switching the music off, and a lower screen that stopped drawing after Home in the app folder. The second one and the counting of play time have tests. The Java changes and the freed picture memory were checked by reading and on software Android only.
- Checked: 95 tests, 32 browser scenes, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: updates over 0.4.0, keeps the library and choices, draws both screens, starts a game in a stand-in emulator and writes its time into the log.
- Not tried: a Thor. Nobody has measured the frame rate, the heat or the battery there, or heard the sound through its speakers.

## 2026-12-25, build 0.6.0: refinement and a lower screen with three designs

Costis found the backgrounds too busy, the 3D parts too boxy and the 3DS, Wii U and Cocoon spirit gone, missed the AYN button, and called a high-class lower screen necessary. They chose design 3 of three, with the bubbles and Start button of design 2, and a setting to swap.

- Lower screen: all in one, HOME menu and carousel, with a menu page behind X. A test presses every control in all three by touch and by buttons.
- AYN button through an accessibility service, a mixer, a volume bar that keeps going while a key is held, notifications, uninstalling apps, a tour, and settings and menus on both screens.
- Keyboard keys sink, spring back and show their letter. Folders, cartridges and cases have round, soft edges. The background is calm.
- Sentinel review: 11 findings, all changed. The worst were an app list that could come back empty after settings and a large key that ignored the bubble in focus. Seven are covered by tests or a run, the others were checked by reading.
- Checked: 108 tests, 48 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: updates over an earlier build, keeps the library, shows all in one, the menu and the settings on both screens, and a held volume key goes from 15 to 10.
- Not tried: a Thor. The AYN button, the speed and the look of the real screens are unknown. 3DS, Wii U and Cocoon were compared from notes, not from pictures.

## 2026-12-25, build 0.7.0: covers and facts from free sources

Costis asked for scraping, then for free scrapers without an account that are fast and cover a lot. They allowed query.wikidata.org, www.gametdb.com and art.gametdb.com for tests.

- Sources: libretro's lists and pictures on GitHub, xlenore's PS1 and PS2 covers, GameTDB for Switch and Wii U, Wikidata for genre, maker and year. SteamGridDB with the player's own key. The old libretro picture server answers 404 for everything, so it isn't used.
- Matching happens on the device. Six questions at once, two at most for Wikidata.
- Arcade files get their real title. Square and wide boxes show whole.
- Sentinel review: 12 findings, all changed but one that the title check already prevented. The worst: a cover picked twice, with a restart in between, deleted itself. New tests cover it, a rebuilt window, other apps in front, and a refused key.
- Checked: 123 tests, 50 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13, real servers: 17 of 17 real titles got a cover, a maker and a year, and 16 got a genre. The files were empty stand-ins with real names. Sampled apart from the app, about nine in ten US and European releases had a picture for GBA, PS1, PS2, GameCube, 3DS and SNES.
- Not tried: a Thor, a real SteamGridDB key, and a library of thousands of games.

## 2026-12-25, build 0.7.1 (daily run): feedback from the first try on a Thor

Costis tried 0.7.0 on their Thor: menu transitions were awful, RetroArch cores were missing, the folder backdrop was horrendous, only the HOME menu was good, and DS, 3DS and Switch cartridges stayed blank with scraped art. They also asked for a search during setup and for Peanuts Native beside Eden.

- HOME menu is the lower screen from the start, with solid folders on a plain ground. Pages grow out of what was pressed, and two pages never show through each other.
- Every RetroArch core that fits a system can be chosen, for the system or one game. Switch games open in Eden or Peanuts Native, and games that Peanuts Native prepared join their twin.
- The very first scan looks for covers by itself. A library from before never does.
- Blank cartridges: not reproduced here. Three likely causes are gone: an answer to an old request, an empty scan that counted as a label, and prints that fell behind the plastic.
- Sentinel review: 9 findings, all changed. The worst: a prepared Switch game that joined its twin lost its play time, notes and place in the console.
- Our own check found two more: the new light took eight times the drawing work of 0.7.0 on a software renderer, now about 1.5 times, and the list of cores stayed hidden when it was opened from a game.
- Software Android 13: its older graphics driver (SwiftShader for GLES) crashed on the new light, twice. Every index in the shader is held in range since, but the crash was not explained. With its other driver (ANGLE) the update over 0.7.0 keeps library, session and covers, both screens draw, and a 3DS cartridge shows its scraped cover.
- Because Cartigan is Home, a light that ends the app twice in a row is left out until the next version (`trial.rs`, with tests). The plain light behind it was looked at in the browser.
- Checked: unit and app tests, parity with R370 (21,000 of 21,000), 51 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Not tried: this build on a Thor, the Best quality on any device, a real Peanuts Native, and a real RetroArch with these cores.

## 2026-12-25, build 0.8.0: the quality pass

Costis asked for high resolution everything, polish, ray tracing and global illumination, on their Thor alone and without a limit.

- Settings, Picture quality, Best: 40 rays per point for soft light, shadows and color that bounces, and 16 samples per pixel. Cartigan's own shader does it, not the ray tracing unit of the Pro. Smooth stays the default, with one estimate of the same light per block. The skins and wallpapers are drawn ahead of time.
- If Best draws fewer than 50 pictures a second while things move, Cartigan says so once.
- Cartridge labels take the color of the cover. Wide ones show it large, with the title beside it.
- Switch, 3DS, DS and Wii U try the large scans of GameTDB first. Small covers from an older version get replaced by the next search that the player starts, and they stay if there is nothing better. In a sample, 11 of 14 3DS games and 4 of 14 DS games had one, mostly not the Japanese ones.
- Sentinel review: 4 findings, all changed. The worst: a server that didn't answer once used up a game's only chance for a sharper cover.
- The thread that films the builds saw a plain blue slab when a folder closes on the HOME menu. Pages now have the exact shape of what they grow out of, and melt into it on the way back. This also goes for menus and Details.
- Found on the simulated device: a cartridge stayed blank until its picture arrived, a minute there. Its title is on it now until then. This may be what Costis saw.
- Checked: 135 tests, 51 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13 (ANGLE): the update over 0.7.1 keeps the library, the choices and the inserted game, both screens draw, and a 3DS cartridge shows its real cover.
- Not tried: a Thor, and how fast Best runs on one.

## 2026-12-25, build 0.9.0: living with your collection

- Menu, Recent games: the last eight cartridges stand in a tray. Swap on the pause page opens it too, and so does a press on the right stick at home. While a game is inserted, another one goes in on the second press.
- Pull one for me: three cartridges that were never started, of different systems. Those kept for someday come first, and X pulls three others.
- Playing, Finished and Someday are shelves of their own with a folder each. A Someday game that starts moves to Playing.
- All discs of a game share a case, unless a playlist did that already. Details has the disc that goes in. Play time, notes and shelves of the single discs come together. Two files with the same number stay apart.
- The first start of every new version copies the choices, notes and play time before it changes them. Five copies stay. Settings, System, Go back to before the update brings the latest one back, and a second press undoes it, also after a restart. Accounts and keys are never in it.
- Sentinel review: 7 findings, all changed. The worst: choosing another disc of a paused game would have replaced the running one on a single press.
- Seen on the pictures and changed: three pulled cartridges shared one label, and the words on the pause buttons were cut.
- Checked: 153 tests, 55 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: the update over 0.8.0 keeps the choices and makes an identical copy of them. The tray and Pull one work there, and so do going back and undoing that after a restart.
- Not tried: a Thor, and a real game with several discs.

## 2026-12-25, build 0.10.0: more like a console

- Equalizer: ten bands, six presets and up to 9 dB more for everything the device plays. The speakers and headphones each keep their own, and a preset never loses what was set by hand. Android's own effect does it, without root. Apps with a sound output of their own go around it.
- Menu, Battery: time left, Android's brightness, a darker lower screen, when the screens turn off, sleep, the battery saver, watts, temperature, storage, and what each game takes from the battery in an hour.
- Settings, System, What Cartigan may do: Home app, AYN button, notifications and brightness on one page, each with what it is good for and whether it is on.
- Settings, System, Device report: a text file with the names that this device uses for its fan, modes, lights and screens. Only numbers and switches get in, and names that say something about a person stay out. Fan, performance and stick lights wait for it.
- Sentinel review: 9 findings, all changed. The worst: the sliders kept showing the speakers after headphones were plugged in, and the report listed settings that have nothing to do with the hardware.
- Seen on the simulated device and changed: a screen that never turns off was called "After 35791 min".
- Checked: 160 tests, 58 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: after the update over 0.9.0, Android runs the equalizer on its main output and brings it back when Cartigan restarts. Brightness and the time until sleep change for real, and the report saves.
- Not tried: a Thor, so neither how the equalizer sounds, nor whether the brightness moves one or both screens, nor the numbers for watts and time left.

## 2026-12-25, build 0.11.0: friends, Steam and more of the console

- Steam: with a profile and a key of their own, the player sees friends and what they play, and their library as a folder of its own with the time played. Covers come from Steam's store without an account. GameNative or GameHub Lite runs the games. The key is in a file that never leaves the device, and goes to Steam only.
- During a game, App in the lower screen's keys opens any app below it, such as Discord or a guide. The AYN button covers it again.
- Headphones in the equalizer reads a file from AutoEq or Equalizer APO. It lies under the player's own bands.
- Widgets has a page on the lower screen. Android draws them, so Cartigan never sees what is in them.
- Sentinel review: 11 findings. All changed. The worst: hiding the Steam library or removing the account ejected a Steam game that was inserted.
- Checked: 174 tests, 60 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: the update over 0.10.0 keeps the library. A real clock widget was added after Android's question, runs, opens its app on the lower screen, and Cartigan comes back over it.
- With a stand-in for a game, an app opened below it. Found there and changed: Android ignores Home while the lower screen has the focus, so a tap on the upper screen leads back, and the page says so. A widget stayed empty after that.
- Steam's real store answered for 6 of 6 games, with covers of 600 by 900, and refused a wrong key as expected.
- Not tried: a Thor, a real Steam account, GameNative, GameHub Lite, and how a headphone file sounds.

## 2026-12-25, build 0.12.0: one brightness, and the AYN button everywhere

- Brightness has a slider of its own for both screens, in Quick controls, Battery and the AYN menu. Android 13 has no public way to set the lower screen alone, but a window can ask for a brightness that counts for all of them. The AYN button's service keeps a clear dot of one pixel on each of the Thor's own screens for that, so it holds in every app. It follows Android's own slider, and leaves automatic brightness alone until the player moves Cartigan's.
- The AYN button opens a quick menu on top of any app or game: volume, brightness, Home, Wi-Fi, Bluetooth, mute, a screenshot, recent apps and sleep. It is drawn without Rust, so it also works after Android closed Cartigan. The buttons belong to the menu while it is open, and it leaves by itself after 15 seconds.
- Sentinel review: 11 findings, all changed. The worst: the slider could not leave its lowest level step by step, and the dots would have ended the picture on a TV that mirrors the Thor.
- Checked: 175 tests, 61 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: Android takes the brightness for all its screens from the slider, from its own setting, and without the permission. The menu opened over a stand-in game, with Cartigan's task removed, and on the lower screen when that one had the focus. Home in the menu brought Cartigan back.
- Not tried: a Thor. Whether its two panels are equally bright at the same number, and the sticks in the menu, are open.

## 2026-12-25, build 0.13.0: the keyboard in every app

- Cartigan's keyboard works in every app after the player turns it on and chooses it once. It looks and moves like the one inside, in the player's theme and layout, for touch and controller. Holding a letter offers its accents.
- With the AYN button on, it stands on the lower screen while an app on the upper one asks for text, so it hides nothing. One key moves it to the other screen, and that is kept for each app.
- What goes through it goes to the app that asked. It is never kept, logged, learned from or sent, so there are no word suggestions outside Cartigan. It keeps the names of the apps where the player moved it.
- The builds go on GitHub by themselves from 0.12.0 on. Costis chose that on 2026-12-25.
- Sentinel review: 12 findings, all changed. The worst: an app that starts its field again after every letter reset the keyboard each time, and turning the AYN button off while typing left an invisible keyboard.
- Checked: 175 tests, 61 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13: typing in Contacts by touch and with buttons, held Delete, Next, accents, a small letter at the start, moving and hiding it, a field on the lower screen, and turning the AYN button off while typing.
- Not tried: a Thor, its sticks and triggers on the keyboard, and typing inside a real emulator or browser.

## 2026-12-25, build 0.13.1: repairs, and lighter drawing

- Costis sent a photo from the Thor: words on the lower screen without some of their letters, and no character. Those were the letters and meshes that had first been sent in the frame that opened the page. It never happened here, so the cause is a guess: the driver lost what came with a heavy frame. Now everything is sent again after 1 and after 9 frames, skin pages once more after 24, and what goes wrong in the graphics is logged. With every first upload and mesh thrown away on purpose, the pictures came out the same to the pixel.
- Ray tracing and global illumination are gone, as Costis asked. Commit da5e5ad holds the last version with them.
- Brightness: on the real Thor the slider only moved the lower screen. It now moves Android's own brightness, which the upper screen follows, and the lower one takes the same number from Cartigan's window. That needs "Change brightness".
- Volume: the Thor keeps the lower screen's in a setting that only apps made for Android 5 may change. A helper of 13 KB inside Cartigan does only that, for an app with the same signature. Android asks before it installs, before it first runs, and once says that it is made for an older version.
- The keyboard fills the whole lower screen, with glossy keys and the text that is being written. That text is only shown.
- PR 8 of the review thread is merged into the branch, as Costis approved.
- Sentinel review: 10 findings. 8 changed. Left: the overlay isn't marked as secure, because then no screenshot of the lower screen would work, and Android can't say whether an app stands on the lower screen, so the button that moves the keyboard is the way out there. The worst: a character maker left behind kept the screens drawing.
- Checked: tests, 61 browser scenes and the live page, clippy, cargo deny and gitleaks. Semgrep is still blocked.
- Software Android 13 with a made-up setting for the lower volume: installing the helper, both volumes after each change, the brightness of both screens, and typing.
- Not tried: a Thor. Whether the letters stay, and whether both real screens and speakers follow, only Costis can see.

## 2026-12-25, build 0.13.2

- Found: `Keyboard.java` followed Android's rule that hides an on-screen keyboard while a hardware keyboard is attached. The Thor's built-in buttons may count as one. Now the keyboard answers Android's question with yes.
- Checked on the simulated Thor (Android 13) with a hardware keyboard reported ("qwerty") and `show_ime_with_hard_keyboard` 0: the keyboard comes up for the search field of Android's settings. The quick menu's Keyboard key turned it on, chose it and showed it over a page without a text field, after it had been switched off.
- Checked there too: the quick menu's ten keys, the notifications list, Back, and Clear all.
- Sentinel review: 1 blocking finding (notifications readable on the lock screen) and 10 smaller ones, fixed. One stays for 0.14.0: the touch area of the locked brightness key in the preview's own strip.
- Confirmed by the player on the real Thor with 0.13.1: brightness on both screens once "Change brightness" is allowed, and no missing letters.
- Not checked: the keyboard and the quick menu of this build on a real Thor.

## 2026-12-25, for build 0.14.0: a better search for covers

- The search first gets GitHub's list of the pictures that each libretro collection really has, and only asks for those. That also finds the systems whose pictures have other names than the lists of games: Wii U, Amiga, Amstrad CPC, X68000 and Game & Watch. GitHub answers 60 such questions an hour. After that the search works as before, by trying. `Web.java` may ask api.github.com for these lists and nothing else.
- Names match more loosely: spaces, dashes and accents don't matter, II is 2, and region letters such as (U) and numbers in front are understood. The number of a disc or card in the file name decides. A part of a title only counts if no other game could be meant, and never if the list has a game with just that name.
- PS3 covers come from GameTDB. NES also looks among disk games, Amiga among CD32 and CDTV, NAOMI among Atomiswave and arcade. PC-88 is new.
- A game whose box nobody has gets a picture of its title screen, after SteamGridDB had its turn. Every later search looks for the box again.
- Measured without the app's network: 1,800 real names from 30 systems, half of them written the way people do, answered from copies of the real lists. 0.13.1 found 1,225 pictures, this finds 1,698, 68 of them screens. Two pictures had a title that wasn't the same word for word, both the same arcade games. Without GitHub's lists it finds 1,465.
- The keyboard has "Get key" for SteamGridDB, Steam and RetroAchievements. Coming back with Home keeps the keyboard open, so the key can be pasted.
- Checked: all tests, 62 browser scenes and the live page, clippy and cargo deny.
- Not tried: a Thor, an Android build, GitHub's list of these collections over the network from the app, and signed in on the three websites. No second reviewer has read this yet.

## 2026-12-25, for build 0.14.0: more places to look for covers

- Costis asked for more scraping services, so that no covers are missed. A game that the free collections don't have is looked for in this order: IGDB, RetroAchievements, SteamGridDB, Steam's store, small scans of GameTDB for Wii and GameCube, and last a picture of its screen.
- IGDB needs the player's own ID and secret, which Twitch gives for free. RetroAchievements uses the account that is there for the trophies. Both get asked for the whole list of a system, so they never see the player's list. RetroAchievements is then asked for the boxes of single games. Steam's store is asked by title, without an account, and only for PC, Switch, Wii U and PS3.
- A site that refuses a key, wants fewer questions or doesn't answer is left out for the rest of the search. Before, a wrong SteamGridDB key also dropped the pictures of the screen for the games that waited.
- The secret goes to id.twitch.tv and the pass that comes back to api.igdb.com, both in the body or a header. The key for RetroAchievements is added in `Web.java`, so no log of questions has it.
- Asked for real from the build machine, through `Web.java`: a search in Steam's store, pictures of RetroAchievements, IGDB and GameTDB (200), and wrong keys at RetroAchievements, Twitch and IGDB (401, 400, 401).
- Checked: all tests, 63 browser scenes and the live page, clippy.
- Not tried: a right key for IGDB or RetroAchievements, an Android build and a Thor. No second reviewer has read this yet.
- Left out: ScreenScraper wants the maker of an app to register it first. TheGamesDB gives out keys by hand and allows 1,000 questions a month. The Arcade Database asks for a message before an app uses it.

## 2026-12-25, for build 0.14.0: the lower screen during a game

- Costis meant the lower screen while a game runs. It is new: the game floats in light of its own colors and follows a finger, the clock rolls, cards about the game take turns, touches make rings, and a new achievement gets the screen for 7 seconds. After 45 seconds it settles into the dark, like Cocoon's Now Playing view, and 90 seconds later it draws one picture a second.
- HOME, games and apps on the lower screen had glass shelves for a few hours. Costis liked them as they were, so they look like in 0.13.2 again, with the live wallpaper behind them and the new font. Compared side by side in the browser.
- Two more wallpapers, Symbols and Dot grid. No picture of a wallpaper from iiSU or Cocoon could be found to compare them with.
- Achievements have a page with badges. A signed-in player's badges are asked for every 90 seconds during a game.
- When an update turns the keyboard or the AYN button off, Cartigan notices and puts the keyboard back or opens its switch once.
- Fixed from the code review: textures stay on the graphics chip during a game, a wallpaper that fails takes the page with it, panics leave no trace, going back to old choices holds up the screens.
- Sentinel read `44e0fcb..9211d17` including both merges for covers, without blockers. Fixed after it: the panel could stay bright, "This week" counted time twice, the panel never rested, a cancelled IGDB change lost the old key, the badge page after looking again, a hidden celebration took a tap, Home could be ignored once after a website, and a turned game with reduced motion.
- Not tried: a real Thor, so neither speed during a game nor heat is measured, and right keys for IGDB and RetroAchievements.
- Run on a software Android 13 with two displays: updated from 0.13.2 with the keyboard and the AYN button still on, a game started in a stand-in for the emulator, the lower screen went on and settled, Symbols on both screens, and a cover search with the real servers.
- That run found a mistake: when only GitHub's lists couldn't be reached, the whole search ended with "No connection". It goes on without them now, and a test checks it. A sentence on that page was cut off and is shorter.
- That GitHub answers the app's question for those lists hasn't been seen, because this machine's proxy only lets it ask about this repository.

## 2026-12-25, after 0.14.0: JamesDSP

- Costis asked for JamesDSP. It is GPL-3.0 and Cartigan is MIT, so its code can't be built in. It takes no orders from other apps either. Cartigan now has a switch that turns its own equalizer off and opens the JamesDSP app, or its page at F-Droid. The coordinator picked this way for Costis. Cartigan's equalizer stays the default, and the switch says that games sound a little later with JamesDSP.
- When the JamesDSP app is removed, Cartigan's equalizer comes back by itself.
- Checked: 116 app tests, 71 browser scenes and the live page, clippy for all three targets, javac. Not tried: the real JamesDSP app, and how much later games sound on a Thor.
- Discord only gives out its Social SDK after someone with access to the app's page fills in a form there.

## 2026-12-25, for build 0.14.1

- A search for covers is saved every five seconds and when another app comes in front. Before, turning the device off during a search lost everything it had found, which showed when the simulated Android was stopped in the middle of one.
- A new achievement comes straight out of the dark. Measured frame by frame in the browser: no flash. The list of achievements glides, and a game's page fades in.
- Checked: all tests, 71 browser scenes and the live page, clippy for all three targets, javac. On the software Android: the update from 0.14.0, Cartigan's equalizer in Android's sound system, and the way to JamesDSP's page.
- The Sentinel review found no blocker and six smaller things, all fixed: covers that arrived in the first seconds behind another app were not saved, JamesDSP's page offered to get the app until the list of apps was read, its message named an equalizer that was off, the achievements list still slid on the way back from a game and dropped its first highlight, and the light after the dark ignored Reduced motion.

## 2026-12-25, after 0.14.1: descriptions, pictures and videos

- Costis asked for descriptions, screenshots, videos and everything else, used like Cocoon and other frontends do. Read from ES-DE now too: logos, fan art, screenshots, title screens, videos, players and rating. A search adds what is missing: descriptions from Wikipedia, IGDB and Steam, whose name stands under the text, screens and logos from libretro, and screens, logo, wide art, rating and a short trailer from Steam.
- Used on a new page about each game (Details, Story and pictures), beside a game that rests on the upper screen, and in the cards during a game. HOME looks as before.
- `Web.java` lists two more places: `en.wikipedia.org/api/rest_v1/page/summary/` and `video.akamai.steamstatic.com/store_trailers/`.
- Videos have 500 MB unless the player picks something else. The first search by itself leaves them out, because nobody agreed to that much data yet. Both are our choice, not yet confirmed by Costis.
- Videos of older games only come from the player's own ES-DE folder. ScreenScraper has them, and wants the maker of an app to register it first.
- Asked with the real servers for four games: all four got pictures, two everything. Wikipedia answered this shared address with "too many requests" for one of the other two. The search waits a minute then, three times in a row at most, and leaves the rest for the next one.
- Not tried: a real Thor, videos on Android, and right keys for IGDB and SteamGridDB.
- A review by an agent that didn't write it had ten findings. Eight are fixed: a lost answer from Wikidata counted as asked, the sweep of the art folder was slow for large libraries, the still page was drawn all the time, a full video space was tried again and again, one large file counted as a full space, the counts on the search page were made for every frame, an old printed back stayed, and a busy picture server got no rest. Pictures besides covers got a limit of 1 GB too, and Off only removes files when the player leaves the page. Open: IGDB's lists take tens of MB for the largest systems while a search runs.
- Checked: 126 app tests, 74 browser scenes and the live page, clippy for all three targets, javac, cargo deny. Not run: parity/run.py, gitleaks and semgrep.
- Not tried: a real Thor, videos on Android, and right keys for IGDB and SteamGridDB.

## 2026-12-26, 0.15.0: the Thor's own settings, and videos on Android

- The Power page and the quick menu change the Thor's performance mode, its fan and the lights of its sticks. The helper app writes the settings (version 2, so it asks to be updated once). It only takes values that are known, refuses a quiet or stopped fan at a higher speed, and leaves a value alone that it doesn't know.
- The Sentinel review found no blocker and six things, all fixed: an answer that came after the page closed, a fan shown as off when it wasn't known, unknown values in the helper, a choice that jumped to another row, an old page after a change, and Up from the row of three.
- Pull request 17 (descriptions, pictures, videos) is merged.
- On the software Android: a video from the ES-DE folder plays beside its game with the right place and corners, stops for the next game, another app and sleep, plays again after waking, and a touch reaches the screen below it. The settings of the Thor change, and high performance moves a quiet fan to smart.
- Checked: all tests, 75 browser scenes and the live page, clippy for all three targets, javac for both apps, parity with the Java of R370 (21,000 of 21,000, leaving out the new pictures, videos, players and ratings, and descriptions after 820 characters), cargo deny, gitleaks.
- Not run: semgrep, its rules can't be downloaded here. Not tried: a real Thor, and a search for new pictures and videos on Android.

## 2026-12-26: devices with one screen

- Costis asked for Cartigan on one screen, and wants it like iiSU and Cocoon there. Cartigan counts the screens itself. With one it shows one scene that fills the screen: the large game with its name, the folders or games in one row in front of it, and any other page as a card that slides in. An upright phone keeps the lower part for the pages. The Thor keeps its two screens.
- A game that waits has a "Jump back in" button in the row. Settings about a second screen are hidden, and in a wide window also those about layout and columns.
- A phone without its own buttons can be turned. A handheld stays wide.
- A tap on Cartigan's icon counts as the Home button now, on the Thor too, so a game that waits stays inserted.
- A reviewer who didn't write it found no change with two screens. On one screen, manuals were hidden behind their own card, a carousel that wasn't drawn still took touches, widgets were built again for each frame while their card came in, the AYN menu could open out of reach, and the dock covered a key in nearly square windows. All fixed.
- Run on a software Android phone with one screen: setup with a real folder, upright and wide, touch and controller keys, HOME, a folder. That run showed that menus covered their own explanation, so they are at the side now.
- Not tried: a real phone or handheld with one screen, and a game in an emulator on one. On a Thor, check that it doesn't turn when the lower screen is off. It would if its built-in buttons said that they are an external controller.
- Together with the descriptions and videos: a game's page fits its picture and video next to the card. In a wide window the row leaves no room for the pictures beside a game, so that setting is hidden there. A test checks that a video never covers the card. Videos on one screen were not tried on Android.
- cargo-deny, gitleaks and semgrep are missing on the machine that this was made on. No dependency changed.
- Tried on the software Android before the merge: one display with HOME, the page about a game with its video exactly on the picture, starting a game in a stand-in emulator, Home, "Jump back in", resuming, and a second display that appears during a game. gitleaks and cargo deny are clean. Open: a tall cartridge covers the clock on one screen.

## 2026-12-26, after 0.15.0: pictures without a limit

- Costis: "Downloaded pictures shouldn't stop". The limit of 1 GB for pictures besides covers was not their idea. The default is "No limit" now, and a saved 1 GB from 0.15.0 becomes that once. Off and the other sizes stay as choices, and videos keep their limit. A search now stops for pictures only when the storage itself is full, and says so.

## 2026-12-26, 0.16.0: Discord and one screen

- Costis asked for Discord and sent its Social SDK. Discord's terms let an app contain it but not hand it out by itself, so it isn't in this repository. `build.sh` adds it if `DISCORD_SDK` names the file. Without it the setting is hidden.
- Settings, Games, "Show the game on Discord" is off until the player turns it on. The Discord app on the same device gets the game, its system and the start time. Nothing is shown while paused, asleep or after ejecting. No sign-in and no key in Cartigan.
- The Sentinel review found a blocker: Discord's kit waits for the Discord app on the main thread and trusts it, so a faulty one could freeze or close Home. It runs in a process of its own now. Also fixed: a game that stayed after the window closed, an answer that the settings never showed, a game that was lost when the Discord app restarted, and two texts.
- Tried on the software Android with a stand-in for the Discord app: start, pause, resume, the stand-in stopped, crashing and hanging during a game. Cartigan and the game went on each time. Not tried: the real Discord app and a real Thor.
- Pull requests 18, 19 and 20 are merged: one screen, a clock that a tall cartridge covered there, and no limit for downloaded pictures.
- Checked: all tests, 82 browser scenes and the live page, clippy for all three targets, javac, cargo deny, gitleaks. semgrep's rules can't be downloaded here.

## 2026-12-26, after 0.16.0: a faster search with LaunchBox and ArcadeDB

- Costis: "Use all scraper websites and such to accelerate scraping". Up to 16 questions are on their way at once instead of 6. Every server has its own share (`finds.rs`, `width`), so a slow one keeps nobody else back. A busy one gets longer and longer rests.
- LaunchBox needs no account. Its maker offers the whole database to other apps as one file, new every day (110 MB, 530 MB unpacked). `cartigan-core/src/book.rs` reads it while it comes in, stores nothing of it, and took 3 seconds and 51 MB of memory here. Of 2,100 names from the No-Intro and Redump lists, it had 98 % with cover and description. It is read on Wi-Fi only (`ACCESS_NETWORK_STATE` is new for that), stops during games and behind other apps, and comes back only for games it wasn't asked about.
- Its pictures are large, so libretro's come first and LaunchBox fills what is missing. Wikidata and Wikipedia are only asked for what LaunchBox lacks.
- ArcadeDB needs no account either: story, pictures and a short video for arcade games, one connection at a time, as it asks. The page about a game names it and arcade-history.com as the source.
- Tried with the real servers and 104 games: 9 seconds instead of 28, and descriptions for 100 games. The old search had 2 descriptions by then, because Wikidata and Wikipedia had asked it to wait.
- Not used: TheGamesDB (a key only on request, with a monthly limit), MobyGames (a paid key), RAWG (forbids passing its data on), ScreenScraper (Costis has to register the app), Hasheous (needs a hash of every game file).
- A reviewer who didn't write it had ten findings, all fixed. The worst: a book that couldn't be read would have been downloaded again and again, and a dead ArcadeDB would have kept a search busy for an hour.
- Checked: 148 app tests, 82 browser scenes and the live page, clippy for all three targets, javac, cargo deny, and the Java that reads the book against the real server. Not run: parity/run.py, gitleaks and semgrep. Not tried: any of it on Android or a real Thor.

## 2026-12-26, build 0.17.0: a performance mode for each game

- Each game's page has a choice for the Thor's performance mode: as usual, standard, performance or high. It starts with the game. The Thor goes back to its own mode and fan on pause, on eject, after a failed start and at the next start after Android closed Cartigan during a game. What was changed is written down in the choices for that (`usualSpeed`).
- A mode that the player picks during the game stays. A fan that had to change for the game still goes back.
- A Sentinel review found nothing serious and five smaller points. Four are changed: the fan above, a refused way back that was forgotten, a button that didn't say that the helper is missing, and an old clock for the device's reports. Not changed: whoever has the older helper keeps it, so a fan speed of their own comes back as Smart.
- Pull request 22 is merged: LaunchBox, ArcadeDB and up to 16 questions at once. The merge had dropped `cartigan-core/examples/parity.rs`, which is back.
- Tried on simulated Android: the mode with start, pause, resume and Cartigan killed during a game, each time read from Android's settings. A real search with 23 games found 17 of 22 covers. On a mobile connection it leaves LaunchBox out and says so. On Wi-Fi the simulated line was too slow for LaunchBox's 110 MB: after 15 minutes the search gave up on it and went on with the others. So the end of that list was only read on a computer, never on Android.
- libretro's own picture for Okami (USA) on the PlayStation 2 shows another game. That is an error in their collection. "Change cover" helps.
- Checked: all tests, 83 browser scenes and the live page, clippy for all three targets, javac, parity, cargo deny, gitleaks. Not tried: a real Thor.

## 2026-12-26, build 0.18.0: a way out, a startup animation and the new logo

- After three starts in a row that ended early, or 40 seconds without a picture, a page of its own takes over on both screens (`Rescue.java`, `Starts.java`). It runs in its own process and never loads the Rust library. It offers another try, the choices from before the last update, fresh choices, a new list of games, a report, Android's page for Home apps and the one for Cartigan. Settings can undo both changes of the choices, also after the next update.
- The report holds how Cartigan ended lately, class names and places in its code. It has no messages, names of games or accounts.
- While Cartigan starts, the upper half of the logo falls from the upper screen onto its lower half (`entry.rs`). Any press skips it. It never shows with reduced motion or while a game waits. Settings, Device has a switch.
- Costis picked the logo with two uniform screens and liked the refined one. It is the icon now, also for themed icons.
- Two older faults are fixed: "Reduce motion" didn't reach the keyboard and the quick menu, and opening Cartigan from its icon and then pressing Home left two copies running.
- A Sentinel review had twelve findings, four of them serious: a crashing scan that would have repeated forever, a count that was cleared too early, the page's second window staying over other apps, and play time and a waiting game that weren't carried over. All are fixed.
- Tried on simulated Android: three real crashes, of Java and of the library, bring up the page. The report, the older choices, the fresh choices, the new list and both pages of Android work. The startup animation was only watched in the browser preview.
- Checked: all tests, 85 browser scenes and the live page, clippy for all targets, javac, cargo deny, gitleaks. Not run: parity, because the reader of the games did not change. Not tried: a real Thor.

## 2026-12-26, build 0.19.0: your own wallpapers and looks as files

- Settings, Home has "Your own picture". Android's file picker opens, and the picture is copied into Cartigan's own folder, scaled so it fills the larger screen (`Pictures.paper`). Each screen can have its own. They drift slowly while the moving wallpaper is on.
- Names stay readable: the theme's color lies over the picture only as far as nine tenths of it need it for a contrast of 4.5, and what is left stops where large letters still have 3 (`paper.rs`, checked in the shader for every pixel). The colors get back what the haze takes.
- A look is one file with the theme, wallpaper, pictures, layout and folder colors (`style.rs`). Names of the player's own groups are left out. Opening one keeps the look before, also over a restart, and one press changes back.
- Pictures in a file from someone else are decoded and written anew by Android. Names of files in it are never used.
- A Sentinel review had nine findings, all changed: a nested file that could have ended Cartigan, the look before that was lost at a restart, the cursor landing on another setting, contrast in small bright spots, a missing picture that stayed, a backup text that didn't mention pictures, a hidden lower picture in a file from one screen, memory, and a repeat upload that could come late.
- Tried on simulated Android: a picture for each screen, a saved look, a changed look with one picture, the way back, and a file with two million open brackets.
- Checked: all tests, 88 browser scenes and the live page, clippy for all targets, javac, cargo deny, gitleaks. Not run: parity, because the reader of the games did not change. Not tried: a real Thor.

## 2026-12-26, build 0.20.0: a keyboard that finishes words, and round buttons that bounce

- Costis saw that the top of the round buttons is darker, and sent a picture. The shine began 5% below the edge, so a rim of the darker color stayed above it. It now begins at the edge, also on the large key, Eject and the keys of both keyboards.
- The round buttons give way, jump past their place and come back. What they open waits 0.14 seconds for that, or not at all when another press, Home or the AYN button comes first. It is dropped if the page changed in the meantime.
- Round buttons, games, rows of settings and other keys each have a press sound of their own. Folders, switches, pages, Back and letters already did.
- Both keyboards offer up to three words that finish or mend the one being typed (`words.rs`, 30,000 English words). Never in passwords, addresses, names, numbers or where an app doesn't want it. Nothing typed is kept, logged or sent. The list is CC BY-SA 4.0, and its credits are in the app as `words-license.txt`.
- Pull request 28 is merged: folders open and change more smoothly on one screen.
- Two Sentinel reviews had 9 and 7 findings, all changed. Two worth knowing: the page with signs on the system keyboard could crash it since 0.16.0 or so, and a waiting press could have landed on another page.
- Tried on simulated Android: typing in Messages, the page with signs, a suggestion taken by finger and with a controller. That needed a longer time limit in the test build, because the simulated device answers slower than the 0.3 seconds after which the keyboard stops asking an app for its text.
- Checked: all tests, 90 browser scenes and the live page, clippy for all targets, javac, cargo deny, gitleaks. Not tried: a real Thor.

## 2026-12-26, build 0.21.0: grid sizes, details, search, a charging animation and glossy bubbles

- The right stick steps the grid from 1 by 1 to 5 by 5 and starts over, for games, apps and the folders of the HOME menu. Both directions show exactly that many on the Thor's lower screen. In a list it brings the grid back first. Changing between grid, shelf and lists is in Menu and Edit now.
- The left stick opens the details of a game and closes them. Among the folders it opens the search.
- The search takes words in any order and names of systems, and shows the first three results with their covers above the keyboard. It has a round button on every page of folders and games.
- When the charger goes in, light spreads from the plug (`charge.rs`): from the middle of the lower edge on a Thor, by rotation on a phone, from the middle without a cable. Settings and the battery page can turn it off.
- The round buttons are bubbles, drawn in the shader (`bubble` in cartigan-gl): a bright rim, thin colors of a film, a window and a spot of light at the bottom.
- Twelve colors for the keys and chosen rows, each made lighter or darker until it has a contrast of 4.5 on its panel. The five round buttons at the bottom can be chosen from the fourteen in Menu. Both are part of a look.
- The folder or game no longer vanishes at once on the upper screen when Music or the avatar opens. "Pull one" could bring back a game that was kept for someday right away.
- Pull requests 30 (a vibration for every sound), 31 (current emulators) and 32 (less work and memory while nothing moves) are merged.
- Pull requests 33 (the page about a game with a strip of pictures and videos) and 34 (a character that moves by itself, answers a touch and has more to wear) are merged. A review of the second had six findings, all changed: among others the profile picture snapped back after a poke, the party hat was cut off at the top, and a finger on the character took the touches of the other screen.
- A Sentinel review had eleven findings, all changed. The worst: another size chosen in Settings could leave the page of folders empty until the next press, the charger chimed over a running game, and names of systems with two words were never found.
- Tried on simulated Android: both sticks, a game found with the search, started and paused, a video that plays on while it grows, the charging animation over both screens, Japanese titles and the vibration for the charger. Android's own charging vibration goes before Cartigan's where it has one.
- Checked: all tests, 99 browser scenes and the live page, parity, clippy for all targets, javac, cargo deny, gitleaks. Not tried: a real Thor.

## 2026-12-26, pull request: descriptions, facts and pictures look better

- Costis asked for a better way to show what the search finds. The page was looked at with seven real games first. The picture was small on a dark screen, a logo stood under a title screen with the same logo, both screens had the same line of facts, texts broke off in the middle of a sentence, and only five pictures fit.
- "Story and pictures": the picture is larger, with the logo, hearts for the rating, the maker and the year beside it. A on the chosen picture or video gives it the whole upper screen. Facts have bubbles. The story ends its pages with a sentence where it can, and what it doesn't need goes to the pictures. Their strip scrolls and ends with "Find more".
- The page of a game has the same facts. Beside a game that rests, the left print turns through all pictures once. The cards during a game have a picture, and up to three lines without a cut.
- A video that gets another size plays on, and on the whole screen all of it shows, also in 4:3.
- An independent review had seven points, all changed. The worst: a long story without pictures pushed "Find more" off the screen. Also: Japanese text lost its end, a part of the strip outside a single screen's page could be pressed, and a video that arrived during the page took the place of the chosen picture.
- Checked: all interface tests, 91 browser scenes and the live page, clippy for three targets, javac. Not tried: Android, where the video that plays on is new, and a real Thor.

## 2026-12-26, build 0.22.0: memory cards, a TV, the lower screen for games, and smoother pages

- Games on a memory card that is out stay as ghosts with everything written down about them, don't start, and come back with the card (`cards.rs`). New games on it are found then, but never during a game.
- With a controller connected, a TV shows folders and games in one picture and the lower screen rests. "On a TV" in Settings changes that.
- Pull request 35 is merged: the screen that a system or one game opens on, PS Vita, Xbox and Xbox 360, and emulators that Android 13 refused to open.
- The grid zooms from one size to the next, and the details fade in and between pictures. These were three hard cuts.
- Android ignores Home while the lower screen has the focus. With the AYN button allowed, Cartigan's service hears it and leads back. It answers first and covers the game after, or Android goes Home as well.
- A Sentinel review had four findings, all changed: the black lower screen could stay away after sleep while docked, a game below could play on under Cartigan after waking up, a card that came back during a game that closed itself wasn't read, and a hint promised a tap that did nothing where the lower screen is Android's main one. Emulators that open through a page that closes itself no longer count as a tap on the upper screen in the first three seconds.
- Tried on simulated Android: a virtual card out and back, a simulated controller and TV and unplugging both, a stand-in emulator on the lower screen with a tap, Home, sleep and wake. Sleep while docked was not tried, nor "Both screens" as a choice.
- Checked: all tests, 102 browser scenes and the live page, parity, clippy for all targets, javac, cargo deny, gitleaks. Not tried: a real Thor, card, TV or controller.

## 2026-12-26, build 0.23.0: websites on both screens, and collections of other launchers

- Web opens inside Cartigan (`surf.rs`, `Surf.java`): the page on the upper screen, and a touchpad, the address, kept websites and Cartigan's keyboard on the lower one. The sticks move the pointer and the page. Nothing connects before a website is chosen. Only https opens. Files, place, camera and microphone stay closed to pages. With one screen, or on a TV, the player's own browser opens as before.
- Typed text goes to the page and nowhere else: it is not saved, suggested or logged, and it is dropped if the page or the field changed in the meantime.
- Pegasus files and the pictures, videos and manuals that the lists of Batocera, RetroPie and Recalbox name are read (`collections.rs`). They only fill what ES-DE left open, and nothing is changed in them.
- The details page stays black while its pictures change. The wallpaper shone through before. Found by the thread that films the trailer.
- A Sentinel review had eight findings, all changed. The worst: a very long address could leave the name of the website before it in sight, and text could land in a page that had replaced the one it was typed for. A library that would get too large loses pictures of other launchers instead of failing.
- Tried on simulated Android, before the review changes: opening the page, typing an address, and a page that crashes, which closes and leaves Cartigan running. The web view of that Android crashes on the test page in its own test browser too, so the pointer, links, text fields and full screen were not tried there. The simulated Android was stopped at the end of its time. The scripts for text fields were run in Chromium, taken from `Surf.java` as they are.
- Checked: all tests, 105 browser scenes and the live page, parity, clippy for all targets, javac, cargo deny, gitleaks. Not tried: a real Thor, and any real website.

## 2026-12-26, build 0.24.0: updates from Settings

- Settings, System, Version looks for a newer build when the player presses it (`update.rs`, `Update.java`). It reads `downloads/latest.json`, loads the file, checks size, SHA-256, name, version and maker, and Android asks before it installs. Nothing is looked for by itself, and the question never comes up over a game.
- `downloads/latest.json` is written with every early build from now on.
- A Sentinel review had six findings, all changed. The worst: Android 13 tells the maker of a file only when asked in the older way, so every update would have been refused. Also: an answer about an older installation counted for the current one, and other apps could have sent an answer on Android 10 to 12.
- Checked: all tests, 106 browser scenes and the live page, clippy for all targets, javac, cargo deny, gitleaks. Not tried: Android at all, because the simulated one had reached the end of its time, and a real Thor. The first real try is the build after this one.

## 2026-12-26, build 0.25.0: looks and theme colors

- Costis asked to continue. Chosen from what they asked for before: more customization, polish and speed.
- `looks.rs`: a page with eight ready-made looks and four places for the player's own. `dress.rs`: any theme in 12 other colors with the same luminance, so contrast stays, a dark theme from 7 in the evening to 7 in the morning, and half a second of fading between colors and wallpapers.
- Speed: with 2,000 games every page takes less than 0.2 ms of processor time per frame on the build machine, so 120 Hz isn't limited there. Taking in a library got about 30 percent faster (10,000 games: 44 to 31 ms). These are not device numbers.
- A Sentinel review had seven findings, all changed. The worst: trying a second look after going back lost the look from the start.
- Checked: all tests, 108 browser scenes and the live page, clippy for all targets, cargo deny, gitleaks. Not tried on Android or a Thor.

## 2026-12-26, build 0.26.0: transitions, and websites on both screens like on a DS

- Costis asked for refined transitions to menus and grid sizes at 120 Hz. `regrid.rs`: with another grid size everything glides and grows from its old place to its new one, and lines flow like text, so nothing crosses. `passage.rs`: a menu that is closed halfway turns around with its speed, and quick paging keeps it. The pictures for the first transition are ready before it starts.
- Costis asked for a better web with the DS feature. This reading of it isn't confirmed yet: the whole page above and a close-up below (`Twin.java`). The page is on a hidden screen twice as fine as the upper one, and both screens show its pictures. A device that can't do it gets the pad after 4 seconds, by itself.
- A Sentinel review had nine findings, and a second look at the changes five more. All changed. The worst: lists and questions of a website would have opened on the hidden screen, a page that closed in the background stayed in memory, and quick presses of R3 doubled the work each time.
- Checked: all tests, 112 browser scenes and the live page, clippy for all targets, javac, cargo deny, gitleaks. The scripts for lists and fields were run in Chromium, taken from `Surf.java` as they are. Not tried: Android at all, so the close-up has never run, and frame rates on a Thor.

## 2026-12-26: new sounds and music (for the build after 0.26.0)

- Costis asked to improve all sound effects and music. Measured first: hardly anything in the six tracks was above 2 kHz, most of the rest was below 120 Hz, where small speakers play little, and they started over after 61 to 116 seconds without ever changing. The melody often held a note a semitone above a note of the chord.
- `instruments.rs`: felt piano, electric piano, marimba, kalimba, harp, vibraphone, glass, flute, strings, bass and six drums. All computed, no recordings. The six melodies stay. Each got a second verse and an arrangement of 122 to 189 seconds, and chords give way to the notes that the melody holds. `room.rs` has a larger room.
- `audio.rs`: every sound is new, in three versions that take turns. Chimes move by at most two semitones, so they fit the key of the music. Their rhythm stayed, so the vibrations still match. What seems loud is measured, and every sound has its own target.
- Fixed: `Sounds.java` stopped at 40 sounds when there were 42, so the clicks for other keys and for the charger never played on Android.
- Speed on the build machine: 0.9 to 1.3 percent of one core while music plays, about as before. `cargo run --release -p cartigan-ui --example listen` writes everything as WAV files.
- Checked: all tests, 108 browser scenes and the live page, clippy for all targets and Android, javac. Nobody has listened to it yet: levels and brightness were only measured. Not tried on Android or a Thor. No Sentinel review yet.

## 2026-12-26, build 0.27.0: stamp book, new sounds and music, music player

- `stamps.rs`: twelve stamps in bronze, silver and gold from numbers that Cartigan already keeps, a level, and frames for the profile picture. A library with history gets its first stamps quietly, later ones are celebrated between games. The page is the last one behind Menu, so nothing else moved.
- Brought in: the new sounds and music (PR 43) and the music player for own songs (PR 44), both from their own threads.
- A Sentinel review of everything together had nine findings, and a second look three more. All changed. The worst: one odd number in a song's tags, or one folder that can't be read, would have lost the whole list of songs, songs with a wrong length were cut short, and news about covers dealt the shuffled list again.
- Also changed: the tracks were 2 to 3 dB louder than before at the same setting, now they are about the same. Searching for songs and covers waits while a game runs.
- Checked: all tests, 117 browser scenes and the live page, clippy for all targets and Android, javac, cargo deny, gitleaks. Not tried: Android at all, so no song from a real folder has played yet, and nobody has listened on a Thor.

## 2026-12-26, realistic cartridges

- Costis asked for better cartridge models and more realistic inlaid art. `media.rs` sorts the systems into eleven molds and a disc, and `stage.rs` has their measures. They are Cartigan's own shapes, without logos.
- Recesses, ribs, contacts and the seam are computed in the shader (`solid.rs`) and add no triangles. The label lies 2.6 units deep: the edge of the recess covers it from the side and throws a shadow on it. The tiles in the grid have a recess too.
- A cover fills its label. If more than 44 percent would be cut off, it takes a part of the label and the title stands beside it.
- Speed: both screens together take 2 to 5 percent longer per frame without a graphics chip (365 to 374 ms with the usual grid, 352 to 369 ms with a dense one). Not measured on a Thor.
- Costis asked for no plastic wrap. Games that were never opened look like all others now, and the setting is only about wear.

## 2026-12-26, build 0.28.0: realistic cartridges

- Brought in the new cartridge models from their own thread (PR 45), without plastic wrap.
- In the music player, the old cover glides out and melts into the next one when another song starts. It used to vanish for a tenth of a second.
- A Sentinel review had five findings, four changed: the back of PSP games was cut to a pill shape, made-up labels on some systems showed the title twice, the light on the cut corner of DS cards ran along the whole wall, and a test that would have missed the first one. Not changed: a tall cover on a wide label loses up to 39 percent, because covers that fill the label are the point of the new models.
- The solid shader now uses all 16 vertex attributes that OpenGL ES 3.0 guarantees, so the next one needs a texture or a uniform.
- Checked: all tests, 117 browser scenes and the live page, clippy for all targets and Android, javac, cargo deny, gitleaks. Not tried on Android or a Thor, so neither the shaders nor their speed.

## 2026-12-26, every system takes its games its own way (for the build after 0.28.0)

- Costis asked for a custom loading animation for every system, like how the cartridge gets loaded. `machines.rs` has a machine for each of the 59 systems as plain data: front doors, slots, lids, trays, handhelds that turn around or fold open, home computers and cabinets. They are Cartigan's own shapes, without logos. `loading.rs` has the one timeline that they share. Systems that the player adds get a plain console or a disc player.
- It takes 2.1 seconds instead of 1.1. Any button still skips it, B still cancels it, and "Insert it quickly" keeps the old short drop.
- Three new sounds with vibrations: a catch, a lid that closes, and a small motor. Nobody has listened to them on a device.
- An independent review had five findings, all changed. The worst: every key of a home computer was its own molded piece, 85 on one of them. Blocks of many small keys are painted on now.
- Speed without a graphics chip: a frame of the insert takes about as long as one of the shelf (247 to 306 ms against 252 to 294 ms). Not measured on a Thor.
- Checked: all tests, 121 browser scenes and the live page, clippy for all targets, gitleaks, and cargo deny for licenses, bans and sources. Not run, because their servers can't be reached from here: the advisories of cargo deny, and semgrep. Not tried on Android or a Thor.

## 2026-12-26, refined loading animations (for build 0.29.0)

- Costis asked to refine them, add more details and make sure that nothing clips. A new test moves every game into its machine from three starting angles and looks at 85 moments of each: is a part of the game inside a part of the machine, or is anything outside the screen? 34 of the 59 systems had at least one such place. None is left.
- A second test checks that every part stays on its face and that no two raised parts, openings or lights cut through each other. It found, among others, vents that ran under the slot of the SNES, N64 and Master System.
- Details: controller sockets with contacts, rubber feet, a seam around the body, openings with depth, screws and battery doors on the backs, vents with lit edges, spindles and lenses under disc lids, trays with a bowl, and two to four parts more on nearly every machine. Still no logos.
- Movement: the machine dips when the game lands, a disc starts to spin while its lid closes, and covers open only when the machine stands still. No jumps, measured at 120 frames per second.
- An independent review had six findings. Changed: the first test let doors pass that stayed in the way, which hid four that brushed the game (Switch, Vita, PSP, Peanuts Native), a click that came too late, a battery door over two screws, a test name that promised too much, and machines for added systems weren't tested. Not changed: ColecoVision has 33 molded parts, one more than planned.
- Speed without a graphics chip: 244 to 293 ms for a frame of the insert, 256 to 274 ms for one of the shelf. Not measured on a Thor.
- Checked: all 358 tests, 121 browser scenes and the live page, clippy for all targets, fmt, gitleaks, and cargo deny for licenses, bans and sources. Its advisories and semgrep can't be reached from here. Not tried on Android or a Thor.

## 2026-12-26, build 0.29.0: a machine for every system, and music of other apps

- Brought in the insert animations with a machine for each of the 59 systems from their own thread (PR 47).
- The AYN quick menu shows what another app plays, with its cover, and can pause it, skip or open it: `Players.java` and `QuickMenu.java` over a game, `guest.rs` in Cartigan. Android gives this to whoever may read the notifications. It stays in memory, is never saved, logged or sent, and doesn't show on a locked device.
- `Remote.java`: buttons on headphones and Bluetooth speakers play, pause and skip Cartigan's own music, and see which song it is. They go to other apps while a game or another app has the speakers. When the headphones come off, the player's own songs pause.
- Album cover lookups tell MusicBrainz the version and the public GitHub page (PR 49). Costis agreed to that.
- Two Sentinel reviews had thirteen findings, all changed. The worst: a press on pause in the quick menu showed only after 0.7 seconds, and pressing Next again and again could have hit a Thor setting when the row left for a moment.
- Checked: all tests, 123 browser scenes and the live page, clippy for all targets and Android, javac, cargo deny, gitleaks. Not tried on Android or a Thor, so neither the media buttons nor the speed of the machines.

## 2026-12-26, vibration and timing of the loading animations (for the build after 0.29.0)

- Costis asked to refine the loading animations and add haptics. Until now every cartridge was heard and felt about 0.1 seconds after the picture showed it landing, and nearly all machines felt alike.
- `machines.rs` has one list per kind of machine of what is heard and felt, and when. A test holds every knock to within 0.03 seconds of the picture, and another makes sure that no vibration swallows the next one on Android.
- Five new sounds, each with a vibration in the same rhythm: a machine that comes to stand, a cartridge along its rails, a small card that clicks in, a disc on its spindle, a floppy drive that looks for its first track. Handhelds feel lighter and sound quieter than consoles.
- Skipping or taking the game out stops the vibration at once. A disc has faded out when the game takes over. "Insert it quickly", less motion and Off are as before.
- Also new: a small run-up before a game goes in, machines rock when it lands, a power button goes down on eleven machines, and the light of a floppy drive flickers whenever its head moves.
- An independent review had two findings, both changed: the closing tray was often not felt, and a skip at the wrong moment could let a disc go on.
- Checked: all 364 tests, 123 browser scenes and the live page, clippy for all targets, fmt, gitleaks. Nobody has felt or heard it on a Thor yet.

## 2026-12-26, sharper and more accurate cartridges, cards and discs (for build 0.30.0)

- Costis asked for higher resolution, more accuracy, and high quality renders and textures. Still no plastic wrap and no logos.
- Materials: molded plastic has a fine grain from a texture that Cartigan makes itself. New for the machines: glass, polished plastic, brushed metal, rubber and wood (`Matter`), fronts that slope or get smaller (`Cut::slope`, `Cut::taper`), and round knobs that are true circles.
- Shapes: a raised plate with lowered sides and two screws on SNES games, plates for the names, arrows, screws on the backs, and contacts in an opening at the lower end. Lynx, Game Gear, Jaguar and the Atari, ColecoVision and Intellivision games have molds of their own. PC Engine cards and PSP discs have the right thickness. Measures from consolemods.org. Older games of the Atari kind are thicker in reality than here.
- Discs: the print starts at 46 of 120 mm, with a mirror band inside it, and the read side has its color, black for PlayStation.
- Pictures: covers keep up to 1024 by 1024 pixels (704 by 1024 before, so wide ones gain most). One that is enlarged goes through a sharper filter.
- For 120 Hz: solid parts are drawn from the front to the back, so that hidden ones cost nothing, there are two coarser meshes for small parts, and the ground under a label skips the light. Without a graphics chip, a frame of the grid takes 350 to 357 ms (338 to 382 before) and one of the insert 289 to 297 ms (270 to 284 before). Not measured on a Thor.

## 2026-12-26, build 0.30.0: high quality, developer settings, refined menus

- Costis asked for higher resolution everywhere, 120 Hz for every animation, a developer section, and more refined menus.
- Pictures: icons, folders and the AYN menu were drawn again at two to three times the size, pictures beside a game and album covers load larger, and what lies on the ground has a real contact shadow. Full-size pictures share at most 96 MB.
- Merged from their own threads: the character with materials and shadows (PR 53), cartridges, cards and discs after the real measures (PR 54, 55), vibration and sounds of each machine (PR 51), album covers at 1200 pixels (PR 52). The 59 rebuilt machines follow in the next build.
- 120 Hz: the calm half speed starts after a minute instead of ten seconds and can be turned off. New characters are made on a thread of their own. Opaque parts are drawn front to back, with coarser meshes for small ones.
- Settings, Developer: frame rate, every loading animation one after another with a count of the frames that were on time, how long full speed lasts, both screens, graphics chip, pictures in memory, loading pictures again, the device report and Android's developer options.
- Menus: an icon and color for each row, real switches, arrows where left and right change a choice, one sheet for all settings, larger groups with icons, a scroll mark, round keys in the AYN menu.
- Two Sentinel reviews had eleven findings. Ten changed. Left: sending large pictures to the graphics chip in one call, whose cost only a Thor can show.
- Preparing a frame on the processor takes up to 0.2 ms here. What the graphics chip needs is unknown until a Thor shows it.
- Checked: all 377 tests, 126 browser scenes and the live page, clippy for all targets and Android, javac, cargo deny for licenses, bans and sources, parity with R370, gitleaks. Not tried on Android or a Thor.

## 2026-12-26, loading animations with machines after the real ones (for the build after 0.30.0)

- Costis asked for higher resolution, more accurate machines with high quality materials, at 120 Hz. All 59 machines are redone after photos of the real ones: stepped and slanted bodies, molded keyboards with letters, ribbed surfaces, metal, wood, rubber and glass, and printed labels. The photos were only looked at. There are no logos and no names of brands on them.
- Speed: preparing a frame of both screens takes about 0.1 ms on the build computer. The heaviest machine went from 204,000 to 74,000 triangles, because parts with nearly sharp corners now use the coarse mesh. The graphics chip of a Thor was not measured. "Show frame rate" counts the frames of the last insert there.
- Handhelds still feel lighter than consoles, although their models are larger now.
- The shadow of a handheld touches its lower edge.
- An independent review had ten findings. Changed: seven machines pressed the wrong button or none (the eject lever of the SNES, for one), the slot of the NAOMI floated in front of the cabinet, two bodies shared a surface on five machines and could flicker, the gap around low buttons was painted over them, the letters of the Game Boy Color looked too much like the real logo, and a line on the DS was never drawn. New tests hold the first two. Kept: the heft of all machines follows the new formula, and turned parts aren't tested for crossings.
- Checked: all 380 tests, 126 browser scenes and the live page, clippy for all targets, fmt, gitleaks, and cargo deny for licenses, bans and sources. Its advisories and semgrep can't be reached from here. Not tried on Android or a Thor.

## 2026-12-27, build 0.31.0: the rebuilt machines, frame costs, softer menus

- Merged from their own thread: all 59 machines (PR 56). See the entry before this one.
- Settings, Developer: "Show frame rate" also tells how long Cartigan takes for a frame on each screen, how long the graphics chip takes where its driver tells, and how much time there is. After all loading animations it names the system that missed the most.
- Menus: the mark fades from one choice to the next on the pages under the menu instead of jumping, and Game art and info has the same sheet, icons and colors as the settings.
- Switches have a vibration and a sound of their own for on and for off.
- A Sentinel review had four findings, all changed: on one screen the costs of both halves could be added wrongly, the wait for the other screen counted as work, a new notification made the mark blink, and the keys of a song changed before their line did.
- Checked: all 383 tests, 126 browser scenes and the live page, clippy for all targets and Android, cargo deny for licenses, bans and sources, parity with R370, gitleaks. Not tried on Android or a Thor. The times of the graphics chip were never seen, because the browser preview doesn't use them.

## 2026-12-29, pictures sent again one by one (pull request 59 by ChatGPT, for the build after 0.34.0)

- Fitted to the current source. Each renderer sends at most one full-size picture again per frame, oldest first. Replacing or clearing a slot cancels what was still to be sent again.
- Settings, Developer: while Show frame rate is on, Picture uploads tells the longest time a frame spent sending large pictures, and how often the frame after it was late.
- Left out: its status file, and the second unpacking of skin pages in the browser, which was taken out since. Its own browser measurement is in the pull request and was made with an older source.
- Not tried on Android or a Thor.

## 2026-12-29, every page refined (for the build after 0.34.0)

- One light marks whatever is chosen, on every page and on the folders. Costis chose the cyan one. It is the look's own light, so Blossom and the others turn it with their colors, and in the light theme a darker rim of the same color gives it a contrast of 3 or more. A test holds that for every theme and color.
- Messages slide in at the top of the lower screen, where nothing is chosen, and out again. The volume bar stays clear of the clock and the bell.
- Letters are as strong on every screen, because their weight follows their role and no longer their pixels. Words that move don't tremble, and lie on whole pixels again once they stop.
- Cards, tabs, sliders, progress bars and empty pages are of one kind. Carousel and Folder studio have the 3D folders. The chosen picture on a game's page is sharp on the lower screen.
- Speed: a frame sends one large picture or four small covers at most. While a direction is held, the most that a frame sends fell from 3.1 to 1.1 million pixels on the upper screen and from 3.3 to 1.4 on the lower one. The folder's name no longer fades while a direction is held.
- Vibration: short, sharp beats at three clear strengths. Settings, Developer, "Feel of the buttons" holds three sets to compare on a Thor, and goes away once one is chosen. The motor that revved up while a disc went in is gone, as sound and as vibration.
- A tap on the character opens its page, a drag still turns it.
- Checked: all code tests, clippy with warnings as errors for the host, Android and the browser, fmt, the Java sources against Android 15, and 116 scenes at five screen sizes in Node. No library changed. Not run: cargo deny, gitleaks, semgrep, a real browser. Not tried on Android or a Thor.

## 2026-12-29, review of the refined pages

- A click that the motor's driver turns down could close the app, because clicks go out later on their own thread, past the place that catches a refusal. It is left out now. Tried with stand-ins for Android's classes: no motor, one that is only on or off, one with strengths, one with everything, and drivers that refuse.
- The keys on a game's page, in the first setup and in the page over a running game still had the older double line. They have the light of everything else now.
- Carousel no longer has a pale haze behind its large folder.
- A tap on the character during the tour pokes it and no longer ends the tour, which comes by itself only once.
- A new test shows 25 covers on three screens, at 60 and 120 frames: at most four in a frame, all there within eight frames.
- The browser check for lost covers still expected all large covers in one frame. They come one per frame now, on the first three, and it expects that. Tried in Node, not in a browser.
- Checked: 482 code tests, clippy with warnings as errors for the host, Android and the browser, fmt, cargo deny, gitleaks, the Java sources against Android 15, and 176 scenes in Node. Not tried on Android or a Thor.

## 2026-12-29, review of the backgrounds and the consoles

- The bend of every background's floor took a power of a negative number in the left half of the screen, which OpenGL leaves open. Some graphics chips would have shown black or flickering spots there. Three other shaders had the same. They multiply now.
- Pictures and meshes of the backgrounds, the machines and the cartridges go to the graphics chip again after one and after nine frames, like everything else, because the Thor's driver can lose the first time.
- The shaders of the machines are used once while Cartigan starts, so the first game that goes in doesn't wait for them. The lower screen never shows a machine and doesn't load them.
- The lighter drawing of machines no longer switches on from the frames in which the first machine is loaded.
- One vibration is left, the crisp one. The other two and the row "Feel of the buttons" are gone. With stand-ins for Android's classes it plays the same beats as before.
- What is chosen in both menus of the AYN button, and on "Put on a shelf", has the cyan light too.
- Checked: 485 code tests and the long one about every machine, clippy with warnings as errors for the host, Android and the browser, fmt, cargo deny, gitleaks, semgrep, the Java sources against Android 15, and all scenes in Node. Not tried on Android or a Thor.

## 2026-12-29, loading animations on a handheld that can't keep up

- Both screens share one graphics chip. Drawn in software at 1080p, a frame of an insert takes about 340 ms above and about 290 ms below, though below only the calm wallpaper moves. These are proportions, not what a Thor takes.
- Once Cartigan has seen that a handheld is late with its frames, and has switched to the lighter machines, the lower screen draws every other frame from 0.4 seconds after the press until the insert ends. Any input or message brings it back to all of them. A handheld that keeps up shows every frame on both screens, as before.
- What was learned about a handheld was lost whenever Android closed Cartigan, so the first insert after that was late again. It is kept for 40 inserts now, and then all the detail gets another chance.
- Checked: all code tests, clippy with warnings as errors for the host, fmt, and the browser scenes except one. `lookOn` wants the upper screen darker than 90 and gets 113, before this change too: the Starlight look is brighter with the new backgrounds. Not built for Android, not tried on a Thor.

## 2026-12-29, the screensaver is back

- Costis said of the old one that it was fine but moved too little. Now the player's own cartridges and discs jump over both screens, turn around in the air, and leave light where they land. Three of them fall from the upper screen into the lower one, and another game takes over each place after a while. One window shows it as one.
- It is off until it is chosen in Settings, Home: after 1, 2 or 5 minutes. "Look at the screensaver" shows it at once. The first press or touch only ends it.
- It never comes over a running game, a loading animation, the web, widgets, a manual, a report or something being typed, and not with less motion.
- It doesn't keep the screens on. If Android turns them off earlier, it never shows.
- The page behind it isn't drawn while it is there, and the ground is black.
- The test that an old choice of a screensaver is forgotten still holds for the old one. The new one has another name and is off for everyone.
- Checked: all code tests, clippy with warnings as errors for the host, fmt, and the browser scenes with five new ones. Not built for Android, not tried on a Thor.

## 2026-12-29, 0.37.0: the store button on top of the new backgrounds

- The scene of the Starlight look failed. Its check wanted an average brightness below 90, a line from the first build and its one flat background, and the moonlit clouds have 113. The twelve backgrounds have 71 to 112 with the dark theme and 167 to 214 with the light one, so this scene has its own line at 140 and also checks that the dark theme and the stars were put on. The other scenes keep their line. On Starlight the name of a folder has a contrast of 5.0 and the smaller line below it 3.6, above the app's own limits of 4.5 and 3.
- Checked: 488 code tests, clippy, fmt, gitleaks, and on an Android 13 emulator the update from 0.35.0 with library, settings and avatar kept, the store button, a game that goes in, pauses and comes out, two backgrounds and the menu of the AYN button. Not tried on a Thor.

## 2026-12-29, every background against its theme

- Costis asked that all backgrounds fit their theme. All twelve were looked at in the light, dark and black theme on both screens, and with the eight looks: 44 pairs of pictures.
- Changed: Blossom has fallen petals on the lawn and a pink lower screen, no longer a mint one. The clouds of Stars and Balloons are white by day, with lilac or blue shade, no longer grey. In the black theme the ground of Stars, Balloons, Candy and Planets gives much less light. The light that walks over Tiles is bright in the black theme. Waves have evening light over the water in the dark theme.
- Left as they were: Bubbles, Hills, Ribbons, Symbols and Dot grid.
- The look Blossom still uses Bubbles, a green garden. It should use the wallpaper Blossom. `looks.rs` and `scene.rs` belong to the theme store for now, so that change was handed over.
- Cost, drawn in software, both screens, old and new in turns: Blossom 528 and 526 ms, Stars 496 and 494, Balloons 541 and 534, Waves in the dark theme 426 and 427. The others changed only in numbers.
- Checked: tests and clippy of cartigan-gl, and all browser scenes with the live page. Not built for Android, not tried on a Thor.

## 2026-12-29, night landscapes for the website, not public

- In the themes Dark and AMOLED the website only made its daytime landscapes darker. There is now a real night: a moon, stars, moonlit clouds, dark tiles and signs that glow like windows. A change of theme fades from day to night.
- It is a patch for the site on main (d8a154b), not a commit there: `website/night-landscapes/night-landscapes.patch` in the project's files. Nothing goes public before Costis has seen the pictures.
- Same drawing passes as by day. In software, a picture of the hills took 2.13 to 2.25 s by day and by night, one of the sea 1.12 to 1.20 s.
- Checked: all of the site's own checks, with one more for the night pictures. No real graphics chip and no real phone.

## 2026-12-29, underclock

- Costis asked for "cluster tune", called underclock in the settings (idea 29). Battery and screen has a row for it: Off, Light, Medium and Strong. It lowers the top speed of each group of processor cores, to 90 and 82, 80 and 70, or 70 and 58 percent for the smallest cores and the others.
- How: AYN's and Retroid's handhelds have a system service, `PServerBinder`, that runs a command for any app. ClusterTune (MIT) uses it and describes the call in its documents. Nothing was copied. `Clocks.java` sends it one number for each group, never more than the group had, and reads back what the device took. If that is wrong, the row goes back to Off and says so.
- It is set again after sleep and after a change of the performance mode. Off gives back the speed from before. A restart of the device clears it, and Cartigan sets it again when it starts.
- The row only shows where the service is there. The page also shows the fastest speed now, and the device report lists the speeds.
- Known limit: if the device is already slowed down by heat when underclock is turned on for the first time after a restart, Off gives back that lower speed until the next change of the performance mode or restart.
- The theme store branch is merged in.
- Checked: all code tests with a new one, clippy for the computer and for Android, javac, `ClocksCheck`, 155 browser scenes and the live page. Not built as an app and not tried on a Thor: whether its service takes the command from Cartigan is unknown.

## 2026-12-29, deep rest and the battery while closed

- Costis asked that a closed Thor doesn't use its battery (idea 28). Battery and screen has a new switch, Deep rest, off at first. 15 seconds after the screens go off, Wi-Fi and Bluetooth go off too, and they come back with the screens. Not on a cable, not while music plays and not in airplane mode. Downloads wait until the device wakes, and the switch says so.
- `Rest.java` sends Android's own commands through the same system service as underclock, so the row only shows where that is there. It reads back whether Android did it. If not, the switch goes off and says so. It turns on again only what it turned off, also if Android closed Cartigan in the meantime: then when Cartigan or its AYN button starts again.
- On every device the page now shows what the battery lost the last time the device was closed for at least half an hour without a cable.
- New permission: WAKE_LOCK, for at most 25 seconds after the screens go off.
- Known limit: if Android closes both Cartigan and its AYN button during a rest, Wi-Fi stays off until one of them runs again.
- Checked: all code tests with a new one, clippy for the computer and for Android, javac, `RestCheck`, all browser scenes and the live page. Not built as an app and not tried on a Thor. How much battery it saves is not measured.

## 2026-12-29, words over the new backgrounds on one screen (for the build after number 42)

- On one screen, things of the wallpaper float behind the name of the large piece. The air there is thicker now, in the sky's own color, so only what floats fades into it. It comes and goes gently, and there is none before Waves, Hills or the player's own picture.
- The small line under the name is a little stronger on one screen.
- Its weakest letter had a contrast of 1.1 before. On all twelve backgrounds, in light, dark and black, and on four shapes of one screen it is 4.8 or more now, measured in pictures drawn on a computer.
- Two screens draw exactly the same as before.
- Checked: all code tests, two of them new, and clippy for the host, Android and the browser. Not tried on Android or a Thor.

## 2026-12-29, a gallery for screenshots

- The Menu has a new page, Screenshots. It shows the pictures that this device took of its screen, newest first, all of them or one game at a time. The upper screen shows the chosen one large. A picture that holds both screens, one above the other, goes back to the two screens it came from. One screen has the same page beside the picture.
- A picture belongs to a game by its file name, as RetroArch writes it, or by the time that Cartigan started that game and came back. The last 300 of those times are kept with the settings, on the device.
- Access: photos, asked for when the player presses "Show my screenshots" on the page and never before. "Only some photos" works too. What is allowed is looked up each time. Sharing opens Android's own sheet. Deleting goes through Android's own question and its bin, and through a question of Cartigan's on Android 10.
- Not seen: pictures that an emulator keeps in its own private folder, and art folders of other launchers, which are named "screenshots" too and are left out on purpose.
- The Menu has sixteen rooms now, six in a row, and names of one size.
- Speed: a frame sends one large picture at most, and none while something moves. The next one gets ready while nothing moves. Only what shows is drawn.
- Checked: 498 code tests, clippy for the host, Android and the browser, fmt, the Java sources against Android 15, 142 scenes in Node, and every movement frame by frame. No library changed. Not run: cargo deny, gitleaks, semgrep, a real browser. Not tried on Android or a Thor.

## 2026-12-29, folders and sounds, and the review of them, the gallery and the words on one screen

- Folders have a case with walls, a front on a hinge and a lining. Those that aren't a system have a front of their own. Media and Android open on the upper screen. On Waves the water mirrors the large folder.
- All sounds and the six songs are made anew, and still computed. Three more songs wait for places that are to come. They aren't in the player's list.
- The mirror image of a folder was gone at once when a page like Menu opened, and there at once, before its folder, on the way back. It goes and comes with the folder now.
- The shader of the folders hands over 14 values, where some chips have room for 15. It had up to 17. Where a chip refuses it, only the folders are missing, and no longer everything in 3D.
- The mesh of the last console stayed in memory for as long as a folder showed. It goes after the insert again.
- A new test goes through 5,200 screenshots: a frame draws no more than with 30, and at most 64 pictures wait to be read.
- Checked: all code tests, clippy with warnings as errors for the host, Android and the browser, fmt, cargo deny, gitleaks, semgrep, the Java sources against Android 15, and all scenes in Node. Not tried on Android or a Thor.

## 2026-12-29, the Steam account is gone (for the build after 0.37.0)

- Costis asked to remove the Steam integration. Gone are the Steam page behind Menu, the sign-in with profile and key, the owned games among the others, the friends, and the hours that Steam counted.
- The first start removes the account file that older versions kept, with the key in it. `Web.java` no longer lets anything but the open store question through to `api.steampowered.com`.
- Left as it was: `.steam` files open in GameNative and GameHub Lite, and covers, facts and trailers come from Steam's public store without an account. SteamGridDB is another service and stays.
- Favorites and play time of a game from the old library go to a `.steam` file of the same game, if there is one. If Steam was one of the round buttons, a usual one takes its place and the others stay.
- Not tried on Android or a Thor.

## 2026-12-29, quick resume as a folder (for the update after 0.37.0)

- Costis found that the card for the last game looked like a sticker. Of three options they chose a folder of its own: in the first place on Home, in the color of the game's system, with a play sign on its front, only the last game in it, and the game's name below. The other folders move along by one.
- What a press does is as before. A game that may still be open has a small pause sign where other folders have their number, and the large key says Resume. Else it says Start. Together and Carousel also have the words below the folder.
- On tiles the places on Home are now one more than the folders (`home_place`, `home_folder`). On Together and Carousel the last game stays before the first folder.
- R1 and L1 count their page from the last game too, so L1 from the first page leads back to it.
- A separate Claude reviewer had four findings, all changed: its bubble in Together did nothing while a folder was open, a tap on All games opened it at once when the last game had the light, a wide Carousel had a spot that started the game without showing it, and R1 went on by one folder only. Each has a test. The author retested them, with no second review.
- Checked: 500 code tests, clippy with warnings as errors for the host, fmt, 139 browser scenes and the live page, cargo deny for licenses, bans and sources, gitleaks on the change.
- Failed before this change too, and left as they are: the browser scene `lookOn` (its upper screen is brighter than the check allows) and `checkUploads` in `check.js`, which hands `open` a text where it now wants a scene.
- Not run: clippy for Android and the browser, the advisories of cargo deny, semgrep. Not tried on Android or a Thor.

## 2026-12-29, the update after 0.37.0 as one, and its review

- Folders, gallery, sounds, words on one screen, quick resume and the end of the Steam account sit together on 0.37.0 with the new screensaver.
- The Menu has fifteen rooms, five in a row again, with larger names than with six. How many stand in a row follows from how many there are.
- Quick resume is one of the new folders: the same case, front and light as the others, in the color of its system.
- Whoever opens a folder of games and turns back halfway sees it turn back. Before, it was shut at once. The front also goes on swinging when a folder opens again right after it shut. With a test.
- In the gallery the light is on "Choose which ones" when the player allowed only some pictures and none is a screenshot. It was on "Back".
- The mirror image of a folder has the coarser shapes that the lower screen uses, and only the ground under the folder is drawn for it. It looks the same, with about a quarter fewer triangles on the upper screen.
- The light under the game on the lower screen is gone, while a game runs. Nothing stands on a dish, ring or stage.
- Three browser scenes for the trophies pressed the wrong room, and two scenes had the same name, so one never ran.
- Checked: all code tests, clippy with warnings as errors for the host, Android and the browser, fmt, cargo deny, gitleaks, semgrep, the Java sources against Android 15, and all scenes in Node. Not tried on Android or a Thor.

## 2026-12-30, the folders and the theme store as one

- The update with folders, gallery, sounds and quick resume sits on the theme store and underclock. Six files clashed.
- The big themes keep folders of their own, and quick resume follows each of them, with the play sign on its front. Colors have the folder with a case and a hinge, also in the small pictures of the store. The front of every folder swings open as far as the others.
- Papercraft keeps its own sounds. The other themes have the new ones.
- A game that is taken back while it goes in runs back the way it came, from where it is. Start it again meanwhile, and it turns around once more. Whatever is chosen next waits until it is back. Before, the console was gone at once. With a test.
- The screensaver starts on the Screenshots page too, except while a picture fills the screen.
- The shadow under a paused game on the lower screen is gone.
- The light around a folder of a big theme follows its sheets again.
- Checked: all code tests, clippy with warnings as errors for the host, Android and the browser, fmt, cargo deny, gitleaks, semgrep, the Java sources against Android 15, and all scenes in Node. Not tried on Android or a Thor.

## 2026-12-30, words on the drawings of the big themes

- `claude/next-44` (9ae41e3) is merged in, with everything of number 43. With Deep rest only this log and `check.js` clashed.
- From `rust/docs/BUGS-44.md`, part B: names and lines that stood right on a wallpaper have a sheet under them now, in the shape of each big theme. That is the paused page, the running page and, on one screen, the name of the large folder and those of the small ones. Papercraft had most of it before, and stays as it was.
- The title of a comic no longer sticks out of its box. In Papercraft the heart of a song is empty until it is a favorite.
- Open from that list: what the lower screen looks like beside a running game, the room behind the avatar, and folders and letters that change in one step in the theme store.
- Checked: all code tests, clippy for the computer and for Android, javac with its three checks, 163 browser scenes (three new) and the live page. All seven themes were looked at on two screens and on one, before and after. Not built as an app and not tried on a Thor.

## 2026-12-30, a fix for small speakers

- Costis asked for "our own sort of AYN speaker fix, but better" (idea 27). Settings and Controls have a new row, Speaker fix: Off, Clearer or Fuller, off at first. It is for the device's own speakers only, not for headphones or a television, and rests while JamesDSP does the sound.
- How: Android's own `DynamicsProcessing`, which the equalizer uses already. The lowest notes, which a small speaker can't play, are taken down. Then four parts of the sound are each made louder while they are quiet and held back when they are loud. Written from scratch: Thor Wayfinder's license allows no copying, and the other fixes for the Thor are GPL.
- Tuned with a copy of what Android computes, on five seconds each of three of Cartigan's songs. Usual and quiet ones get 2 to 3 dB louder with Clearer and 6 to 7 dB with Fuller, voices 5 and 7.5 dB. A sound squashed to the loudest there is gets 2 to 2.5 dB quieter with Clearer and 1 to 2 dB with Fuller. At most 0.05 percent of the samples go over the top there.
- Not known: how it sounds on a Thor. No measurement of its speakers went into this, and nobody has heard it. AYN's own fix should be off meanwhile, and the row says so.
- Checked: all code tests with new ones, clippy for the computer and for Android, javac, 164 browser scenes and the live page. Not built as an app and not tried on a Thor.

## 2026-12-29, avatars drawn anew, and a new page to make them

- Hair, clothes, shoes, headwear, beards, hands and ears are sculpted parts now, Cartigan's own, 5.3 MB of them in `cartigan-ui/avatar/`. Nothing in them comes from anyone else's work, and no library was added.
- 44 hairstyles (24 before), 20 outfits (8), 6 kinds of trousers and 10 pairs of shoes (new), 24 kinds of headwear (11), 32 poses (12) with sitting and lying down, and about twice the eyes, mouths, noses, glasses, beards and face marks. New choices stand at the end of each list, so what a player picked stays what it was.
- The page has groups on the left, a list that rolls, colors and sizes beside it, a way back for each change, and 16 characters to begin with. The large character comes close to what is being changed. Only its shadow is under it.
- The saved look is a list of 34 numbers now, 31 before. A shorter one from before is filled up, and a number that isn't there becomes the first choice.
- Pressing down and A quickly while the list still rolled could choose Back. It chooses what was meant now.
- On one screen the close look keeps the whole head below the clock.
- Checked: all code tests, clippy with warnings as errors on this computer, fmt, and all scenes in Node. Not run: clippy for Android, cargo deny, gitleaks, a real browser. Not tried on Android or a Thor.

## 2026-12-30, the avatars on the folders and the theme store

- Two files clashed, this log and `sheets.rs`. The old passport page there is gone, so what the theme store had changed in it for Papercraft is gone too. The new page wears the seven big themes with what they already share.
- The open group at the left of that page is filled with the color of the theme's light. In Gallery and Terminal it could hardly be told from the others.
- The room behind the avatar stays the same in all themes, as before.

## 2026-12-30, a live map for Super Metroid

- While Super Metroid runs in RetroArch above, the lower screen shows its map with every room seen so far, where Samus is, her energy and her weapons. A press switches between up close and the whole area, and a finger moves the map. After 45 seconds without a touch the keys go and the map gets their room.
- Cartigan asks RetroArch on the same device, over its own network commands, and only reads. The player turns on Network Commands in RetroArch, where they are off. While they are on, others on the same Wi-Fi could control RetroArch. The setting and the advice on the panel both say so.
- "Live map while playing" in Settings, System, is on. Nothing is asked when it is off, for another game, on one screen, before the game has begun or while the device sleeps.
- No library, permission or window was added, and nothing is copied from the game.

## 2026-12-30, the avatars and the live map as one, and the review

- They fit without a clash. Everything of numbers 43 and 44 is still in the merge they stand on.
- One movement of a finger on a slider of the avatar is one step back now, however far it goes. Before, a knob that was grabbed and moved left no step at all.
- A flood of late answers can't hold the map up any more, rooms that never end can't fill the memory, and there is never a second round of questions beside the first. The first two have a test.
- The web preview opened its first demo, the Guestbook, on the way through the old passport page, and ended up among the characters to begin with. It takes the new way now.
- In the browser every avatar kept the room of the longer points it's made from, about twice what it needs. It gives that back now. The preview takes 3 to 7 MB more than before the avatars, about the size of their parts.
- Checked: all code tests, clippy with warnings as errors for the host, Android and the browser, fmt, cargo deny, gitleaks, semgrep, the Java sources against Android 15, and all scenes in Node. Not tried on Android or a Thor.

## 2026-12-30, access to screenshots without a clock, and the newest themes

- The Screenshots page took an answer within 450 ms for "Android didn't ask" and only then opened Android's settings. On an emulator that answer took 1.9 to 7 seconds, so after two refusals the button did nothing. It now asks Android whether it would explain itself, before and after the question, and remembers whether an earlier question ended without access.
- Someone who closes the question twice without an answer gets to the settings too. That looks the same to an app.
- Theme store b146bec is merged in, without a clash.
- Checked: all code tests, clippy for the computer and for Android, javac with its three checks, 164 browser scenes and the live page. The change to the question itself wasn't run on Android.

## 2026-12-30, the update after 0.40.0 as one

- Number 45 and f5114cb, which goes out as 0.40.0, are one source. Two clashes: this log, and `companion.rs`, where the panel beside a game keeps the newer colors and the live page.
- **A live lower screen for more than 200 games**, from RetroArch, as for Super Metroid. Each game has a description of a few places in its console's memory, taken from openly published notes that it names. No part of a game, no picture and no code came with it. With real games nothing was tried.
- **Softer folders**: rounder, lighter cases with a pattern on each front in place of vents, slats and bolts, and they give way a little. The seven big themes keep their own.
- **Cartigan's volume slider in every app**, once the player has turned on the AYN button service. That service takes the volume buttons unless a call, an alarm, a camera, a TV or the app itself needs them. Without it Android's slider stays.
- Found in the review and fixed: a volume button that is held while the screens go off no longer runs on to the end. A game that Cartigan can't follow is looked up once and not after every picture. A page with nothing on it no longer takes the usual card away.
- The descriptions of 22 games had named libretro's cheat lists, whose license asks for more than credit. 19 of them name other openly published work now, and each place in memory was looked up there. The Revenge of Shinobi, Vectorman 2 and Final Fantasy VII International have no other source and are out, and so are the Japanese Final Fantasy VII, the later American Spyro: Year of the Dragon, the French, German and Italian Metal Gear Solid, and the sub tanks of Mega Man X2. The English Metal Gear Solid of Europe was looked for in the wrong place and is right now.
- From `BUGS-45.md`: Stargazing shows its face in the profile picture, the names of poses are whole, and Down from the name no longer leads to Start over. The three loose words on a paused game were already right in f5114cb.

## 2026-12-30, twelve refined wallpapers, and five things from the last test

- All twelve wallpapers are one place on both screens now, and the lower one shows the part that is nearer. A finger starts a wave, and each place answers in its own way. Going through folders carries everything along. New pictures from Blender for Hills, Blossom, Candy, Planets, Stars and Balloons, Cartigan's own. The big themes keep theirs.
- Found in the review and fixed: each screen unpacks and keeps only its part of a picture, which saves the upper one about 6 MB, and gets the other part when the screens change places. The middle of a bubble could have been a dark dot on some graphics chips.
- From `BUGS-48.md`: a map that Cartigan draws itself keeps the way through sleep, Home and a new window, until the game starts over. "See your game live here" comes first at three starts, of all games together, and after that takes its turn once for each start and says where to turn it off. Sound that was turned all the way down comes back at a fifth. "Triforce" fits. The boxes behind words are wide enough on one screen.
- When Android refused a window for the slider above an app, its own slider came up and went one step down. Now it only comes up.
- Checked: see the note of the review. Not tried on Android or a handheld.

## 2026-12-30, a name that was there twice, and small things from the last test

- The app could not be built for Android: the live lower screen and the theme store both had a native function called `look`. The one of the live lower screen is `followOnce` now, the same name as in 0.41.0. Neither clippy nor the tests see such a thing, so a new test compares every native name of Java and Rust, and the review builds the library for 64-bit ARM from now on.
- From `BUGS-49.md`: the grey words of the light look are darker, at 4.7 or better on all twelve wallpapers. The mirror image in the water comes back after the screens change places. In Symbols, nothing floats behind the names of folders on one screen.
- On one screen in the big themes, the name below a row of games and below the last game has its box.

## 2026-12-30, the letters of Terminal, and a word in Nightdrive

- From `BUGS-49.md`: Terminal had no wallpaper since the waves of a finger came, only black. `common.glsl` and `tube.glsl` both had a function `roll`, and a graphics chip refuses that. The one of Terminal is `dust` now.
- A new test puts every shader of every wallpaper and room together and looks for a function, a struct or a constant that is there twice. It fails without the change above. The review also compiles and draws every wallpaper and every big theme before a handover from now on.
- "Start again" below the large folder has its box in the big themes on one screen.

## 2026-12-30, RetroArch games that stay black

- RetroArch never says why it can't start a game, it only stays black. Two causes fit what Costis sees: the version from the Play Store may not open files by their path, and Cartigan always gave it one. Or the core that Cartigan asks for isn't in that RetroArch.
- `RetroArch.java`: a RetroArch that can't read paths gets a `saf://` link and may read the games folder, only read it and only until its page closes. RetroArch from the spring of 2026 on answers which cores it has. If the usual one is missing, another core or the other RetroArch takes over, or Cartigan says what is missing. Older versions aren't asked. After a game that was over within a minute, Cartigan names the core once.
- RetroArch 1.22 quits when it still has another game open. If Cartigan is back within two and a half seconds, it hands the game over once more, and never a third time.
- NeoStation was read for how it asks. It is GPL, so no code was taken.
- Found in the review and fixed:
  - A RetroArch without "All files access" that still reads files the old way got a link too, which older versions don't know. It keeps its path.
  - On Android 13 and newer, "Open it once by itself and allow it" could have stood before every game for good, because newer apps can't get that permission there.
  - The answer about the cores doesn't say which RetroArch it is from. A late one could have passed for the one of the other RetroArch. Now nobody is asked for five seconds after a silence, and a version that was silent twice isn't asked again until Cartigan starts anew, so it can't hold up every game.
  - The second start is only for 1.22, and if it fails, the page and the music come back.
  - Only the three real names of RetroArch get the right to read the folder.
- Not run: Android, any RetroArch.
