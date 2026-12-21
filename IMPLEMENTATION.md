# Cartigan 0.0.8 · Acceptance plan

[Current software evidence](VERIFICATION.md)

The working checklist has 90 software checks and 63 open acceptance items. File names identify where to start investigating. Each step is proposed work. Save the build, device, result and evidence before checking an item. Redact account details and private game paths.

Start with the Cocoon-inspired bottom-screen redesign. Check install and recovery on a spare profile, then test game handoff before using removable media or connected accounts. Public update checks require an actual release.

Java files live under app/src/main/java/dev/thor/home, web files under app/src/main/assets and release.sh under tools.

## Interface and visual review

### 152 · Cocoon-inspired bottom-screen redesign

**Next priority** · [CocoonFE reference](https://github.com/KansoMirai/CocoonFE/releases) · [Current lower screen](https://fatechopper.github.io/Cartigan/play.html?rev=5f2c3c4)

Rebuild the Classic lower screen around how players browse, open a folder, pick a game and return. Use Cocoon as the primary reference for layout and navigation. Rethink how the dock and Quick controls fit into that flow. Keep opaque folders, adjustable grid density and a clear selection without a permanent header or footer.

Start in `ui.js` and `pearl.css`. Study actual CocoonFE screenshots or footage alongside R365. Sketch a new layout before rebuilding Home, the game drawer and shortcuts in Cartigan’s own style. Preserve the upper screen and existing folder settings.

**Evidence**  
Show Home, an open folder and Quick beside the references at matching sizes. Verify touch, D-pad and stick navigation, returning to the same tile, long names and reduced motion. Record which checks still need a Thor.

### 18 · Welcome tour

Start in `guide.js`. Walk all four steps with touch and pad, interrupt setup midway, then replay it from Settings.

**Evidence**  
Capture both panels at each step and confirm skip and finish reach Home.

### 19 · Every menu

Start in `ConsoleDialog.java`. Inventory each menu state including denied permissions and empty lists. Route back through the parent control.

**Evidence**  
Save a focus trace with no stranded dialog or inaccessible action.

### 20 · One logo

Start in `DeskGlyph.java`. Compare launcher, welcome and recovery icons to the master mark at native icon sizes.

**Evidence**  
Attach a contact sheet showing consistent outlines, colors and safe margins.

### 21 · One type system

Start in `NativeType.java`. Compare native and web headings, counts, accents and long game names at large text sizes.

**Evidence**  
Capture matching weights and baselines with no missing glyphs.

### 22 · Upper header

Start in `art.js`. Reserve title space before placing metadata. Stress short, long and mixed-script titles over bright art.

**Evidence**  
Attach both extremes with a readable title and no collision.

### 24 · Live wallpapers

Start in `motion.js`. Record two wallpaper cycles per scene and repeat with a custom image and reduced motion.

**Evidence**  
Check the loop boundary frame by frame for jumps and verify motion stops when requested.

### 27 · Handheld grid

Start in `pearl.css`. Try the default 4 × 3 grid, custom rows and carousel. Move through the last partial row and back from the dock.

**Evidence**  
Log selected indices and capture every edge position with clear labels and one focus ring.

### 28 · Smart folders

Start in `catalog.js`. Seed duplicate names, mixed systems, favorites and a custom collection. Edit rules and restart.

**Evidence**  
Compare each folder membership and count to the fixture, including zero results.

### 29 · Folder motion

Start in `flight.js`. Record a corner folder opening, reverse it midway and repeat with motion reduced.

**Evidence**  
The same tile anchors both ends with no duplicate frame or lingering overlay.

### 30 · Dock and shortcuts

Start in `ui.js`. Cycle themes, replace a shortcut and cross the dock in both directions with each input method.

**Evidence**  
Show a single selection, a matching action per tap and saved order after restart.

### 31 · Browser

Start in `BrowserActivity.java`. Open Browser from a fresh dock. Navigate, go back and replace the shortcut with Play later.

**Evidence**  
Record restored focus and successful relaunch of both tools.

### 32 · Theme changes

Start in `folderstudio.js`. Edit one appearance setting, switch themes and reopen a legacy named theme after restart.

**Evidence**  
Compare saved values and both displays against each theme before editing.

### 33 · Widgets

Start in `DeskLayout.java`. Add, reorder and remove widgets, then uninstall a linked app on a disposable profile.

**Evidence**  
Reload the layout and confirm unresolved shortcuts are recoverable.

## Thor, displays and audio

### 17 · Native recovery

Start in `RecoveryDesk.java`. Use a debug build with the renderer disabled. Launch an app, open display diagnostics, then restore the renderer and retry.

**Evidence**  
Record a successful return to the same library with settings intact.

### 23 · Status indicators

Start in `Hardware.java`. Log charge, unplug and time changes while returning from sleep. Coalesce duplicate events.

**Evidence**  
One cue per transition and the displayed battery agrees with system status.

### 25 · Screen savers

Start in `ConsoleSleep.java`. Start with untouched settings. Preview, enable, idle, wake, then disable the saver during media playback.

**Evidence**  
Record each timeout and show that the waking input never opens an item.

### 26 · Fully 3D cartridges

Start in `CartridgePlate.java`. Rotate a known cover in quarter turns. Inspect rails, contacts, rear face and notch with a high contrast texture.

**Evidence**  
Four captures show correct orientation and no gaps or mirrored lettering.

### 34 · In-game companion

Start in `CompanionArt.java`. Start a single-screen title with each companion style and a custom wallpaper.

**Evidence**  
Capture the handoff, correct title artwork and restored Home selection on exit.

### 35 · Slow rotation

Start in `CartridgePlate.java`. Observe two idle turns, drag across the rear and release near a seam.

**Evidence**  
Record an upright label, continuous angle and smooth idle resume.

### 36 · Touch companion pages

Start in `PocketNavigator.java`. Swipe from center each way, cancel halfway, then tap controls near the gesture boundary.

**Evidence**  
Record the reached page and confirm canceled gestures never launch apps.

### 37 · OLED behavior

Start in `CompanionIdle.java`. Time the first dim after input, wake by touch and repeat while a manual is open.

**Evidence**  
Verify the default five seconds, suspended motion and return to the same page.

### 38 · Dual-screen games

Start in `LaunchGate.java`. Compare one DS, one 3DS and one single-screen game under system and title overrides.

**Evidence**  
Record display ownership during play and after exit, including a failed launch.

### 39 · Docked landscape

Start in `DisplayHealth.java`. Connect and disconnect a TV during setup, folder navigation and insertion. Repeat with manual routing.

**Evidence**  
Save display IDs and show control returns to the handheld without restarting.

### 40 · Thor controls

Start in `KeyDeck.java`. Map printed buttons, sticks and triggers to one logged action at a time. Repeat inside every overlay.

**Evidence**  
Match hints to observed actions and show no repeated activation on release.

### 41 · AYN and Quick

Start in `AynKeyService.java`. Test opt-in, denial, hold, repeated taps and dismissal during opening, then revoke access.

**Evidence**  
Capture one Quick transition per intended press and ordinary behavior when disabled.

### 42 · Keyboard

Start in `CartiganIme.java`. Type accented text in search and native dialogs, switch input methods and reopen with a game running.

**Evidence**  
Verify cursor position, unobscured input and restoration of the previous keyboard.

### 43 · Volume rocker

Start in `VolumeMeter.java`. Tap and hold each rocker direction through mute, release, then switch audio output.

**Evidence**  
Compare indicator to system volume and verify repeat stops immediately.

### 44 · Boot and launch

Start in `LaunchPanel.java`. Film boot and insertion across both panels with skip, shuffle, off and reduced motion.

**Evidence**  
Count launch calls and record exactly one handoff even after skipping.

### 45 · Music, sound effects and haptics

Start in `audio.js`. Audition boot, typing, repeated focus, folder and launch events. Toggle music, cues and vibration independently.

**Evidence**  
Keep a cue sheet documenting timing, muted channels and any audible clipping.

### 46 · DSP

Start in `SessionDsp.java`. Compare bypass and enabled processing on internal and external sessions while changing routes.

**Evidence**  
Log route, active effect and recovery on disconnect without changing unrelated sessions.

### 47 · Sleep and lighting

Start in `StickLights.java`. Exercise lock cancellation, lid close, power and timed sleep with media active. Restore previous light state on exit.

**Evidence**  
Record playback, wake selection and LED state before and after each cycle.

### 68 · Handheld display rates

Start in `DisplayPace.java`. Record supported, requested and active modes for each panel under identical movement.

**Evidence**  
Attach frame intervals and mark unavailable modes untested.

### 69 · Cartridge motion on the Thor

Start in `FramePacing.java`. Disable scenery, retain cartridge motion and traverse twelve titles using stick and pad.

**Evidence**  
Correlate frame spikes with title changes and confirm the selected artwork never lags behind.

### 70 · Listening session

Start in `audio.js`. Level-match the three tracks on headphones and speakers. Mark the reprise and two loop boundaries.

**Evidence**  
Save timestamps of clicks, level jumps or masking and compare to the previous mix.

### 105 · Game notes during play

Start in `PlayNotes.java`. Write different notes for two games, hide the keyboard, switch titles and restart.

**Evidence**  
Confirm each note stays with its game and upper gameplay retains focus after dismissal.

### 106 · Black companion on the Thor

Start in `PocketActivity.java`. Enable black start and wake for a single-screen game. Repeat with a dual-screen title and exit.

**Evidence**  
Film black, wake and return while ensuring dual-screen gameplay stays visible.

### 110 · Game-specific hardware settings

Start in `Hardware.java`. Inventory documented device controls and expose only supported options. Save the initial state before each override.

**Evidence**  
Record actual values during play and after exit. Leave unsupported fan controls hidden.

### 120 · Manual and touch on the Thor

Start in `ManualPage.java`. Attach a multi-page PDF, zoom, pan, change page, dim and wake, then revoke its file grant.

**Evidence**  
Verify page restoration, gesture boundaries and an actionable file picker on loss of access.

### 121 · Input during play

Start in `AynSignal.java`. Hold volume while reopening the keyboard, attach a pad and invoke Quick during gameplay.

**Evidence**  
Log recipient and release of every input with no stuck repeat or duplicate action.

## Storage, emulators and services

### 48 · File discovery

Start in `Storage.java`. Index a known tree with nested systems, shared extensions and duplicate names. Revoke one grant and rescan.

**Evidence**  
Diff paths against the fixture and identify unreadable roots without losing good entries.

### 49 · SD data

Start in `OutsideVolume.java`. Back up a disposable profile, move it to removable storage and unmount between reads. Remount and retry.

**Evidence**  
Compare settings, art and history checksums before and after recovery.

### 50 · Default players

Start in `Emulators.java`. Choose automatic, system and game overrides. Remove the chosen emulator and retry a known title.

**Evidence**  
Record resolved package and a usable fallback picker for each missing target.

### 51 · Peanuts Native

Start in `Peanuts.java`. Check detection before and after installing a supported variant, then grant its prepared game folder.

**Evidence**  
Log detected packages separately from discovered titles to isolate each failure.

### 52 · Settings → Games → Scrape

Start in `ScrapeRun.java`. Run Scrape on missing, unreadable and protected images. Regrant card access and retry only failures.

**Evidence**  
Verify the unreadable list clears and custom artwork retains its checksum.

### 53 · Accuracy and speed

Start in `ScrapeNames.java`. Build a labeled set of regional releases, disc numbers and deliberate misses. Compare candidate ranking and elapsed time.

**Evidence**  
Report correct matches, false matches, unresolved titles and median time against the prior build.

### 54 · Services and privacy

Start in `ServiceKeys.java`. Use consented test accounts. Deny access, expire a session and disconnect after syncing progress.

**Evidence**  
Verify no secrets in exports or logs and no requests after disconnect.

### 55 · Media and player lounges

Start in `MediaHub.java`. Queue local tracks, inspect artwork and avatar, skip a missing file and return from sleep.

**Evidence**  
Record order, playback position and correct recovery from unavailable media.

### 107 · Peanuts on the Thor

Start in `PeanutRecents.java`. Launch a prepared game, retry via recents, deny its folder permission and restore access.

**Evidence**  
Compare resolved title IDs and verify missing permission offers recovery.

### 108 · Live artwork search

Start in `Covers.java`. Reorder artwork sources, pause midway, resume offline and reconnect with protected art present.

**Evidence**  
Compare request counts and image hashes to detect duplicate work or overwritten custom covers.

## Project review and future features

### 56 · Other launchers

Start in `StartupMode.java`. Switch default Home between Cartigan and a second launcher, then return through setup and Quick.

**Evidence**  
Capture both transitions with no repeated onboarding or loss of selected wallpaper.

### 57 · Ten core departments

Start in `REQUIREMENTS.md`. Assign each department a concrete test, owner and evidence link. Pair hardware and UI checks on the same build.

**Evidence**  
Record ten reviewed entries with failures assigned and retest dates.

### 58 · Research and design review

Start in `REVIEW.md`. Compare the same setup, navigation and launch tasks in available reference launchers. Document unavailable comparisons.

**Evidence**  
Keep dated observations and a decision for each proposed change.

### 59 · Performance and quality

Start in `FramePacing.java`. Profile identical cold starts, scans and repeated folder opens on both builds. Review allocations and dependencies.

**Evidence**  
Compare median and slowest frames, memory growth and startup times with the same library.

### 109 · Manuals and achievements

Start in `PlayManual.java`. Prototype separate manual and achievement views keyed by game. Try a missing PDF and disconnected account.

**Evidence**  
Check offline manual access and a clear unavailable state without blocking play.

### 111 · PC shortcuts and companion widgets

Start in `PocketApps.java`. Prototype an opt-in shortcut grid with a test text editor and two movable widgets.

**Evidence**  
Log one intended key event per tap and verify layout persistence without focus theft.

### 112 · Private social features

Start in `LocalRoom.java`. Use two disposable profiles to test private defaults, explicit sharing, revocation and disconnect.

**Evidence**  
Compare visible fields on both ends and confirm no further sharing after revocation.

## Install, updates and release

### 16 · Full library

Start in `StartupRecord.java`. Trace launch through index restore, first paint and first accepted input on a clean profile and an upgraded one.

**Evidence**  
Log boot times and open a game from each restored grid without a second launch.

### 60 · Distribution

Start in `release.sh`. Build from a clean source archive and inspect manifest, certificate, alignment and packaged assets.

**Evidence**  
Save artifact digest and verifier output together with the matching version and source commit.

### 61 · Final alpha and trailer

Start in `REVISION.md`. At R1000 freeze the candidate, replay acceptance sessions and capture real setup, navigation and launch footage.

**Evidence**  
Match the trailer to the frozen build and attach playback and release checks.

### 71 · Public release

Start in `ReleaseFeed.java`. After publication, open the release while signed out. Download the source and APK from the tag.

**Evidence**  
Compare license, filenames, package, digest and signer with the frozen candidate.

### 72 · Update verification

Start in `AlphaUpdates.java`. Exercise valid updates and fixtures with wrong package, signer, version or digest.

**Evidence**  
Record the accepted upgrade and one rejection reason per invalid fixture before installation.

### 73 · Live update on the Thor

Start in `UpdateInstaller.java`. Use a published update on a backed-up Thor. Interrupt download, deny installation, cancel and retry.

**Evidence**  
Record manual and automatic outcomes plus retained settings after Android confirmation.
