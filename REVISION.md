# R370 · December 21, 2026

The R370 web preview and signed development APK are paired. R366 remains the previous tagged release. Compare revisions offers separate playable builds from R366 through R370. Read the release checklist before distributing an Android update.

- Refined the lower screen, added per-folder library views, restored first-press Swap during startup and fixed controller routing in Console controls.
- Added synchronized glass and theme controls, limited Cocoon theme import and local menu music. Updated the profiler and preserved both display contexts during volume changes.
- Added read-only local ES-DE and multi-disc metadata handling, optional local RomM and S3 catalogs and initial Android 8 compatibility work.
- Added emulator runs and independent browser tests. Device and live account gates remain open.

# R369 · Private checkpoint · December 21, 2026

- Added layered motion for the three wallpapers, a shared phase across displays, particle density controls and a compatibility fallback. The wallpaper chooser exposes motion and speed directly.
- Raised the selected folder inserts, kept the focus frame clear of the artwork and moved first-row game captions away from the top edge. Updated modal entrances and retained immediate keyboard display.
- Added a switch prompt following a successful handoff. A canceled request leaves the previous title recorded. Android asks the user to quit in the emulator or continue. The launcher cannot confirm external process termination.
- Updated all 63 acceptance rows with a next check. Earlier checked items remain historical. The checklist preserves notes and exports revision 369.
- Passed 75 targeted scripts and unsigned package checks. Physical testing, live service validation and signed distribution remain outstanding.

# R368 · Private checkpoint · December 21, 2026

- Shared screen styles and scene publishing. Music volume retains its parent route. Gallery selection drives the preview display and Back dismisses the preview.
- Automatic lower grid sizing for common collection counts. One Quick controls path, a four-step guide, direct avatar and RetroAchievements shortcuts, and a wider Paste key.
- Three vector backdrops and separate Switch, DS, 3DS, GBA and optical disc presentations. Select shows game information and available local images.
- Hinge startup animation, charge pulse, updated launch handoff and lower companion motion in the preview.
- Low Tide, Paper Kite and Night Ferry with elapsed time, duration and seeking. Updated cues and browser navigation.
- Physical installation, live integrations and the rest of the release checks remain open.

# Cartigan 0.0.8 Alpha · R366

Cartigan 0.0.8 Alpha (R366) updates 0.0.7 in place. Both builds use dev.thor.cartigan and the same signing certificate. The new version code is 387.

The rotating cartridge now has twelve individual contacts and a ribbed grip. The folder gains a recessed face and a moving highlight. Reversing a folder preserves its shape when the game grid differs from Home. Flicks brake before returning, count changes settle the caption and the companion shadow follows the floating case. Music and profile views gain a spindle, rotating edge reflections and a raised medal lens.

Our [software results](VERIFICATION.md) map 41 host tests to 32 acceptance items. The checklist has 90 prior checks and 63 open tasks. The Cocoon-inspired redesign remains open. Rapid navigation can stutter when first opening a folder in the browser preview. The APK has not been installed on a physical Thor.

# Cartigan 0.0.7 Alpha · R365

Classic keeps its four corner actions and separate shortcut dock. Solid folders have larger symbols, inset counters and a distinct 3DS silhouette. In the default 4 × 3 Pearl grid the floating tab repeats the folder name. Tap it or drag down to close.

[Implementation plan](IMPLEMENTATION.md) covers all 62 open acceptance items. Open **Test R365** in [the checklist](checklist.html) to review the grid, grouping, transitions, shortcuts and physical controls. Expand **Implementation & checks** for the source file, procedure and evidence to record. Earlier backup IDs are preserved.

This build uses dev.thor.cartigan, code 386. Physical installation, input, display and audio still need a Thor.

# Cartigan 0.0.6 Alpha · R364

Classic remains the default. The folder has molded grip marks, darker counters and a revised landing synced to its sound. Details shows local cover art, hides private history and labels the cartridge return action. The Music room adds Saltglass, a two-part 6/8 score with a sailboat sleeve. Page, favorite and launch sounds have softer envelopes. Held navigation gets quieter while retaining tactile feedback. The standalone desktop preview adds a Music room shortcut and a remaining character count for session notes.

Tested on the host with Chromium, Firefox and Android build tools. The signed package uses dev.thor.cartigan, version code 385 and the 0.0.5 certificate. Physical Thor audio, input, display behavior and installation remain open.

# Cartigan 0.0.5 Alpha · R363

Classic opens first. The drawer follows the folder tint and includes a visible close indicator. The release checklist groups distribution checks and filters saved notes. The companion hides the active notepad on idle and retains the text through wake.

Install Cartigan alongside Alpha 0.0.3. Each app keeps its own settings. Future updates use the 0.0.5 signing certificate. Testing on a physical Thor remains open.

- Attach an offline PDF to a game or app from its details. Read it on the lower screen during play. Swipe to turn a fitted page. Double tap to zoom and drag to pan. A damaged page can be skipped without losing the last readable bookmark. Verify that cancellation preserves the previous manual and switching profiles isolates bookmarks and files.
- Check the keyboard during controller connection and lower-display loss. Hold the volume rocker while Android audio feedback is delayed.
- Verify upper-only AYN behavior after a lost button release and after returning to the launcher. Check dock labels, page wrapping and reduced motion.
- Verify both apps coexist on the Thor before testing future updates.

## Controls

- Returning from a temporary loss of focus leaves Software updates usable. Cartigan refreshes the controls without retrying any download or install.
- The AYN button ignores delayed presses and recovers when a previous release event goes missing.
- While Quick opens on the upper display, directional presses move the selection once the panel appears. Pressing A early can no longer launch the app behind it.
- Settings remembers the selected row in each tab even if the lower screen lacks focus.
- The keyboard keeps its keys visible through repeated editor restarts. Held volume presses tolerate late audio feedback and ignore stale events from an earlier press.

## Cartigan 0.0.4 Alpha · Browser controls and game notes

AYN Thor · Cartigan Alpha R355 · Android 10 or later · December 20, 2026

**Keep Alpha 0.0.3 installed.** This candidate restores the Alpha package and update channel. The release build must pass the R352 signing check before distribution. Cartigan Test and Review are separate installations with their own data.

## Updates and saved notes

- **Settings → System → Software updates** shows the installed build, the most recent Alpha found on GitHub and the time of the last successful check. Test and Review downloads stay separate.
- **Check now** lists a compatible version without starting a transfer. Use **Download update** to verify it. If Android cancels the installation, retry or remove the download. You can still enable automatic daily downloads.
- A Switch title launched through a Peanuts shortcut or a linked file keeps the Switch title’s notebook.

## While playing

- **Game notes** are available through Quick on the lower screen when a game uses the upper screen. Use the touch keyboard to add a note and tick it off when done. Each game and profile gets up to 32 entries. Android saves the notes in private app storage. Clearing app data or uninstalling Cartigan deletes them. An SD profile backup does not include them.
- **Start in OLED black** is in Companion style. Use it when you want a black lower display during a game. Tap to wake it. The screen remains powered.
- **Turn cartridge** appears in game details on paired displays. Press X or tap the action to inspect the reverse. Repeat to see the label.

## Library and artwork

- **Peanuts Native** supports matching a Switch base game to an existing Peanuts entry. Open **Settings → Games → Peanuts Native → Import Frontend folder** for prepared links. Open the Switch game’s details and choose Peanuts Native. For an untagged game, pair it with a known 16-character base title ID. A one-time launch preserves the default Switch emulator. Shortcut access depends on Android and the installed build. A matching filename cannot establish whether the game is ready to play.
- **Scrape** is under Settings → Games. Open **Sources & keys**, tap a provider or press A to move it to the top, or use L/R to change its position. Use **Browse library** during a search and return to Scrape to pause, resume or cancel.

## Browser, AYN and controls

- **Browser** uses the upper screen for HTTPS pages. Move one finger on the lower screen, tap to click and scroll with two. Choose **Address** to type. To enter text on a page, tap its field and open the lower keyboard. The companion controls the built-in browser. A single display or TV uses your regular browser.
- Website data may persist in a separate WebView profile. Submitted search terms go to DuckDuckGo. Use your regular browser for downloads, uploads and permission-dependent sites.
- **AYN** opens a small upper strip for Wi-Fi, Bluetooth and sound when Cartigan owns that display. AYN or B closes it. The physical shortcut requires compatible firmware and the optional AYN service. The on-screen Quick panel remains available separately.
- **Keyboard and volume** changes include retrying a failed lower keyboard window, stopping held deletion on focus loss and waiting for volume changes to register before repeating.
- **Setup and Settings** include scan retry, missing-cover search, a setup summary, live Find results and soundtrack previews. With music enabled, pause on a track to hear it. B cancels and A applies it.

See the [checklist](checklist.html) for open tests. The offline demo cannot verify Android behavior, real services, hardware controls or display performance.
