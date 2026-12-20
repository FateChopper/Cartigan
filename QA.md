# Cartigan 0.0.5 · R356 verification

The checklist retains earlier IDs. 53 of 122 checks have host or historical evidence. 62 device, service and release checks are open. Use the checklist backup before changing builds.

The Android workflow tests the release feed and the installer separately. It uses offline fixtures for the feed, checks the official R352 APK and compiles an unsigned candidate. Browser checks exercise the bundled UI with simulated Android events. Neither a signed upgrade nor physical Thor behavior has been verified.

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

## Android 15 emulator

On the R356 branch, the Android job builds pinned R355 and current R356 from source. Both copies use one disposable certificate. The job installs R355, changes the folder layout to Carousel, then installs R356 over it and checks that the preference and completed setup survive. Both installs exercise controller navigation, the offline version screen, search and a held volume key sent to the Activity. A separate text field tests the optional Android keyboard after three editor restarts and a 30-second wait. R356 also tests PDF rendering with a private two-page fixture.

The test uses a single guest display. It skips the PDF picker and never requests an update. No APK, private key or guest state leaves the runner. This cannot verify the original R352 signing key, AYN firmware, physical haptics or dual-screen routing.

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
