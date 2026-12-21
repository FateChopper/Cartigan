# Cartigan 0.0.8 Alpha · R366

Cartigan 0.0.8 Alpha (R366) updates 0.0.7 in place. Both builds use dev.thor.cartigan and the same signing certificate. The new version code is 387.

The rotating cartridge now has twelve individual contacts and a ribbed grip. The folder gains a recessed face and a moving highlight. Reversing a folder preserves its shape when the game grid differs from Home. Flicks brake before returning, count changes settle the caption and the companion shadow follows the floating case. Music and profile views gain a spindle, rotating edge reflections and a raised medal lens.

Our [software results](VERIFICATION.md) map 41 host tests to 32 acceptance items. The checklist has 90 prior checks and 63 open tasks. The Cocoon-inspired redesign remains open. Rapid navigation can stutter when first opening a folder in the browser preview. The APK has not been installed on a physical Thor.

# Cartigan 0.0.7 Alpha · R365

Classic keeps its four corner actions and separate shortcut dock. Solid folders have larger symbols, inset counters and a distinct 3DS silhouette. In the default 4 × 3 Pearl grid the floating tab repeats the folder name. Tap it or drag down to close.

[Implementation plan](IMPLEMENTATION.md) covers all 62 open acceptance items. Open **Test R365** in [the checklist](checklist.html) to review the grid, grouping, transitions, shortcuts and physical controls. Expand **Implementation & checks** for the source file, procedure and evidence to record. Earlier backup IDs are preserved.

This build uses dev.thor.cartigan, code 386. Physical installation, input, display and audio still need a Thor.

# Cartigan 0.0.6 · R364 verification

Tested on the host with Chromium, Firefox and Android build tools. The signed package uses dev.thor.cartigan, version code 385 and the 0.0.5 certificate. Physical Thor audio, input, display behavior and installation remain open.

The checklist retains earlier IDs. 90 of 152 checks have host or historical evidence. 62 device, service and release checks are open. Use the checklist backup before changing builds.

The Android workflow tests the release feed and the installer separately. It uses offline fixtures for the feed, checks the official R363 APK and compiles an unsigned candidate. Browser checks exercise the bundled UI with simulated Android events. Install Cartigan alongside Alpha 0.0.3. Each app keeps its own settings. Future updates use the 0.0.5 signing certificate. Testing on a physical Thor remains open.

Run the Android checks with the tools described in [Check the update](README.md#check-the-update). For the browser tests, install Python Playwright, set CHROME to the browser executable and use `bash tools/verify-preview.sh --test-ui`.

```sh
python3 tests/checklist.py
python3 tests/tour_choices.py
python3 tests/keyboard_visibility.py
python3 tests/volume_keys.py
python3 tests/display_pace.py
python3 tests/audio_render.py
python3 tools/check-scraping.py
```

## Keyboard and rocker regressions

`tests/ime.py` exercises a controller handoff and two consecutive editor restarts before input is ready. Check that the keyboard stays visible and a retired key cannot type into the new field. `tests/volume_keys.py` covers delayed media levels, temporarily unavailable readings, wrong-direction changes, release and stale repeats. These use host doubles. Keep the corresponding Thor checks open.

## Android release checks

The earlier R355 upgrade harness is historical. Install R363 alongside R352. Confirm separate settings and test the next signed update over R363.

## Thor acceptance

Use a temporary profile and a separate SD folder. Record the build, firmware, affected screen and actual outcome. Do not record secrets or personal data.

1. Finish setup with an empty folder, retry with a small library and check the summary. Swap displays and restart. Verify the layout survives.
2. Open a lower-screen search and leave a draft. Press AYN twice. Check that only the upper strip changes. Repeat with a game on top.
3. Open the keyboard, wait 30 seconds, swap displays and type. Repeat after focus loss. Verify Back dismisses it and held Delete stops on release.
4. Hold each volume direction separately at a moderate level. Check the first step, repeats, indicator, haptics and release. Repeat outside the launcher only if the optional service is enabled.
5. Check one charging cue per connection or disconnection. Repeat with reduced motion.
6. Compare both panels during controller navigation, cartridge turns and display swaps. Check reduced motion, power saving and HDMI. Record observed display modes separately from requested rates.
7. Use the browser touchpad to select a text field and type, scroll, go back and reconnect a display. Verify the launcher retains its selection and the existing Alpha or Review app retains its data.
8. Listen to both full tracks on speakers and headphones. Check music resumes after an interruption.
9. Add, check and delete game notes while playing. Verify controller input stays with the game, drafts survive dimming and notes remain separate across games and profiles.
10. Enable OLED black for one title. Check tap to wake and idle return. Repeat with a game needing both screens and verify neither display is blocked.
11. Import a prepared Peanuts Frontend folder. Check an exact ID, a duplicate, revoked access and a one-time launch. Return to the regular Switch emulator and verify its default remains unchanged.
12. Reorder providers and run a small missing-cover search. Browse the library, edit a field, leave the launcher, return, pause and cancel. Check progress, existing artwork and profile isolation.

Record installation and update evidence separately using the [release checks](REVIEW.md).
