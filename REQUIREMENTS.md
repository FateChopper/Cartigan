# Cartigan · AYN Thor release checklist

**Alpha 0.0.8 · R366 · December 21, 2026** · Next milestone **R1000 final alpha**

| Review scope | Checked | Open |
| --- | ---: | ---: |
| Software changes and earlier checks | 90 | 0 |
| Design, device, service and release acceptance | 0 | 63 |
| All checklist items | 90 | 63 |

Install Cartigan alongside Alpha 0.0.3. Each app keeps its own settings. Future updates use the 0.0.5 signing certificate. Testing on a physical Thor remains open. Software checks cover code and simulations. The installed Alpha is unchanged. Testing on both Thor displays is still open.

[View the complete revision index](#revision-index) · [Check the current release](#9-current-release-acceptance)

## R363 · Alpha update checks

- [x] **R363 · Package identity.** Compile the candidate with Android SDK 35. Compare the package name and version code against the signed R352 Alpha.
- [x] **R363 · Signing protection.** Check that the release tool stops on a missing key or a different certificate. Verify that it does not generate a replacement key.
- [x] **R363 · Release checklist.** Filter to the four distribution checks. Verify that the pending count follows changes and that clearing filters keeps notes.
- [x] **R363 · Classic drawer.** Open a Classic folder. Verify its color, the close control and keyboard return to the selected folder.

## R362 · Classic home

- [x] **R362 · Classic startup.** Open the dual preview with Classic folders. Switch to Showcase, return and verify the folder selection.
- [x] **R362 · Folder focus.** Move across folders. Check the corner cursor, count badges, and matching upper folder and analog ring colors.
- [x] **R362 · Shortcut focus.** Move down into the four shortcuts. Check their labels and return to the library without moving the grid.
- [x] **R362 · Compact controls.** Check the device controls and case colors at phone width. Verify that the touch targets stay distinct and keyboard focus remains visible.

## R361 · Play and return to Showcase

- [x] **R361 · Playable Tropic Rally.** Open Tropic Rally in Showcase. Start a run, steer left and right, pause and resume. Try the companion below and check that the same run stays on the upper screen. This offline demo runs in the browser without an emulator.
- [x] **R361 · Companion controls.** Use the on-screen buttons, keyboard and simulated controller to move through Apps, Now playing and Quick. Type a game note and check that the text stays in the editor. Once the display dims, the first input should only wake it.
- [x] **R361 · Showcase return.** Open a game’s details, go back, then open its companion. Track a goal in Quick → Achievements. Return to Showcase and check that the same game has focus and shows its progress. Switch profiles and check that the selection and demo goals reset.
- [x] **R361 · Input isolation.** Open the AYN controls above and tap a game below. Close the controls and check that the selection stayed put. Open the checklist or controls guide and send movement and confirm commands. No game should start behind the dialog.

Use **Related tests** for the five open acceptance checks covering In-game companion, AYN and Quick, Game notes during play, Manuals and achievements, and Input during play. Importing an R360 review updates its 140 matching items and preserves the four R361 entries.

## R360 · Motion and game progress

- [x] **R360 · Folder transitions.** Pull a folder open, reverse the gesture and return to the same tile. Check repeated opens and closes for a jump, detached cover or duplicate action. Repeat with reduced motion. Firefox kept the same pocket, cover and selection through reversals, cancelled drags and paging. A burst of 32 moves produced one style update in normal motion and none with reduced motion.
- [x] **R360 · Browser timing report.** Choose AYN → Display. Sample both preview screens while navigating. Check interruption handling and export the report locally. Browser callback intervals alone cannot establish the frame rate on a Thor. A full eight-second capture in Firefox recorded both panels while opening and closing folders. The JSON export, percentiles, swapped screen labels and partial report after a swap all passed.
- [x] **R360 · Android frame timing.** Use Android FrameMetrics to record each active window separately through Display report. Test timing summaries, unsupported windows, cancellation and cleanup. Leave Handheld display rates open until both screens have been measured on a Thor. Host tests with simulated Android windows passed for frame intervals and budgets at 60 and 120 Hz, lost reports, timeout, pause, removal and stale callbacks. On-device measurements remain open.
- [x] **R360 · Demo achievements.** In the offline game preview, open Quick → Achievements. Check sample goals, switch games and profiles, and return to play. Keep demo progress separate from live accounts. Firefox verified title-specific goals, filters, per-profile reset and return to play. An imported game with the same name received no demo goals.
- [x] **R360 · Showcase layout.** Switch to Showcase. Check that Continue spans two columns, the game tiles are the same size and the dock is centered. Use the controller to reach every tile and the dock. Confirm the upper artwork follows the selection. Open the hinge with normal and reduced motion, then switch back to Classic. Firefox verified a double-width tile, equal gaps, eight selections, five centered shortcuts, matching upper art, return from play, screen swaps, details and Classic folders at 320, 360 and 1260 pixels. The lid and display share a pivot. Reduced motion leaves them still.

The R360 Related tests shortcut brought together Folder motion, Performance and quality, Handheld display rates, and Manuals and achievements. These existing acceptance checks stay separate from software results.

## R359 · Lower screen spacing

- [x] **R359 · Classic folder spacing.** Check the four columns and three rows on the lower screen. Compare the gaps between adjacent folders and between rows. Move to the bottom shortcuts and back. Check that the last row, captions and shortcut buttons stay separate. Across eight simulated sizes the four shortcut targets stayed fixed under focus. At 435 × 379, the gaps across columns, between rows and above the shortcuts measured 13.6, 12.5 and 14.6 CSS pixels.
- [x] **R359 · Pearl game selection.** Open All games. Move to each edge of the grid. Watch the selected title and Start prompt. Check that the other covers stay in their slots and each button remains reachable. All 96 selected positions across eight sizes kept the title and Start prompt clear of adjacent covers. Use Pearl names to switch between Focused and All.
- [x] **R359 · Upper title.** Compare short and long names on the upper display. Check that the selected title stays legible, the count leaves enough room and the corner controls remain clear. All 75 browser cases passed across five sizes and three theme and wallpaper combinations. Longer names and large counts can use separate lines.
- [x] **R359 · Compact companion.** Open In game on a small panel. Move between Apps, Now playing and Quick. Check the active controls, then return to the same selection. Ten views and 85 targets passed in Chrome, including Apps, Quick, the manual and returning from a nested view.
- [x] **R359 · Reference review.** Compare Cocoon, iiSU, NeoStation, Tandem, ZNeko Launcher, ES-DE, slot. for Android, GammaOS Nano, WatermelonDS and Thor Wayfinder. Record a source and a Cartigan design check for each. Keep the 3DS and Wii U menus as separate visual references. The source archive includes the comparison in REVIEW.md. Design references below link to all ten projects. Testing covered Cartigan in the browser and in host simulations.

## R358 · Classic folders and controls

- [x] **R358 · Classic folders and shortcuts.** Check the Classic folders and colorful icons along the bottom. Change pages with the page indicators and shoulder buttons. Confirm the side arrows are gone and returning from a folder keeps the selection. Firefox verified the Classic pockets, four shortcut buttons below the grid, a saved R357 profile and custom grid sizes. D-pad and shoulder inputs, dots, simulated horizontal swipes and folder re-entry passed without side arrows.
- [x] **R358 · Navigation and rendering.** Move through the grid repeatedly. Check that selection changes reuse visible tiles and that hidden views avoid unnecessary rendering. Target 120 Hz on supported displays. Measure both panels separately on the Thor under Handheld display rates. The preview kept the selected game and upper title in sync over 48 moves, including a separate run using a simulated 120 Hz refresh driver. The hidden upper preview paused. Java host tests covered 120 Hz requests, slower fallback modes, display swaps, Eco and power saving. Physical presentation remains open under Handheld display rates.
- [x] **R358 · Upper folder and logo.** Inspect the upper folder seams as it turns. Compare the two openings in the Cartigan mark. Both should have the same width, height and corner radius. Front and oblique browser views showed the side walls recessed behind the pocket. The shared Cartigan glyph now repeats the same rounded screen and cutout on both halves.
- [x] **R358 · AYN controls.** Open the expanded AYN controls. Move through the available actions, activate a control and dismiss the panel. Verify that focus returns to the launcher and no game opens by mistake. All six AYN shortcuts passed simulated Android routing tests. Firefox checked touch targets, row and column navigation, selecting a shortcut, the browser timing readout and dismissal without changing the active game.
- [x] **R358 · In-game preview.** Start the in-game preview. Check the companion artwork and controls on a compact screen, then open and close Quick and return to the library. Verify the selected title stays in sync. Firefox checked the redesigned preview at handheld size with Ember Vale selected. Quick opened and closed, the artwork matched the game, and both displays returned to the same selection.

## R357 · Pearl home screen

R358 superseded the Pearl folder design. The following checks record the earlier preview.

- [x] **R357 · Pearl tiles and cyan selection.** Move between folders and games. Check that the cyan frame follows one selection, the title stays readable and opening a folder keeps the correct game in focus. R357 passed in Firefox. All 12 demo games showed the full selected title at 350 × 305. The selection followed the D-pad, reused the tile and returned to the same game after reopening.
- [x] **R357 · Shortcuts and paging.** Try the shortcuts along the bottom. Change pages, open a folder and return. Verify that the page controls and game tiles stay separate on a small display. R357 passed in Firefox on compact and wide displays. Button centers were reachable. The tests exercised page dots, shoulder inputs, lower shortcuts, the pinned layout and return from Grid view.
- [x] **R357 · Checklist continuity.** Check the 122 earlier items, open software and acceptance filters, backup export and import. Confirm that notes survive and importing an older review leaves new checks alone. Firefox and Node tests passed. A test backup in R356 format restored all 122 earlier checks and notes without changing the three new items.

## R356 · Lower-screen controls

- [x] **R356 · Lower-screen gestures.** The Quick panel rejects delayed taps from a previous game and cancels two-finger presses. Host tests cover wake behavior and compact layouts.
- [x] **R356 · Read a game manual.** Reader tests cover a swipe at fit size, double-tap zoom, pan, skipping damaged pages and restoring the last good page.
- [x] **R356 · Private manual storage.** The file picker and store reject stale profile results, oversized files and failed replacements. Scanner tests keep a Switch manual linked through Peanuts.
- [x] **R356 · Hardware input.** Host tests cover held volume with delayed feedback, keyboard reconnects and late AYN events. Confirm the timing on hardware.

## R355 · Alpha update candidate

- [x] **R355 · Compatible updates.** The update screen shows the installed version, latest published Alpha and last successful check. Host tests distinguish a separate Test release, a newer local build and failed requests.
- [x] **R355 · Permission and installer retry.** Java fixtures cover declined permissions, duplicate results and canceled installs. Canceling revokes the previous grant. A valid download can be used again.
- [x] **R355 · Switch game notes.** Scanner tests keep the selected Switch game as the owner of its notes when launching a Peanuts shortcut or a matching file.
- [x] **R355 · Game notes.** Write a note, mark it done and reopen it. Check deletion, interruption while typing and isolation between games and profiles. Confirm the preview keeps its own temporary notes. R357 passed in the Firefox preview and Java host tests with simulated Android views. The tests covered an interrupted Greek draft, per-game notes and profile changes.
- [x] **R355 · OLED black.** Turn on Start in OLED black for one game. Verify a tap wakes the companion without activating an action. Let it go idle and confirm it returns to black. Check another game still uses its original style. R357 passed with the five-second timer in Firefox, including wake without input and independent settings for a second game. The host tests also exercised idle and wake events.
- [x] **R355 · Turn cartridge.** Open details, turn a cartridge and return to the front. Try turning midway, leaving details during a turn and using reduced motion. An old tap must never launch a game. R357 passed simulated controller and pointer turns in Firefox with normal and reduced motion. Reversing a turn and leaving mid-turn caused no launches.
- [x] **R355 · Peanuts game matching.** Match a Switch game by exact base title ID. Check an untagged game, a conflicting filename and duplicate entries. A single Peanuts launch must preserve the default Switch emulator. R357 host tests passed for exact, missing, duplicate and conflicting identifiers. A one-time Peanuts launch kept the default player.
- [x] **R355 · Peanuts shortcuts.** Test shortcuts from two installed builds. Remove the chosen build or revoke shortcut access before launch. Check that Cartigan stays in the library or offers the correct fallback. R357 now checks access again at launch. Simulated Android package and shortcut tests passed for two owners, disabled or removed builds and permission loss.
- [x] **R355 · Artwork source order.** Reorder sources, reopen Settings and switch profiles. Check that each profile keeps its ranking and unavailable providers are skipped. Check that no API key reaches the launcher page. R357 passed 192 simulated provider scenarios, profile switching and reopening Settings. The tested web messages contained no API key. Live services remain unverified.
- [x] **R355 · Pause and resume artwork searches.** Start an artwork search and browse the library. Open a text field, pause, resume and cancel. Check the draft stays intact, progress waits for the final result and late results cannot change another profile. R357 passed simulated progress, pause, resume, cancellation and profile switches. The draft and selection survived, and delayed results stayed out of the new profile.

## R354 · Cartigan Review

- [x] **R354 · AYN on top only.** The hardware shortcut now places Wi-Fi, Bluetooth and Sound on the upper window. B or AYN dismisses it. The lower library stays attached. The host tests and dual preview checked dismissal, selection, lost focus and game ownership.
- [x] **R354 · Browser touchpad.** On a supported paired Thor, use Browser in the ribbon. Move with one finger, tap to click and scroll with two fingers or the side strip. Gesture tests covered canceled touches, scroll thresholds and accidental clicks.
- [x] **R354 · Typing in the browser.** Address opens the keyboard. For page text, tap a field and switch to typing. The lower deck targets the browser’s own editor. Tests covered focus loss, local routing and switching between typing and the pad.
- [x] **R354 · Browser isolation.** The signed manifest keeps the browser private in its own process. It uses a separate WebView profile with no launcher bridge, file picker or file access. Website requests require HTTPS. Search terms go to DuckDuckGo when submitted.
- [x] **R354 · Keyboard recovery.** A failed lower keyboard window now retries the current editor before showing local keys. A held Delete stops on focus loss. The new regression tests reproduced both earlier failures.
- [x] **R354 · Volume holds.** A pending change waits for audio feedback before another step. The opt-in key filter also reaches the focused game shelf and its dialogs. The Java tests covered refusal, delayed readback, repeated events and release.
- [x] **R354 · Settings and Controls.** Y shows live matches and a group hint. A resize keeps the selected row in view. The Controls guide has compact pages with visible Back, Previous and Next actions. Controls passed six layouts and two themes.
- [x] **R354 · First launch.** An empty scan offers retry. A successful scan offers Continue. Find missing covers sends only uncovered games and requests artwork only. Final setup shows the chosen theme, layout, screen and music.
- [x] **R354 · Soundtrack previews.** With music on, pause on a track to hear it before choosing. B restores the previous track. A selects it. The tests verified a rapid cancel and no unwanted playback while muted.
- [x] **R354 · Separate Review updates.** The Review APK has its own update feed. Tests checked both release channels, mismatched releases, installer verification and APK identity. R353 needs one manual install to enable these checks. R352 needs the original signing environment.

## R353 · Review build

- [x] **R353 · Settings and search.** Settings now has Home, Games, Device, Apps and System pages. Press Y to find a setting by name or topic. The controller and touch tests verified row memory, direct navigation, empty results and Back.
- [x] **R353 · Returning to Quick.** Going into Settings and back restores the Quick group, selected row and navigation side. Compact and wide layouts keep the selected action aligned when the screen changes.
- [x] **R353 · Menu and grid motion.** Glide moves one tray per turn. A new turn supersedes the old one. Unseen wallpaper motion pauses under menus, and 164 simulated focus moves avoided rebuilding the widget grid. Changed artwork and display handoffs still reach the other screen.
- [x] **R353 · Display selection.** The display policy chooses an available mode up to 120 Hz per screen at the current resolution. Tests covered different panels, swap, power saving and display loss. Physical output still needs testing.
- [x] **R353 · Charging feedback.** The status icon and brief charge indicator react to plugging in, unplugging and full charge. Repeated status reports do not replay the effect. Reduced motion has a static indication.
- [x] **R353 · Keyboard focus.** The launcher ignores stale releases and composition events and restores the draft after interruption. The Android keyboard and native dialogs wait for their input connection or focus. Browser and Java tests cover the reports of closing before typing.
- [x] **R353 · Held volume buttons.** The first press adjusts media. One repeat path handles a hold, even if the firmware also sends repeats. Tests checked release, loss of focus, muting and fallback when a volume change is ignored.
- [x] **R353 · First launch.** Pick music, grid or carousel, and library display during the four-step tour. Seven screen sizes, a display connecting during setup, Skip and optional Home selection passed browser checks.
- [x] **R353 · Music arrangements.** Bamboo Rain and Harbor Lights have new parts and softer transitions. Offline stereo rendering checked the reprises and loop boundaries, plus the piano option. Listening on Thor speakers and headphones is still open.
- [x] **R353 · Separate Android build.** Verified the Cartigan Review package, Android signature, alignment and packaged assets. Its ID differs from the R352 alpha and its updater is off. Keep R352 installed and use a separate test folder for SD data.

## R352 · Software changes

- [x] **R352 · Quick panel.** The Quick panel now reserves space for each icon and highlights the selected control on older WebViews. A compact layout keeps both the title and status inside each row. Press Left from any control on the wide Quick panel. Return with Right, A or Start. Switching between Connections, Console and Library through the side menu restores the row in each group until you close Quick. L and R still switch groups at the same row.

## R351 · Software changes

- [x] **R351 · Keyboard.** The Android keyboard stays available after an editor restart. In Cartigan, the keyboard preserves the draft and cursor through a screen swap. An Android 10 crash before the first keystroke is fixed.
- [x] **R351 · AYN menu and motion.** Press Left on a control to reach the side menu. Use the D-pad to browse and A to select. L and R switch pages. Switches keep focus while changing in place. Folder pages settle sooner, even with 30 cards.
- [x] **R351 · Volume.** Hold either end of the rocker to keep adjusting. The animated meter shows a short wave for each change and respects reduced motion. Releasing the key ends the repeat.

## R345–R350 · Software changes

- [x] **R345 · One handheld mark.** Two equal rounded frames replace the controls, heavy shadows and circular badge. The Android icon, header, menus and folders use one master.
- [x] **R346 · Large cartridge.** The selected case floats over a changing shadow. It leans toward the next game as the light travels across the cover. The touch target stays still.
- [x] **R347 · Lower grid.** Only the selected cartridge lifts and tilts. Labels and buttons stay in place. Wallpaper motion and cartridge motion have separate settings.
- [x] **R348 · Both displays.** Cartigan requests 120 Hz on each display that advertises support, including existing overclocked modes. The display report helps check the result. The native companion uses display timing for a slow 18-second turn with a gentle float and bank.
- [x] **R349 · GitHub updates.** The updater checks public releases and inspects the downloaded APK before handing installation to Android for confirmation. The live release path still needs testing.
- [x] **R350 · Music.** Harbor Lights and Bamboo Rain have new melodies and arrangements. Listen on the Thor to check the mix against navigation sounds.

This checklist groups feature requests by area and tracks earlier milestones in the revision index.

## R333–R344 software checks

- [x] **Matching folder faces.** In light and dark themes, the upper folder uses the same category symbol and visible artwork as the tile. Off, Cover and Fan control both displays. Empty pockets hide the outside logo and missing covers show initials.
- [x] **Cartridge print.** Tested the physical strip with 59 system names at six display sizes. The full platform name remains under the selected cartridge. Missing artwork uses an illustrated label.
- [x] **Compact layouts.** Verified a single active dock selection and reserved space for two lines under each cartridge. Tested narrow lower displays and retained saved layouts. R344 also gives Android app names more room at 800 × 480. Long names can still truncate in narrower cells.
- [x] **Folder opening and closing.** Inspected all twelve covers during a return, interrupted gestures and rapid reversals. Confirmed cleanup on resize, visibility loss and reduced motion.
- [x] **In-game movement.** Tested 54,006 native projections. The 18-second default tilt keeps the front visible, including when dimmed. Checked the idle timer after interrupted touch, blackout and clock restart with Android test doubles.
- [x] **Folder sound and touch feedback.** Rendered synthesized open and close sounds. Tested interrupted actions, resize and mute. Listening on device and the physical motor remain open.
- [x] **Native setup and Quick controls.** Checked the launcher drawable and rounded type in service setup, guarded input fields, battery listener cleanup and both screen assignments in host tests.
- [x] **Unreadable artwork.** Simulated a missing file, a failed decode and a readable image. Verified separate counts and safe reopening in Library check. No extra artwork requests were sent to count failures. Only covers that Home tried to show can produce warnings.

## Earlier software checks

- [x] **Launcher startup.** R329 opened Welcome, Home, Settings and Scrape on Android 10 with WebView 74. R331 preserved setup on upgrade and opened the Scrape menu. R332 opened Home after an upgrade and showed All games in full at 800 × 480. R343 opened the Android folder in the VM and returned to the same tile with B. R344 installed over it and matched the release digest. The software renderer used reduced motion.
- [x] **Cartridges.** Inspected the front, back and fourteen perimeter panels of the showcase, tested manual rotation and sampled the earlier 15-second idle movement. Confirmed safe cancellation during insertion.
- [x] **Shared mark.** Matched the header, folder, menu and companion silhouettes to the handheld master. Checked both WebP copies, the standalone HTML and the signed package.
- [x] **Lower Home.** Tested four columns by three rows, partial final pages, large and compact views, saved grid settings, touch and controller navigation. Empty libraries have an import shortcut.
- [x] **Controls.** Tested the new Browser slot in the ribbon, controller focus, custom assignments and saved theme changes in the browser. The Android browser app itself needs a device check.
- [x] **Companion.** Checked the Apps, Now playing and Quick transitions, the wake guard, session clock and artwork bounds with offline HTML and Android host tests. The preview has local sample utilities.
- [x] **Display details.** Tested the battery pulse and static charging state with simulated events and the optional screen saver on both preview screens.
- [x] **Scraping.** The packaged scripts on Chromium 74 selected 23 library entries, 11 in one system and one filtered title using a recording bridge. No real provider request was made.

## Remaining acceptance checks

The checks below stay open until their full acceptance conditions have evidence. A working browser test does not verify the physical handheld. Record the APK revision, environment, steps and result for each check. AYN button behavior, dual displays, Peanuts Native, SD storage, services and docked play are beta gates.

| Acceptance group | Open | Evidence needed |
| --- | ---: | --- |
| Interface and visual review | 14 | Review the screens, gestures and navigation together across layouts and themes. |
| Thor, displays and audio | 26 | Test on the handheld with both screens active. Measure refresh rates and check physical controls, sound and wake behavior. |
| Storage, emulators and services | 10 | Try real SD storage, game libraries, installed players and connected services. Check permissions and offline recovery. |
| Project review and future features | 7 | Review the remaining design and performance goals. Complete and test features still in development. |
| Install, updates and release | 6 | Verify a signed install and update using the 0.0.5 certificate. Check downloads and release files on the Thor. |

## Decisions to carry forward

| Earlier request or milestone | Decision to preserve |
| --- | --- |
| Early Thor pun, yarn character and successive logo experiments | Use **Cartigan**. Keep a minimal, uniform, one-color dual-screen handheld mark with the clarity of the approved later direction. |
| Plain backgrounds and repeated wallpaper revisions | Lead with the R10 choice of white, mint waves and floating shapes. Keep alternatives selectable. Animate the actual symbols in the launcher, including on the Thor. |
| Larger folders, 2 × 3 grid and a tentative square grid | The default is **three rows of four** on handheld. Preserve legibility, existing personalized layouts and a distinct landscape TV layout. |
| Quick settings and AYN shortcuts | Keep the physical AYN strip independent of the lower display. Preserve full Quick through the on-screen shortcut. If a game owns it, protect gameplay. Keep AYN shortcuts off the lower display. Lower companion controls are a separate, deliberate touch action. |
| Theme workshop, saved mixes, Play later | Replace the visible Play later shortcut with Browser. Use **Change theme** and persist committed edits immediately without requiring a preset name. Preserve old queues and customizations during migration. |
| R20, R30 and R50 polish passes, R91 and R100 device builds, R300 review milestone | Retain their feedback and test evidence. Current delivery means the latest actual test build. Revision numbers track completed changes. |
| Daily development | Aim for 100 meaningful, independently reviewed revisions in the daily run. Record actual results and unfinished work. Count a revision only after review and testing. The next long-term target is the verified R1000 final alpha, its trailer and a separate beta decision. |
| Repeated APK and ZIP downloads failing on the Thor | Keep the APK, ZIP and offline HTML options. Publish only reviewed project files. Never publish signing keys, profiles, credentials, personal notes or games. Check both download routes on the Thor. |

## 1. Startup, Android access and setup

- [ ] **Full library · VM check passed on R329.** Test clean installation, same-signer update and a cold boot. Reach a responsive folder grid, open Start → Games → Scrape, navigate Settings, close and relaunch. Check both displays, return from a game, sleep, restart and process loss. Record WebView version and the first usable frame. Capture errors separately from Android launch timing.
- [ ] **Native recovery · Present.** Induce an unavailable renderer. Reach apps, saved games, console controls, display report, retry and a one-time full launch. Confirm a failed retry leaves a usable way out. Verify native shortcuts, returning to the current profile and switching Android's default Home both ways.
- [ ] **Welcome tour · Present.** Review all four steps on small and large screens. Check the illustrated welcome, upper-screen instructions, controller cues, theme trial and Back, ROM picker cancellation, delayed scans, emulator choice, counts, and optional Home selection. Test touch, controller, skip and replay. A returning user should keep existing choices. **R353** The tour passed at seven simulated sizes. Test a fresh profile and a second display on the Thor. **R354** Try a folder with no games, then one with artwork and gaps. Check retry, the cover count and the final summary.
- [ ] **Every menu · Partial.** Review Settings, nested lists, empty folders, loading and errors, recovery, service keys, permissions, confirmations and keyboard prompts in both themes. Use readable console actions, visible focus, Back and safe cancellation. Clearly signal handoff to Android-owned dialogs. Keep permission refusal usable. **R353** Five Settings pages, Find and Quick return passed automated navigation checks.

## 2. Visual redesign and identity

- [ ] **One logo · Device check.** R258 introduced a detailed color mark. R318 included `design/Cartigan-Handheld.svg`, web and Android copies of `brand.webp`, and separately drawn device symbols. R322 restored the requested silhouette. R333 aligned category symbols, R339 fixed rear bleed and R340 updated the Android service form. R345 simplifies the shape to two matching cases with centered screen openings. Check the launcher icon, top-left mark, paired header, boot, setup, recovery and lounge marks from one master. Compare small and large sizes, light and dark surfaces, and both HTML exports against the installed app. Keep controls recognizable as controls.
- [ ] **One type system · Partial.** Use a consistent rounded handheld-style face and weight hierarchy. R260 shared Nunito with the native companion. R340 extended it to native service setup. Audit native loading, quick controls, keycaps, app labels and all headers for remaining platform defaults, missing characters and clipping. Match folder and cartridge title styling on both panels.
- [ ] **Upper header · Prior Thor defect.** Recheck the reported broken, transparent text. Give the selected name priority over the title count. Test All games, one title, large totals, Android names, long translations and fallback fonts. Inspect opaque text and compact corner icons over bright, dark and custom art after wake, swap and docking. Keep generous touch targets.
- [ ] **Status indicators · Partial.** Home can show clock, date and battery level. Verify the R330 charge-start and unplug feedback, a quiet steady state, low and unknown battery handling and a reduced-motion equivalent. Verify the real battery signal after sleep. Keep time and charge readable during a game. **R353** Plug, unplug, full charge, deduplication and reduced motion passed in simulation.
- [ ] **Live wallpapers · Present in software.** Observe moving symbols for longer than a full cycle in every scene, including the custom-photo treatment. Test both assignments independently, theme changes, pause/resume, animation speed, density, compatibility playback, Eco and reduced motion. Confirm the motion directly inside the Thor launcher. **R353** Background pause and resume passed for menus. Check power draw on each panel.
- [ ] **Screen savers · Device check.** R331 adds Appearance → Screen saver. It must stay off on first install. Check preview, enabling, timeout, wake, disabling and persistence. Keep this independent of the in-game five-second dim and Android device lock.

- [ ] **Fully 3D cartridges · Device check.** Rotate a real cover through 360° on the upper display. Inspect the notch, contact spacing, rails, screws, backplate and serial. Compare the same title in a lower grid, the shelf and TV view. Check that changing artwork replaces only its own label. The focused lower thumbnail uses reduced geometry. Verify frame pacing and heat in dense grids and when unplugging a TV.

## 3. Folders, dock and customization

- [ ] **Cocoon-inspired bottom-screen redesign.** Rebuild the Classic lower screen around how players browse, open a folder, pick a game and return. Use Cocoon as the primary reference for layout and navigation. Rethink how the dock and Quick controls fit into that flow. Keep opaque folders, adjustable grid density and a clear selection without a permanent header or footer. [See the implementation plan](IMPLEMENTATION.md#152--cocoon-inspired-bottom-screen-redesign).
- [ ] **Handheld grid · Device check.** The lower panel now defaults to four columns and three rows. A custom grid is still possible. Verify the requested four columns and three rows for folders and games on fresh profiles. Check spacing, focused outline, long names, counts, last partial page, empty states, large text and absence of overlaps with the dock.
- [ ] **Smart folders · Present.** Review platform grouping, all games, favorites, recent, searches, collections and user rules with overlapping membership. Check rename, sort, reorder, pin, cover, color and folder music. Ensure a rescan keeps valid selections. Present each game as a cartridge with coherent shell artwork or a readable fallback.
- [ ] **Folder motion · Partial.** Remove the reported detached pull-away appearance. Open from the selected tile with a continuous pocket and cover movement. Close with B, tap or the pull gesture to the same tile, page and selected game. Test immediate reversal, interrupted drags, rapid paging, swaps, rescan and reduced motion. Require one action per gesture. **R353** Folder motion and interrupted grid turns passed the browser tests.
- [ ] **Dock and shortcuts · Present in software.** Match dock color, shape and spacing to the active theme. Exercise D-pad, left stick, right stick, touch, A/B, shoulders, repeat and release. Enter and leave the dock without losing grid position. Test remapping, pins, pages, controller disconnect and return from an app.
- [ ] **Browser · Device check.** Browser replaces Play later on the default ribbon. Play later remains a selectable tool. Test a configured browser, missing browser, Back and a game active above. Keep ROM-folder browsing and web browsing distinct. **R354** On the Thor, open Browser from the ribbon. Try a web address, tap a page field with the lower touchpad and type. Check two-finger scrolling, Back, Home, reconnect and single-display fallback. No site access or physical touch has been verified.
- [ ] **Theme changes · Partial.** Change theme saves ordinary edits automatically. Older named themes are still accessible. Let a single committed change persist across relaunch, profile switches and SD storage. Preview by focus should remain reversible. Cover wallpaper, accent, keycaps, dock, cartridge, motion and soundtrack. Preserve existing saved settings without making named presets mandatory.
- [ ] **Widgets · Partial.** Built-in widgets and configurable shortcuts exist. Verify adding, removing and arranging them, independent screen layouts and restoration after restart. Define and test the extension path for additional widgets. Unrestricted third-party widget support remains unproven. **R353** Focus changes, day rollover, paging and a library rescan passed in the widget test.

## 4. Lower screen during play and TV

- [ ] **In-game companion · Partial.** Spotlight, Gallery and Cartridge exist. Preserve the selected wallpaper during handoff. Show game or app artwork, a readable title and system, local clock, battery and separate elapsed session time. Check missing covers, Android app icons and all system and title overrides. Never show private editor contents on the other display.
- [ ] **Slow rotation · Prior visual defect.** Watch full idle cycles, then drag to inspect the sides and rear. Keep labels upright, the spine flush, faces correctly oriented and speed smooth through the midpoint. Avoid sudden flips or mirrored lettering. Test still mode, return from dim, swaps, cancellation and changing games.
- [ ] **Touch companion pages · Device check.** From the center, swipe right for chosen Android apps and left for a compact dashboard of quick controls. Provide visible tap alternatives and a return path. R329 added direct tabs and swipe navigation. Verify selection of preferred apps separately from the installed-app list. Check actual lower-screen app placement, supported controls, dismissal, denied launches and return while the game keeps input and stays visible.
- [ ] **OLED behavior · Present in software.** Dim five seconds after the last interaction by default. Stop motion, shift the content beneath a fixed veil immediately and at 20-second intervals, then respect the optional black timeout. First touch only wakes and recenters. Test Stay bright, assistive technology, overrides, screen off and reactivation. These measures can reduce static exposure. OLED wear is still possible.
- [ ] **Dual-screen games · Partial.** Release the lower display for DS and 3DS titles and honor system and game choices. Check full-screen Android apps, both assignments, Peanuts routes, emulator exit and failed launches. Never cover a game's second display with Cartigan controls.
- [ ] **Docked landscape · Software checks only.** Connect a TV from Home, a folder, setup and during insertion. Verify automatic and manual modes, actual 16∶9 landscape output, large-screen focus, overscan, controls, HDMI audio and controller-only operation. Exclude private alerts, notes and search contents. Undock to the same title and display assignment. Check mirroring and independent display modes separately.

## 5. Controls, motion and sound

- [ ] **Thor controls · Partial.** Compare every overlay and prompt to the physical Thor. Test printed face buttons, both sticks and clicks, D-pad, triggers, shoulders, Start, Select, Home, Back, AYN and volume in each controller mode. Verify calibration, remaps, fallback mapping and restoration. Compare touch and controller navigation through the same menus.
- [ ] **AYN and Quick · Firmware-dependent.** Test detection, opt-in mapping, repeated presses, hold, dismissal during opening, permission denial and stock restore. Check the upper-right bell, optional inbox, Y swap where labeled, search, recent games, folder preview and system shortcuts. Keep the panel console-styled and on the physical top. Record any OEM dashboard separately. Exclusive interception remains open where firmware consumes the button. Move left from a control, navigate to Library and return. Switch pages rapidly with L and R and look for stutters. On the Thor, highlight Do Not Disturb and press Left, then Right. Verify focus returns to Do Not Disturb. Check again after visiting Console and Library through the side menu. **R353** Quick return and key handling passed simulated checks. Verify real AYN button delivery. **R354** During an unfinished lower-screen search, press AYN twice. The lower view, selection and draft must remain unchanged. Repeat with the displays swapped and while another app owns the top.
- [ ] **Keyboard · Partial.** Verify themed keys inside the library, Quick, search, service dialogs and recovery, plus the separately enabled Android input method in other apps. Test both displays, cursor motion, symbols, numeric and hex entry, delete repeat, private fields, physical keyboards, rotation and restoring another IME. Android controls placement and availability outside Cartigan. Leave both keyboards open for 30 seconds before typing. Swap screens midway through an edit in Cartigan and verify the cursor. **R353** Leave a field untouched for 30 seconds, swap screens, then type. Repeat inside a second app with the review keyboard selected, using a blank note. Verify Back dismisses only when requested. **R354** Test held Delete while swapping, interrupted typing and a disconnected lower keyboard.
- [ ] **Volume rocker · Partial.** Check the themed animated indicator, changing volume, repeats, mute, haptic response and dismissal in Cartigan and other apps. Test calls, screen lock, game focus and denied overlay or button access. Verify stock behavior returns when disabled. Hold each volume direction for two seconds. Check that the last release stops immediately and the meter settles without a second step. **R353** Hold Volume Up and Down separately for two seconds at a moderate level. Confirm a single first step, continuing changes and an immediate stop on release. Repeat in another app only with the optional service enabled. **R354** Hold both directions separately in a game shelf dialog. Check delayed audio feedback, release and headset limits.
- [ ] **Boot and launch · Present.** Compare the built-in openings, Shuffle, Off, skip and reduced motion. Check paired-screen synchronization and return without replaying boot. Test the cartridge approaching the correct hinge, lining up, contacting the slot, seating and disappearing once. A failed or interrupted launch must release controls and avoid duplicate dispatch.
- [ ] **Music, sound effects and haptics · Software checks only.** Audition original theme music, folder cues, quick actions, keyboard, volume, boot and insertion. Check distinct, restrained feedback for movement, selection, cancellation and limits. Verify independent mute and intensity, track changes, loop seams, interruption, no background leakage into games and smooth return. Compare speaker and headphone output on the Thor. **R353** The two arrangements passed offline audio checks. Compare them on both speakers and headphones. **R354** Try Soundtrack, then B to cancel, A to choose and mute while browsing.
- [ ] **DSP · Partial.** Check Cartigan audio and compatible external player sessions separately on speakers, wired, USB, Bluetooth and HDMI. Test saved output mixes, bypass, competing effects, route changes, clipping and latency. Some players never expose a compatible session.
- [ ] **Sleep and lighting · Partial.** Test manual and timed lock, cancel, media pause, standby report, lid and power-button events, charging, battery drain and wake. Verify actual suspend separately. Check ring colors against the physical upper screen after swap, dim and resume. R318 samples visible Cartigan content and stops when a game takes over. Verify external-game lighting support separately and restore prior settings.

## 6. ROMs, SD storage and launch routes

- [ ] **File discovery · Present.** Scan nested folders, shared extensions, duplicate filenames, empty and unreadable folders, multilingual titles, multidisc sets and adjacent art. Preview missing items before replacing an index. Test interrupted scans, revoked access, rescans, previous-folder recovery and searching a large catalog. R318 uses one active ROM tree per profile.
- [ ] **SD data · Partial.** Test a backed-up profile on a real card, including settings, artwork, index, wallpaper, history, player choices and links. Verify move, reopen, A → B → A, full card, disconnect during a write, remount and restore. Identify local fallback clearly. Local edits do not merge automatically. Android permissions, service state, some caches, other apps and emulator saves remain separately managed.
- [ ] **Default players · Partial.** Exercise Settings → Games → Boot emulator before and after scanning. Test automatic, per-system, per-game, custom package and RetroArch core choices. For Azahar RF, Eden, RetroArch, Flycast, ARMSX1/2/3, DS players, other supported players and native Android recompilations, record package, version, activity, game format, controller, display, playable result and clean return. A successful intent proves dispatch alone. **R353** The browser tests covered default player selection and boot choices. Confirm actual game launches.
- [ ] **Peanuts Native · Prior discovery defect.** Reproduce both missing app and missing games. Check installed variants, absent builds, prepared `.nup` and `.nutshell` titles, Frontend export directory or parent, valid Home title IDs, duplicates, invalid links, removal, rescan and search. Launch into real gameplay with the intended build. Keep ordinary Switch files on their own player route.

## 7. Scraping, connected services and lounges

- [ ] **Settings → Games → Scrape · Empty library tested in the VM.** Check the new Unreadable covers list with removable storage and a protected custom image. With a populated library, verify all eight controls, live coverage, Missing covers, Entire library, By system, One game, local import and Library check. Test X for the relevant filter or search, L/R paging, confirmation, cancellation, retry and profile changes during pending writes. Preserve manual covers and edited titles. Confirm the number actually saved.
- [ ] **Accuracy and speed · Partial.** Compare known titles and intentional misses across systems, languages, editions, subtitles, disc variants, ports and ambiguous names. Measure cold and warm scans, requests, elapsed time, wrong matches and misses. R318 offers local matching, Steam US-English, optional SteamGridDB and a separate RetroAchievements system method with cached lists and eligible local cartridge matches. The latter supplies game icons. NeoAssets and ScreenScraper integration remain outside R318.
- [ ] **Services and privacy · Partial.** Use authorized test accounts for SteamGridDB, RetroAchievements progress and unlocks. Test denied keys, rate limits, session clearing, revocation, offline use and provider failures. Explain when names leave the device. Verify keys stay out of logs, HTML, SD profiles and exports. Steam search, Steam Link and a user-confirmed Discord share are limited integrations. Account sync and presence remain open.
- [ ] **Media and player lounges · Present in software.** Review the record player, playlist, playback controls, album artwork, player passport, avatar, friends, activity, journal, progress and sharing with controller and touch. Test external media interruptions, empty states, long labels, private data, local versus online behavior and TV privacy.

- [ ] **Other launchers · Review.** Keep the console-like first-run flow, live wallpaper, large smart folders and Quick placement consistent across all edits. Review references for new releases before major UI changes and document adopted interactions and measurable performance effects.

## 8. Release process and evidence

- [ ] **Ten core departments.** Keep UI, sound and haptics, performance, hardware, motion, emulators, connected services, themes and widgets, research and ideas, and QA in the feedback loop. Add independent code review, VM testing and supervision. Track findings, owners and corrections for leads and contributors. Reassign stalled work. Record actual reviews and unresolved concerns before incrementing.
- [ ] **Research and design review.** Compare relevant public behavior in Cocoon, iiSU, NeoStation, Tandem, ZNeko Launcher, ES-DE, slot. for Android, GammaOS Nano, WatermelonDS and Thor Wayfinder. Record the specific interaction, source and result in Cartigan. Evaluate original visuals, audio, readability and performance together. Avoid claims of exhaustive parity. R353 · Cocoon’s setup and settings informed the optional choices and Find. See REVIEW.md.
- [ ] **Performance and quality.** Review the diff for readability, duplicate work and unnecessary dependencies. Compare startup, memory, frame pacing, input latency, artwork decoding, scan responsiveness, background activity, heat and battery against the prior build on the same hardware. Test a large library, idle, Eco, gameplay and return. **R353** Browser tests verified less work for page turns and unchanged widgets. Hardware comparisons remain open.
- [ ] **Distribution.** Verify version increase, package, signer, ZIP integrity, alignment, manifest and asset agreement. Test both offline HTML previews, source rebuild and APK installation. Keep signing keys, private data and games out of exports. Confirm APK and ZIP download, extraction and installation on the Thor from ChatGPT and from a public release. Retain a usable prior build and document separate profiles when the signer or package changes. **R353** R353 is an isolated test package with its own signer and no public release.
- [ ] **Final alpha and trailer.** At the R1000 milestone, verify a frozen candidate and deliver `Cartigan-R1000-Trailer.mp4` with its APK. Show the original interface, music, live wallpapers, folders, cartridge insertion, companion, keyboard and TV mode. Label simulations, omit private data and check playback, audio sync and download. Review outstanding requests, known limitations and physical results before a separate beta decision.

## 9. Current release acceptance

- [ ] **Handheld display rates.** Record the supported mode list, requested rate, active rate and measured frame pacing for each panel. Check a stock Thor and, if available, a device already reporting a 120 Hz lower mode. Verify fallback on a slower panel, wake, swap, Eco and HDMI. A refresh request cannot guarantee 120 frames per second. **R353** The policy tests passed with simulated stock and 120 Hz lower displays. No on-device refresh claim.
- [ ] **Cartridge motion on the Thor.** With live scenery off and cartridge motion on, step through twelve games using both sticks, D-pad and touch. Check labels, case tilt, reflected light, manual rotation, launch and a full 18-second companion cycle. Check dim, wake, reduced motion and a stationary background.
- [ ] **Listening session.** Listen to Saltglass through the first reprise. Compare Harbor Lights and Bamboo Rain with the previous version at equal volume using speakers and headphones. Listen through two full loops, quick track changes, held navigation, an incoming audio interruption, game launch and return. Record clicks, clipping, dropouts and cues masked by music. **R353** The first 34 seconds of each track are in the listening sample. Audition the complete arrangements in the launcher.
- [ ] **Public release.** From a signed-out browser, verify the public GitHub page, open-source license, source archive, release tag, exact asset name and checksum. Download the signed APK on the Thor and compare it with the reviewed build. Confirm no key or user files appear in the repository or archives. **R353** R353 review has no public tag. R352 is the last verified public alpha.
- [ ] **Update verification.** Check package identity, a strictly higher version code, the expected SHA-256 digest and the same signing certificate as the installed build. Reject a different package or signing key, missing digest, rollback and incomplete download. The current installation must stay usable. **R353** The available local certificate differs from R352. The review build has its own package ID. **R354** Package and signer match Review R353, version code 375. R352 is on another channel. R355 restores the R352 Alpha package. GitHub Actions verified versions 373 to 376 and both update clients using a simulated feed. Check the signed candidate against the R352 certificate before distribution.
- [ ] **Live update on the Thor.** Try the automatic and manual paths with a real published release. Check offline behavior, no new version, interrupted download, permission refusal, cancel, retry and Android confirmation. Confirm the new version after relaunch and check the library, SD access and settings. Record the results before closing this check. **R353** Review has updates disabled. This test requires a release signed by the original publisher. **R354** Check a live upgrade only with a later build from the same signing channel.

## 10. Thor verification and future work

- [ ] **Manual and touch on the Thor.** Choose a PDF from game details. Open Quick → Game manual, swipe, double tap and pan. Check dimming and return, a new title, a different profile, removal and the original file.
- [ ] **Input during play.** Hold the volume rocker, reopen the keyboard, connect a controller and press AYN during a game. Check that the upper display keeps its game and the lower screen ignores old touches.
- [ ] **Game notes during play.** On the Thor, play a game on top and open Quick → Game notes below. Check touch typing, screen dimming and app relaunch. Verify the controller still reaches the game.
- [ ] **Black companion on the Thor.** Check black start, wake and return to black on a single-screen game. Test a dual-screen game, an Android app, a display swap and the AYN shortcut. Preserve both game displays.
- [ ] **Peanuts on the Thor.** Import prepared games and launch a known match. Check recent shortcuts, denied access, return to Cartigan and launch through the default emulator. Investigate supported access to the complete library.
- [ ] **Live artwork search.** Use a small library with missing covers. Change source order and test pause, foreground return, cancel and retry with real providers. Check for incorrect matches, duplicate downloads and exposed credentials.
- [ ] **Manuals and achievements.** Explore a local manual reader and an optional per-game achievements view for the lower screen. Check offline access, account isolation and return to play.
- [ ] **Game-specific hardware settings.** Investigate supported fan and refresh controls on the Thor. Show only available controls and verify previous settings return when a game closes.
- [ ] **PC shortcuts and companion widgets.** Explore optional PC keyboard controls and layouts combining several widgets on the lower display. Test disconnection and independent use of the browser touchpad.
- [ ] **Private social features.** Keep game history private by default. Before adding optional sharing, test consent, disconnect, deletion and offline play.

## Reference projects

**Showcase layout** · Compare the wide Continue tile, game grid and dock with the [iiSU](https://www.reddit.com/r/iiSU/comments/1yllzud/christmas_iisu/) and [Zakuroishi](https://www.reddit.com/r/EmulationOnAndroid/comments/1ypimy1/zakuroishi_a_3ds_emulator_for_android_built_on/) examples.

Use the 3DS and Wii U home menus to judge spacing and selection. See [REVIEW.md](REVIEW.md) for the project comparisons.

| Project | Design check |
| --- | --- |
| [Cocoon](https://github.com/KansoMirai/CocoonFE/releases) | Compare the full lower-screen layout, navigation, dock and Quick controls. |
| [iiSU](https://github.com/iisu-network/iiSU/releases) | Check controller focus after returning from a game or swapping displays. |
| [NeoStation](https://github.com/misobadev/neostation-frontend/releases) | Keep the library intact when storage disconnects. |
| [Tandem](https://github.com/ZahakJ/tandem) | Open a manual or note below without disturbing the game above. |
| [ZNeko Launcher](https://github.com/zneko-org/zneko-launcher) | Compare grid and physical views with both touch and controller input. |
| [ES-DE](https://es-de.org/) | Check how easily a player can find a game and its manual with a controller. |
| [slot. for Android](https://github.com/Baggio94/slot-for-android/releases) | Follow the selected cartridge from shelf to launch. |
| [GammaOS Nano](https://wiki.gammaos.net/theme-3ds) | Keep quick controls separate when changing the number of rows. |
| [WatermelonDS](https://github.com/SapphireRhodonite/WatermelonDS/releases) | Preview a layout change before saving the display assignment. |
| [Thor Wayfinder](https://github.com/Thor-Wayfinder/thor-wayfinder/releases) | Check where the controller sends input while the AYN panel is open. |

The Android port is independent of the [original slot.](https://slot-cfw.fyi/).

### Earlier design notes

- [Tandem](https://github.com/ZahakJ/tandem) inspired the focus on in-game notes, the companion’s black display option and artwork controls.

- [Cocoon](https://github.com/KansoMirai/CocoonFE/releases) informed the stable companion dock and in-game actions.
- [iiSU](https://github.com/iisu-network/iiSU/releases) informed the emphasis on artwork, clear controller focus and immediate transitions.
- [NeoStation](https://github.com/misobadev/neostation-frontend) informed the library, scraping and display review. The two projects use different matching implementations.

## Review record

This is an alpha build. No beta approval has been recorded. Keep physical device, accounts and real-ROM checks separate from simulated data. When an issue reappears, reopen the corresponding check and record the failing revision.


## Revision index

These are historical changes, research notes and milestones. Earlier behavior may have changed in later builds. R1, R3, R4, R6 and R7 lack separate notes. R2 records the project brief and R5 records research. R20.1 was an intermediate design pass.

| Revision | Change or available record |
| --- | --- |
| R366 | Cartridge contacts, revised folder reversals and 32 partial software checks. |
| R365 | Classic folder fronts, floating drawer tab and implementation plan for all acceptance tasks. |
| R364 | Saltglass, cartridge landing, private details and music controls. |
| R363 | Classic carries the selected color into the open folder. Review the four release checks together or show just the entries with notes. Alpha 0.0.5 starts a separate update channel. |
| R362 | Classic folders open first. Match the upper folder and analog rings to the selection, move down to the four shortcuts and check the phone controls. Showcase is available from the view controls. |
| R361 | Start the offline Tropic Rally demo in Showcase. Steer on the upper screen and try Quick on the lower screen. Return to the same game and check its tracked goals. |
| R360 | Try reversing a folder gesture, then open AYN → Display for a two-screen timing report. In the game preview, choose Quick → Achievements to explore offline sample goals. Try Showcase for a wide Continue tile and a centered dock. |
| R359 | Check spacing between Classic folders, Pearl covers and the shortcut row. Review upper titles, compact companion controls and ten design references. |
| R358 | Classic folders return with colorful shortcuts. Tap a page dot or use the shoulder buttons to turn pages. Try the expanded AYN controls and the updated in-game preview. |
| R357 | Pearl tiles and cyan selection debuted with a lower shortcut row. R358 superseded the Pearl folder design with Classic folders. |
| R356 | Offline game manuals, lower-screen gestures, safer controls and the same Alpha updater. |
| R355 | Alpha 0.0.4 candidate with game notes, OLED black, cartridge backs, Peanuts links and artwork controls. Includes the R354 browser and upper AYN strip. |
| R354 | Upper-only AYN controls, browser touchpad and typing, improved setup, music previews and separate Review updates. |
| R353 | Five Settings pages and Find, a shorter path through setup, two revised tracks, charging feedback and fixes for typing and held volume buttons. |
| R352 | Quick remembers the last control in each group. Older WebViews now show the icons, spacing and selected row.
| R351 | Keep keyboards open, add a left-side AYN menu, shorten page transitions and animate held volume changes. |
| R350 | Music · Harbor Lights and Bamboo Rain have new melodies and arrangements. Listen on the Thor to check the mix against navigation sounds. |
| R349 | GitHub updates · The updater checks public releases and inspects the downloaded APK before handing installation to Android for confirmation. The live release path still needs testing. |
| R348 | Both displays · Cartigan requests 120 Hz on each display that advertises support, including existing overclocked modes. The display report helps check the result. The native companion uses display timing for a slow 18-second turn with a gentle float and bank. |
| R347 | Lower grid · Only the selected cartridge lifts and tilts. Labels and buttons stay in place. Wallpaper motion and cartridge motion have separate settings. |
| R346 | Large cartridge · The selected case floats over a changing shadow. It leans toward the next game as the light travels across the cover. The touch target stays still. |
| R345 | One handheld mark · Two equal rounded frames replace the controls, heavy shadows and circular badge. The Android icon, header, menus and folders use one master. |
| R344 | Tightened the caption padding and adjusted text size on the two-row view. Checked the shipped scripts in Chromium 74. Very narrow cells can still truncate long names. |
| R343 | Distinguish observed load failures from missing records. Open affected games from Library check and preserve user art. Tested failed load, recovery, stale events and protected scraping scopes. |
| R342 | Release the stale hold and ignore its late touch-up. Cancel contact feedback on resize or reduced motion. Verified the native lifecycle and browser timing. |
| R341 | Share the printed strip and category shapes, use short system IDs on the case, retain the original subtitle and draw a landscape while artwork is missing. Checked 59 platforms at six sizes. |
| R340 | Tint the actual launcher drawable for the current palette and use the bundled rounded type. Rechecked field handling, focus, privacy and Quick routing. Updated the Quick test double for the battery receiver. |
| R339 | Place the grip and logo on the back surface only. Inspected the front, edges and rear. |
| R338 | Time the opening contact to 280 ms and closing to 211 ms. Soften held navigation and discard late pulses. Checked synthetic audio, rapid reversals and mute. |
| R337 | Keep the artwork facing forward through the fold, start at the touched position and return the full standard page to a single pocket. Tested immediate reversals, held gestures and interrupts. |
| R336 | Suspend hidden work and update on return. Preserve elapsed play time, ordinary dimming and pixel shifting. |
| R335 | Reserved two lines for game names, aligned corner controls and adjusted dock selection. Tested small and full-size layouts. |
| R334 | Replaced the spin with an 18-second tilt, limited to about 13.5 degrees each way. Verified normal and slower rates, pause and reduced motion. |
| R333 | Share the category emblems, artwork order and two-letter initials. Checked Cover, Fan and Off. Repeated identical snapshots made no DOM changes. |
| R332 | Give compact solo captions the full available width and adjust spacing on narrower screens. |
| R331 | Add an optional idle clock and safe wake behavior. |
| R330 | Add battery transitions, distinguish missing covers and give empty libraries an import shortcut. |
| R329 | The in-game lower screen needed status and navigation. Add Apps, Now playing, Quick, swipes and a wake guard. |
| R328 | Remove the distracting tray lip. Improve focused cartridges and reduce compositing on virtual graphics. |
| R327 | Changing themes required extra steps. Make Change theme save immediately and preserve existing named choices. |
| R326 | The lower grid showed too few folders. Fit three rows of four and redraw the pockets, tabs, labels and counts. |
| R325 | Solo, shelf and TV cartridges had different edges. Share the model and restore older folder animation. |
| R324 | The default ribbon lacked Browser and a slow first draw could hand off too early. Reassign the default slot and bound the wait. |
| R323 | Individual asset loads delayed the initial frame. Bundle staged CSS and JS, preserving script order. |
| R322 | Header and folder emblems had drifted apart. Use one handheld master for interface marks and launcher assets. |
| R321 | Flat edges appeared during rotation. Add fourteen perimeter faces, a rear plate, rails, screws, contacts and drag. |
| R320 | Older WebViews ignored key layout rules. Add compact sizing and compatible boot timing. |
| R319 | R318 failed to parse on Android 10. Translate preview scripts, add runtime fallbacks and guard stalled profile reads. |
| R318 | Leave the upper screen alone when nothing changed |
| R317 | Prevent a gain jump during rapid changes between menu tracks |
| R316 | Select missing artwork within one system using X or the touch toggle |
| R315 | Supply the Steam catalog region so known games return search results |
| R314 | Stop retrying denied SteamGridDB credentials while keeping other sources available |
| R313 | Repaint changed cover URLs without rebuilding unrelated smart folders |
| R312 | Fit the eight scrape controls on the lower screen with a two-column D-pad layout |
| R311 | Update Library check as images land without changing the selected control |
| R310 | Keep plus editions and distinct scripts separate in local artwork imports |
| R309 | Recover new Steam cover paths after an image miss |
| R308 | Choose sharp cartridge art before downloading a single grid |
| R307 | Preserve the game filter, selection and position on resume |
| R306 | Discard late artwork and metadata from a previously selected profile |
| R305 | Skip blank cover addresses and reuse the storage key in each index pass |
| R304 | Find only missing covers without changing game details or existing artwork |
| R303 | Find neighboring covers with multilingual ROM suffixes |
| R302 | Recognize locale and script tags while protecting editions |
| R301 | Match sorted main titles with subtitles without moving subtitle articles |
| R300 | Show controls that work in each edition and verify the matched release |
| R299 | Check the setup journey and TV controls in one reproducible test |
| R298 | Refresh the launch summary after a late library response |
| R297 | Build a separately identified Android preview |
| R296 | Reveal both displays and controls on short portrait phones |
| R295 | Light the visible TV remote on keyboard input |
| R294 | Give the TV prompts their own space in Focus view |
| R293 | Fit the extra native launch action on compact displays |
| R292 | Reflect Android Home changes without moving the controller |
| R291 | Confirm theme and library at launch and restore emulator focus |
| R290 | Keep the intended library action after picker and scan callbacks |
| R289 | Report title, system and cover counts during setup |
| R288 | Show the folder hierarchy and paired artwork by example |
| R287 | Keep the handheld emblem inside the welcome landscape |
| R286 | Let Back undo a theme trial and recover custom colors |
| R285 | Browse across page edges and support both shoulders |
| R284 | Match the D-pad to the row of theme cards |
| R283 | Render live theme art and the active selection side by side |
| R282 | Offer the full theme collection in pages of three |
| R281 | Connect the upper display to each setup step |
| R280 | Give the paired preview a one-tap Tour entry |
| R279 | Show the four controller cues beside the first action |
| R278 | Illustrate the welcome screen with a coastal scene |
| R277 | Give all four setup screens one consistent frame |
| R276 | Retire obsolete artwork fallback timers on selection changes |
| R275 | Share pending cover decodes across fast folder changes |
| R274 | Share search text between smart shelves and rule folders |
| R273 | Match multiple folder rules in one library pass |
| R272 | Skip rebuilding the shortcut ribbon while browsing one page |
| R271 | Avoid redundant Settings tab updates |
| R270 | Change at most two selection classes on a menu move |
| R269 | Use the full lower screen for compact Settings |
| R268 | Reduce competing borders in Settings and nested menus |
| R267 | Name menus and keyboard dialogs for screen readers |
| R266 | Unify the selected cartridge, title and favorite badge |
| R265 | Lighten the open game folder and strengthen its title rail |
| R264 | Make the four quick actions read as separate keys |
| R263 | Make folder totals and the selected name easier to scan |
| R262 | Separate the cover fan from the molded pocket |
| R261 | Open up the gaps between the lower Home folders |
| R260 | Match the native companion type to the library |
| R259 | Carry one horizon across both startup screens |
| R258 | Give the dual-screen mark a recognizable controller face |
| R257 | Finish the reverse of the in-game cartridge |
| R256 | Refine the in-game cartridge face |
| R255 | Match the companion spine on Android and in the preview |
| R254 | Keep the companion side flush through its turn |
| R253 | Seat the rear contact strip inside its housing |
| R252 | Align the pocket lip, rear embossing and grooves |
| R251 | Print the backs of the folder inserts |
| R250 | Give the cartridge a molded spine and recessed underside |
| R249 | Round the 3D cartridge shell at all four corners |
| R248 | Release all fading audio when the launcher pauses |
| R247 | Reverse a crossfade without restarting either song |
| R246 | Let the quieter track fade for 35 ms during fast changes |
| R245 | Balance two songs through the midpoint of a change |
| R244 | Hold the current gain when music fades are interrupted |
| R243 | Separate TV zoom from handheld Focus view |
| R242 | Turn space under the landscape TV into a touch remote |
| R241 | Fit the dock and controls into short landscape screens |
| R240 | Give phone-sized TVs a full landscape layout |
| R239 | Keep the docked display at 16:9 on portrait hosts |
| R238 | Keep unfinished artwork in the report when the service identifies a game but cannot supply its icon. |
| R237 | Stop active scrape work and reject late cancellation from an earlier search. |
| R236 | Read a persistent Scrape report with the method, totals, queued files and errors. |
| R235 | Import covers beyond the old 20,000-game UI limit using original names. |
| R234 | Keep the screen responsive while preparing a large selection. |
| R233 | Inspect titles that would be cut off after two lines. |
| R232 | Choose local system matching with your RetroAchievements account. |
| R231 | Reuse one title search for different copies on the same platform. |
| R230 | Page through a filtered list without redoing the whole search. Identify same-name copies before continuing. |
| R229 | Resolve local artwork collisions across the whole submitted list. |
| R228 | Start a scrape from Settings. Choose a library, a system or one game, and see cover coverage. |
| R227 | Clean region, language, revision and disc suffixes before online title searches. |
| R226 | Find nearby cover files even if one filename omits a standard region tag. |
| R225 | Keep the real folder identity separate from the Game Library heading. |
| R224 | Prevent old menu events from changing another profile's settings. |
| R223 | Recheck the installed app when applying an emulator choice or launching once. |
| R222 | Adapt long names to the narrower display. |
| R221 | Keep the focused tile identifiable in Art only and give TV captions room. |
| R220 | Slide in the heading and count with the new folder. |
| R219 | Choose the folder heading in Home style. |
| R218 | Match the new folder heading on single screens and TV. |
| R217 | Prefer the actual default launcher label for an app with multiple icons. |
| R216 | Filter suspended, disabled, private and permission-restricted launchers consistently. |
| R215 | Page through Open apps with L and R. |
| R214 | Tie elapsed play estimates to the active session. |
| R213 | Search Other installed app by label or package. |
| R212 | Show imported Peanuts links in Native Home, including profiles without ROMs. |
| R211 | Press Start or hold a file in Native Home to choose an installed player once. |
| R210 | Replace the stacked title and decorative lines with Game Library and a cartridge count. |
| R209 | Keep delayed Android package discovery replies out of a new picker. |
| R208 | Return to a filtered Android drawer and use B to clear before closing. |
| R207 | Restore the selected layout if the lower display disappears or rejects an app. |
| R206 | Choose a core when entering a custom RetroArch package. |
| R205 | Try another emulator for one launch from game details. |
| R204 | Open apps moves focus to Search if the selected app disappears while away. |
| R203 | Prevent a late focus change from adding a failed launch to Recent or play time. |
| R202 | Require the same game system at both ends of a held Home touch. |
| R201 | Resume native motion after closing Console controls and adapt an existing panel to display changes. |
| R200 | Native Home now animates its mint backdrop independently of WebView. |
| R199 | Suppress Peanuts replacement suggestions from incomplete exports. |
| R198 | Preview search counts without building full result lists on each keystroke. |
| R197 | Moonlit Glass adds a starry blue scene and lavender dock. |
| R196 | Pressing Back during Glide reverses the folder from its current pose. |
| R195 | Native Home and recovery use annotated action buttons and an adaptive two-column layout. |
| R194 | Dock focus follows the selected game across rescans. |
| R193 | Apply lighting, volume, keyboard and music settings after a successful profile load. |
| R192 | Hold the current place separately in each Browse games collection. |
| R191 | Repair Peanuts links pointing to a missing installation. |
| R190 | Pocket Glass adds a bright mint live scene, raised handheld and cartridge figures, and a matching dock. |
| R189 | Give the focused window priority over volume keys. |
| R188 | A local Home page that never reports ready now leads to recovery. |
| R187 | Choose Previous ROM folder in Profile storage after a successful source change. |
| R186 | Press Y or tap the heading in Browse games to see collections and counts. |
| R185 | Search by words in any order in native games and Android apps. |
| R184 | The separate Android keyboard leaves space for Android navigation when typing in other apps. |
| R183 | The built-in keyboard and game list reserve room for Android’s bars and display cutouts. |
| R182 | Windbell Bay joins the Music room with its own illustrated sleeve. |
| R181 | Lower artwork now supports 3%, 5% and 8% idle levels as well as the prior choices. |
| R180 | Each native confirmation owns its A and B presses. |
| R179 | Native Home and recovery give up Cartigan’s lower presentation and TV mirror. |
| R178 | The scanner verifies the live folder again before committing a new index. |
| R177 | Both startup menus identify when a full launch would enter recovery. |
| R176 | Peanuts refresh keeps the same selected identity. Shoulder paging skips panels without grids. |
| R175 | Startup mode offers a native choice before full library startup. |
| R174 | Rotation speed has 50%, 75% and 100% options. |
| R173 | Scan review names up to five missing games and shows the additional count. |
| R172 | System defaults for companion artwork, motion, dim and fade work alongside individual game and Android app choices. |
| R171 | The themed rocker works inside native controls, games, search and confirmation. |
| R170 | Wallpaper playback has three speeds and independent icon counts by display. |
| R169 | Wide keypad separators preserve the row from which you entered. |
| R168 | Quick shows the selected row on an animated handheld. The upper shortcuts now participate in directional focus. |
| R167 | Imported Peanuts links have their own optional Home folder, separate from scanned .nup files. |
| R166 | Browse games waits for an attached window before reading a card. |
| R165 | Replacing a scan now requires review if any prior game disappears. |
| R164 | Numeric fields use a large keypad. Phone, date and signed decimal fields get relevant extra keys. |
| R163 | TV / HDMI gets an independent audio profile. HDMI, ARC and eARC start bypassed. |
| R162 | Browse games opens the saved game shelf directly. |
| R161 | A game launch and estimated playtime remain tied to their original profile. |
| R160 | Use on-device profile opens the existing local library and keeps the SD copy untouched. |
| R159 | Tapping a menu row no longer scrolls its heading under the pointer during activation. |
| R158 | Profile storage shows on-device, selected-folder or temporary fallback status and read-only snapshots. |
| R157 | Folder, ROM and wallpaper pickers are bound to the opening profile. |
| R156 | SteamGridDB choices compare existing art with the proposed cover or wallpaper. |
| R155 | Display report leads with startup choice and Dual Setup offers a Native Home walkthrough. |
| R154 | Library check updates live and compares same-name entries by folder and filename with L/R. |
| R153 | A transient profile identity follows Android bridge commands and delayed ROM lists. |
| R152 | Native Home restores the last themed volume meter without starting WebView. |
| R151 | Both sticks, hat and D-pad navigate native Browse games with page jumps and header focus. |
| R150 | Artwork writes reuse cursor buffers while checking every file and directory identity. |
| R149 | Check choice evaluates an unsaved Boot emulator draft. |
| R148 | Each game or Android app can override the dim and fade times independently. |
| R147 | Native Browse games uses cartridge plates, wrapping rows, controller hints and keyboard search. |
| R146 | The opt-in AYN shortcut opens Console controls on the focused, unlocked primary Native Home display. |
| R145 | A partially copied SD profile is checked before further copying. |
| R144 | Six action categories have independent vibration lengths. |
| R143 | Startup succeeds only when JavaScript applies the profile and rebuilds the grid. |
| R142 | The local cover picker compares both images with Cancel focused. |
| R141 | Opal Tide pairs a bright jade dock with animated sails, pearls and a compass. |
| R140 | Firefly Hill adds a 144-second original score and matching sleeve. |
| R139 | Peanuts Native can combine direct exports with a Frontend subfolder and browse prepared games. |
| R138 | Progress on the upper screen shows played titles by folder or the selected game's status. Launch count works inside folders. |
| R137 | A matching receiving slot lights up when a cartridge passes through the hinge. |
| R136 | Optional Fade to black covers the companion after 1, 3, 5 or 15 minutes of dimming. |
| R135 | Console controls uses a responsive native grid, illustrated controls and A/B hints. |
| R134 | The native app drawer accepts D-pad, hat and either stick. |
| R133 | Native Home can skip WebView at cold start. Open full library once retains the saved choice. |
| R132 | Game details follow the correct game through a rescan. |
| R131 | Separate startup deadlines for profile and display, two-stick recovery, interruption handling for music and pulses, and stricter SD provider checks. |
| R130 | Copy a saved dock style to another theme, preview it and apply or cancel. Restore shortcuts and shared styles separately. The full reset starts on Keep current settings. |
| R129 | A RetroAchievements-only sign-in leaves artwork setup available. Replaced or cleared key dialogs cannot restore a stale credential. |
| R128 | Spotlight fits longer titles across two lines, separates lettering from bright posters and distinguishes Android apps from games. |
| R127 | Browse the scanned ROM directory tree, search within a branch or jump from a title to its neighbors. Selecting a result highlights its cartridge. |
| R126 | Select Accents, Artwork, Edges or Scene for top-screen ring colors. Preview works while lighting is off. |
| R125 | Bass focus, Game detail, Soft highs and Arcade join the output profiles. Compare mixes auditions the choice in Cartigan before you save. |
| R124 | Start follows the current editor action. Press L3 or R3 or hold the cursor arrows for adjacent fields when the editor supports navigation. |
| R123 | The drawer rejects split gestures and out-and-back movement. Icon arrival no longer asks the grid to lay itself out again. |
| R122 | SteamGridDB and RetroAchievements ask only for fields needed for the task. Invalid entries stay in place with an explanation. |
| R121 | The optional standby report keeps six recent intervals in memory with battery readings and an estimated suspend duration. |
| R120 | Pick Rail, Keys or Round. Share a dock look across themes or save a different look for one theme. TV legends follow the choice. |
| R119 | Glide opens with the selected cartridge, even on dense grids and without artwork. The artwork moves while the touch targets stay in place. |
| R118 | Choose a companion face per game or app, or keep one cover still. This does not change which titles use both displays. |
| R117 | Peanuts can recognize an immediate Frontend subfolder. Check setup separates absent builds from unreadable, duplicate and missing exports. |
| R116 | Seafoam Steps adds a 64-bar, 160-second original score with a matching illustrated sleeve. Existing track choices retain their names. |
| R115 | The upper display groups clock and battery, centers the optional badge and shields opaque text from bright moving scenery. |
| R114 | Holding A through a change of game, or touching a cartridge while another controller moves, cannot transfer that activation to the new item. |
| R113 | The app drawer accepts a tap only on a presented tile in a focused window. Rebinding, cancellation and stale input cancel it. |
| R112 | Display report and preview |
| R111 | Offline search |
| R110 | Native controls |
| R109 | Scoped interrupted-start protection to the installed build and handled legacy startup flags. |
| R108 | Replaced brief LED sampling with continuous upper-window updates. |
| R107 | Added Quick → System controls, device timer, lock confirmation, optional pause on screen off, and last standby duration and battery change. |
| R106 | Added five-band sound profiles per output and Android per-session EQ. |
| R105 | Added the optional themed volume overlay and media adjustment in other apps. |
| R104 | Fixed clipped keyboard rows and fallback input when an editor loses focus. |
| R103 | Shifted the artwork, labels and clock behind a stationary dim layer. |
| R102 | Extended single-screen play to Android apps. |
| R101 | Corrected wallpaper selectors that left icons static after their entrance. |
| R100 | Added live scenery on both screens, a three-dimensional spinning cartridge with distinct back contacts, and a five-second default idle timeout. |
| R99 | Added logical focus for Home shortcuts and pins. |
| R98 | Added live library result counts, a search ribbon option and Quick search via L3. |
| R97 | Shared four keycap styles between launcher and optional Android keyboard. |
| R96 | Guarded upper Quick transitions with renderer and Android frame confirmation. |
| R95 | Added a piano-only arrangement. |
| R94 | Added an original coastal scene and safe artwork fallback. |
| R93 | Paged and filtered linked games. |
| R92 | Built a compact hexadecimal keypad for Peanuts IDs. |
| R91 | Added a separate Frontend folder importer. |
| R90 | Added a full-bleed Spotlight background with distinct title, timer and control areas. |
| R89 | Increased the size and separation of lower folders, labels and selection markers. |
| R88 | Added Home title links using a 16-digit hexadecimal ID and a selected player. |
| R87 | Expanded Android package queries and launch activity checks for Peanuts Native builds. |
| R86 | Added the original 64-bar Bamboo Rain score and Mint Waves automatic selection. |
| R85 | Added keyboard setup and a practice field. |
| R84 | Added an optional Android keyboard service, including Greek, English and symbols, with a controller layout. |
| R83 | Added spacebar cursor dragging and held backspace. |
| R82 | Rebuilt the Quick header, compact console controls and short top-screen transition. |
| R81 | Kept SD profile grants separate from library scan permissions. |
| R80 | Added Gallery and Cartridge modes and a standalone Dual in-game simulator. |
| R79 | Added touch controls for artwork, dimming and hiding the in-game panel. |
| R78 | Rendered an independent lower cartridge, time and cover while a single-screen game runs. |
| R77 | Guarded the credential editor against missed key releases. |
| R76 | Tightened file and emulator matching to exclude unrelated archives and invalid launcher associations. |
| R75 | Added opt-in AYN filtering on the internal button signal. |
| R74 | Added an optional themed volume meter for foreground volume presses. |
| R73 | Refined menu rows, prompts and A/B indicators across console sheets. |
| R72 | Improved launcher keyboard keycaps and text contrast at small sizes. |
| R71 | Shared console dialog styling across Cartigan’s Android surfaces, including recovery and services. |
| R70 | Moved service credentials into a native session form. |
| R69 | Recognized prepared Peanuts Native files separately from Switch files. |
| R68 | Added default player selection before a scan and from a system folder. |
| R67 | Shared theme colors and materials between Home shortcuts and the TV guide. |
| R66 | Removed the heavy upper text stroke that could wash out fills on older WebViews. |
| R65 | A damaged local profile or index opens read-only while the healthy half remains usable. |
| R64 | Emulator defaults → Launcher check separates missing or invalid routes from settings that require device verification. |
| R63 | Artwork callbacks share a 350 ms window. |
| R62 | Home and open folders can use different readouts. |
| R61 | The artwork screen can show a compact readout for position, library size, favorites, music or estimated play time. |
| R60 | First click seats a cartridge and lights both screens. |
| R59 | Sea glass assembles the screen mark with the existing boot chime. |
| R58 | Music room gains a 5–90 minute sleep timer with a 15-second fade. |
| R57 | Action sounds has separate sounds for six kinds of input. |
| R56 | A ROM scan checks the new index before switching directories. |
| R55 | SD snapshots verify the written bytes. |
| R54 | Recent, Favorites, Pinned and Play later share a search field and separate lists. |
| R53 | Quick → Recent lets you move through last-played titles and launch from the existing Quick panel. |
| R52 | Folder display previews the selected folder as you change its finish, artwork, names and counts. |
| R51 | Frost adds a pale front with a colored rim and tinted stamp. |
| R50 | Lift Favorites by its cover. Pull the tab down to fold it back. |
| R49 | Use Home, AYN and Dock TV in the paired HTML. Reviewed the grouped simulator buttons, focus order and active indicator. |
| R48 | Change pages in a full folder, then try a library over five pages. Checked the game-page dots, the longer range control, its live label, the final partial page and controller input after scrubbing. |
| R47 | Tap the folder tab or drag it down. A short pull returns the panel to its resting position. |
| R46 | Move repeatedly across a single page. Reviewed the update of the existing selection and the fallback for page changes or rescans. |
| R45 | Tap a page dot under the folder grid. The selected position is reused when available. |
| R44 | Launch a sample title, swap screens and repeat. Reviewed the approach to the hinge, seating motion, reflection and visibility of the final cartridge in both directions. |
| R43 | Open Quick → Folders, preview a different folder and cancel. Checked that B leaves the active selection intact. |
| R42 | Listen to Mint Sunrise and Dewdrop Lane in Music room. Checked the artwork, 64-bar sequences and loop boundaries. |
| R41 | Pin a title and switch the TV controller guide on and off. Reviewed the context labels on Home and inside a folder, overscan margins and pinned items. |
| R40 | Open a folder with a custom color. Checked the inherited icon, count and raised tab, including light tints and the fallback style for older rendering engines. |
| R39 | Press Up from the first row, move along the dock, then press Down. Checked the return to the same grid position on both pages. |
| R38 | Open Quick and switch between its pages. Checked the smaller controls, focus on the active page and feedback when toggling a setting. |
| R37 | Open and close a folder with Glide enabled. Opening and folding have distinct sounds. |
| R36 | Browse left and right, then change the order of the folders. Reviewed the upper screen's directional movement and caption change. |
| R35 | Use Dock TV with a folder of three or more games. Checked the expanded artwork and cover arrangement in the widescreen layout and the return to handheld sizing. |
| R34 | Change Home ribbon → Ribbon style, then cancel. Checked the live tint, spacing and scale preview, saved preferences and recovery from invalid settings. |
| R33 | Open a folder away from the middle of the screen. The selected pocket starts at the touched position. |
| R32 | Open any of the four shortcuts above the folders. Replaced the separate tiles with a shared translucent dock. |
| R31 | Tap Search at the very edge of the lower display. Separated icon size from the hit area. |
| R30 | Open All games and press Back halfway through the animation. Try 1–4 on Home and remap them in Home ribbon. |
| R29 | Press H, then Y. Browse the featured games with Q and E. |
| R28 | Press S, switch groups with Q or E, then press X for Console hub. |
| R27 | Press Y on a game, save it for later, then reorder the Play later queue. |
| R26 | Press Y on a folder, choose Folder music, then enter and leave it. |
| R25 | Save a named layout and restore it after changing the grid or pins. |
| R24 | Use Library check to find missing artwork, potential duplicates and unavailable favorites or recent games. |
| R23 | Open Play picker under My library. Draw again or choose a filter. |
| R22 | Select a folder, press Y and choose Folder studio. Change its tint and front cover. |
| R21 | Drag the folder on the upper display. Open Quick with M. |
| R20.1 | Handheld and Home refinements |
| R20 | Console hub |
| R19 | Display studio |
| R18 | Play journal |
| R17 | Theme workshop |
| R16 | Music room |
| R15 | Controller lab |
| R14 | Game desk |
| R13 | Smart shelves |
| R12 | Game finder |
| R11 | Home style |
| R10 | Media and player lounges, white wallpaper with mint waves and floating shapes. |
| R9 | Controller layout, Quick, panel swap and simulated docking review. |
| R8 | Cartigan identity, Android VM lab and TV controls. |
| R7 | No individual release note is available in the archive. |
| R6 | No individual release note is available in the archive. |
| R5 | Research notes on frontend conventions, library safety and controller navigation. |
| R4 | No individual release note is available in the archive. |
| R3 | No individual release note is available in the archive. |
| R2 | Initial brief for a dual-screen Android launcher, hardware controls, smart folders and a separate TV layout. |
| R1 | No individual release note is available in the archive. |
