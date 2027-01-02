# Changelog

All notable changes to Cartigan are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.44.0] - 2027-01-02

GitHub release built from `integration/0.44`. Signed with a local key, not the "Cartigan early builds" key. Changes are listed since the 0.43.0 test build; 0.44.0 also includes everything from it.

### Added

- Pin or unpin a game from its own menu inside a folder.
- Optional day-night cycle, off by default. Dark text stays readable on Paper and picture wallpapers throughout the cycle.
- Themed error screen for launch failures, failed resumes and Cartigan crashes. A or B returns to the library; Up or Down shows the details.
- Foldable layouts that split into upper and lower screens in book and tabletop positions without drawing across a hinge. The AYN Thor keeps its two-display layout.

### Changed

- Nightdrive Home now uses the folder grid. Saved Nightdrive carousel layouts switch to the grid once, unless you chose a layout manually.
- Toasts and in-app notifications use the panels and colors of the active theme.
- Wide cartridge backs have more readable synopses with a minimum text size, and a shortened description points to Story and pictures.
- Card and DS label titles stay on one line, and tall rear labels print existing game facts at the bottom.
- The 16 replica cartridge shells fit their printed backs, including the curved upper corners of the arch shell.

### Fixed

- Toasts stay clear of titles, folder headers and folder names, and stamp announcements no longer overlap All games.
- Settings hides rows that are partly under the tab bar.
- X Menu pills respond to touch across their whole drawn label.
- While Android's folder picker is open on one screen, the other screen shows an overlay and Cartigan ignores input until the picker closes.

### Performance

- Contrast colors for themed messages and notifications are worked out once and reused while the theme stays the same.
- Card and DS label titles are fitted in a single pass.
- On foldables, repeated screen-size updates no longer resize the layout again.

## [0.43.0] - 2027-01-02

Test build, published as a GitHub prerelease that has since been superseded. Its changes are included in 0.44.0.

### Added

- Pin any game to Home to start it with one press.
- Switch between games kept waiting in different emulators, with up to three games in total including the current one.
- Library health lists missing covers, unidentified games and copies of the same file, with a way to fix each one.
- Six console themes: Channels, Crossbar, Side Rails, Blades, Drops and Town Square.
- Hold Select on a two-screen page to swap the screens. Press R3, or move Up past the top row, to use the controller on the upper screen. Press X on a game inside a folder to toggle it as a favorite.

### Changed

- The first start can skip choosing a ROMs folder, which can be added later from Settings. Several ROMs folders can be merged into one library or shown separately.
- Grid size moved to Size in the menu.
- Theme-colored plates sit behind titles and folder names, and folder, app and X Menu labels are easier to read.
- In All apps, the upper screen names the chosen app category and shows how many apps it contains.
- PC games appear in their ROM folder.
- Lynx and Jaguar cartridge shells have brighter plastic colors, and the Switch platform label moved to the bottom of its label.

### Fixed

- Four home columns fit fully on the lower screen.
- All games keeps the selection on the shown game.
- Waiting games persist across Cartigan restarts if the device hasn't restarted.
- Android build packaging lets inner classes find their enclosing class, and shader loading handles both LF and CRLF line endings.

### Performance

- Theme fonts are read only when a theme is first used.
- The lower companion screen draws up to 20 scheduled pictures a second during play, and returns to full pace while a finger is down.
- Wallpapers skip ripple calculations when no ripple is active.
- Folder names are worked out once per scan, and drawing reuses names and labels.

## [0.42.0] - 2026-12-30

Early build published on the website.

### Added

- Twelve new wallpapers spanning both screens, with a wave when touched.

### Changed

- The live map remembers the path walked when the device sleeps or the user goes Home.

### Fixed

- RetroArch games that stayed black: RetroArch from the Play Store now receives games as links. Requires RetroArch 1.22 or newer.

## [0.41.0] - 2026-12-30

Early build published on the website.

### Added

- Live lower screen for more than 200 older games in RetroArch.
- A single volume slider, also available over other apps.

### Changed

- Redrawn avatars and a new avatar editing page.
- Softer folders.

## [0.40.0] - 2026-12-30

### Added

- Theme store with seven themes that change letters, buttons, folders and layout.
- Optional Speaker fix, Underclock and Deep rest settings, all off by default.

### Fixed

- The Screenshots button keeps working.

## [0.38.0] - 2026-12-30

### Added

- Page for screenshots and a screensaver with your own games.

### Changed

- Folders have fronts that swing open, and the last game is one press away.
- New sounds and songs.
- Steam account, library and friends removed.

## [0.37.0] - 2026-12-29

### Added

- Store button that opens the app you pick.

### Changed

- Twelve backgrounds with depth and light.
- All 65 consoles and their cartridges rebuilt in 3D.

## [0.35.0] - 2026-12-29

### Changed

- One cyan light marks the current choice, pages match each other, and the avatar opens its page when tapped.

### Fixed

- Steadier scrolling.

## [0.34.0] - 2026-12-29

### Changed

- Buttons, the top bar and folder names share a glass look.
- A row of folders stays in sight.

## [0.33.0] - 2026-12-29

### Added

- Report an issue from inside Cartigan, with a preview of the full report before sending.

### Changed

- Larger pages on single 3:2, 4:3 or square screens.

### Fixed

- Music returns after ejecting a game.

## [0.32.0] - 2026-12-29

### Changed

- Folders are filled with cartridges and discs, and pages turn sideways.
- Two-screen support for more handhelds.

### Fixed

- Cartigan no longer covers the keyboard.

## [0.31.0] - 2026-12-27

### Added

- Settings show what a frame costs.

### Changed

- 59 machines rebuilt after photos of the real ones.
- Softer menu movement.

## [0.30.0] - 2026-12-27

### Added

- Icons in menus and a Developer group in Settings.

### Changed

- Character with new materials and cartridges sized after the real ones.

## [0.29.0] - 2026-12-26

### Changed

- Each of 59 systems has its own way of inserting a game.

## [0.28.0] - 2026-12-26

### Changed

- Eleven cartridge shapes for different systems, with the cover set into the label.

## [0.27.0] - 2026-12-26

### Added

- Music player for songs in your own folder.
- Stamps, levels and frames for the profile picture.

### Changed

- New sounds.

## [0.26.0] - 2026-12-26

### Changed

- Games and folders glide to their new places when the grid size changes.
- Websites show the whole page on the upper screen and a close-up on the lower screen.

## [0.25.0] - 2026-12-26

### Added

- Eight ready-made looks, room for four custom looks, and 12 other colors for any theme.

## [0.24.0] - 2026-12-26

### Added

- Check for and load a newer build from Settings. Android asks before installing.

## [0.23.0] - 2026-12-26

### Added

- Open websites on the upper screen, with a touchpad and keyboard below.
- Read pictures and descriptions from Pegasus, Batocera, RetroPie and Recalbox folders.

## [0.22.0] - 2026-12-26

### Added

- TV layout, choice of screen for opening a game, and support for PS Vita, Xbox and Xbox 360.

### Changed

- Games on a memory card wait for the card when it is removed.

## [0.21.0] - 2026-12-26

### Added

- Right stick changes how many games are shown; the left stick opens game details.

### Performance

- Less work while the app is at rest.

## [0.20.0] - 2026-12-26

### Added

- Keyboard suggests English words while typing.
- Each kind of button has its own sound.

## [0.19.0] - 2026-12-26

### Added

- Use your own picture as wallpaper on each screen, and share a whole look as one file.

## [0.18.0] - 2026-12-26

### Added

- Help page after three failed starts in a row.

### Changed

- New icon and startup animation.

## [0.17.0] - 2026-12-26

### Added

- Performance mode for the AYN Thor per game.
- LaunchBox and ArcadeDB as sources for covers and stories.

### Performance

- Faster search for covers and stories.

## [0.16.0] - 2026-12-26

### Added

- Optional Discord status showing the current game.
- Support for phones and handhelds with one screen.

## [0.15.0] - 2026-12-26

### Added

- A page for every game with its story, facts, pictures and video.
- Controls for the AYN Thor's performance mode, fan and stick lights.

## [0.14.1] - 2026-12-26

### Added

- Equalizer page can hand sound to JamesDSP.

### Fixed

- Covers found so far survive an interrupted search.

### Performance

- Download is 3 MB smaller.

## [0.14.0] - 2026-12-26

### Added

- Lower screen shows the running game beside play time, game facts and the next achievement.

## [0.13.2] - 2026-12-25

### Added

- AYN menu shows notifications on top of the game.

### Fixed

- Keyboard appears even when Android counts the Thor's buttons as a real keyboard.

## [0.13.1] - 2026-12-25

### Added

- One volume control beside the brightness control.

### Changed

- Glossy keyboard fills the lower screen.

### Fixed

- Missing letters on the lower screen.

## [0.13.0] - 2026-12-25

### Added

- Cartigan's keyboard works in every app, on the lower screen.

## [0.12.0] - 2026-12-25

### Added

- AYN button opens a quick menu over any app or game.
- One slider sets the brightness of both screens.

## [0.11.0] - 2026-12-25

### Added

- Steam friends and Steam games.
- Open any app below a running game, and a separate page for widgets.

## [0.10.0] - 2026-12-25

### Added

- Equalizer for all device audio, battery usage per game, and one page for Cartigan's permissions.

## [0.9.0] - 2026-12-25

### Added

- Tray of the last eight games.
- Multiple discs of a game share one case.
- Your choices, notes and play time are copied when a new version starts for the first time.

## [0.8.0] - 2026-12-25

### Changed

- Larger cover scans are preferred, and cartridge labels take the color of their cover.

## [0.7.1] - 2026-12-25

### Added

- Choice of RetroArch cores and Peanuts Native.

### Changed

- Solid 3D folders and pages that grow out of the pressed item.

## [0.7.0] - 2026-12-25

### Added

- Covers, genres, makers and years from free sources, manual cover selection, and real titles for arcade files.

## [0.6.0] - 2026-12-25

### Added

- Three lower-screen designs: all in one, HOME menu and carousel.

## [0.5.0] - 2026-12-25

### Added

- 3DS-style tray with app categories, six live wallpapers, music while browsing and a play log.

## [0.4.0] - 2026-12-25

### Added

- 3D character that appears on both screens.

## [0.3.0] - 2026-12-25

### Added

- Restored the music room, folder studio, shelf and list layouts, and RetroAchievements.

## [0.2.1] - 2026-12-24

### Changed

- The box, cartridges and discs are solid parts with rounded corners.

## [0.2.0] - 2026-12-24

### Changed

- Restored R370's folders, cartridges and icons. A folder opens as one movement across both screens.

## [0.1.0] - 2026-12-24

### Added

- First Rust version, with a dark display case, cartridge insertion, and pausing and resuming games.

**Cartigan Classic** is the original version of the app, installed separately.

## [0.0.9] - 2026-12-21

### Added

- Per-folder library views and read-only local ES-DE and multi-disc metadata.
- Optional local RomM and S3 catalogs, synchronized glass and theme controls, and local menu music.

### Changed

- Refined the lower screen and preserved both display contexts during volume changes.

### Fixed

- Restored first-press Swap during startup and fixed controller routing in Console controls.

## [0.0.8] - 2026-12-21

### Changed

- Cartridge with twelve individual contacts and a ribbed grip. Folders have a recessed face and a moving highlight.
- More depth and reflections in the Music room and profile medal.

### Fixed

- Reversing folder motion preserves its shape across grid sizes.

## [0.0.7] - 2026-12-21

### Added

- Saltglass in the Music room.

### Changed

- Classic folders have solid fronts, larger icons, inset counts and a dedicated 3DS symbol.
- The 4 × 3 Pearl drawer shows the folder name on a floating tab.
- Game details respect private play history.

## [0.0.5] - 2026-12-21

### Added

- Attach a PDF to a game and read it offline on the lower display.

### Changed

- Classic opens by default. The drawer follows the folder color, and B returns to the selected folder.
- New signing key and separate settings; installs alongside 0.0.3.

## [0.0.3] - 2026-12-20

### Changed

- Each Quick panel group remembers the last selected row while Quick is open.

### Fixed

- Missing icons, cramped labels and an invisible selection highlight in the Quick panel on older Android WebViews.

## [0.0.2] - 2026-12-20

### Added

- AYN panel side menu and reduced motion support.

### Changed

- Hold a volume direction to repeat the change.
- Quicker folder pages, softer menu entrances and fewer overlapping animations.

### Fixed

- Android 10 crash before the first keystroke.
- Keyboard draft and cursor are kept when swapping screens.

## [0.0.1] - 2026-12-20

### Added

- First alpha for AYN Thor: smart folders and animated cartridges on two screens.
- Display report and up to 120 Hz where supported.
- Built-in update checks and downloads from GitHub.

[Unreleased]: https://github.com/FateChopper/Cartigan/compare/v0.44.0...HEAD
[0.44.0]: https://github.com/FateChopper/Cartigan/releases/tag/v0.44.0
[0.0.8]: https://github.com/FateChopper/Cartigan/releases/tag/v0.0.8-alpha
[0.0.7]: https://github.com/FateChopper/Cartigan/releases/tag/v0.0.7-alpha
[0.0.5]: https://github.com/FateChopper/Cartigan/releases/tag/v0.0.5-alpha
[0.0.3]: https://github.com/FateChopper/Cartigan/releases/tag/v0.0.3
[0.0.2]: https://github.com/FateChopper/Cartigan/releases/tag/v0.0.2
[0.0.1]: https://github.com/FateChopper/Cartigan/releases/tag/v0.0.1
