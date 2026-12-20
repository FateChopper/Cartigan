# Cartigan 0.0.4 Alpha · Browser controls and game notes

AYN Thor · Cartigan Test R355 · Android 10 or later · December 20, 2026

This combined test build was reconstructed from R354. **Keep your existing Cartigan app installed.** Cartigan Test uses separate private storage and has automatic updates disabled. The original signing keys were unavailable. For SD testing, choose a separate profile folder.

## While playing

- **Game notes** are available through Quick on the lower screen when a game uses the upper screen. Use the touch keyboard to add a note and tick it off when done. Each game and profile gets up to 32 entries. Android saves the notes in private app storage. Clearing app data or uninstalling Cartigan Test deletes them. An SD profile backup does not include them.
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
