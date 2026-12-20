# R355 verification · December 20, 2026

**Cartigan 0.0.4 Alpha** is a reconstruction from the saved R354 source. Previous Review build results are historical. No physical Thor, Android emulator, live provider, real Peanuts launch or 120 Hz performance result is established here.

## Local checks

The [checklist](checklist.html) retains all 98 earlier task IDs and adds 15 open items. A Node test using a simulated page checked the counts against REQUIREMENTS.md, exercised the latest, open and Thor filters, selected R355, exported a backup and imported 98 earlier records without changing new rows. The previous 46 checkmarks document earlier work.

The Playwright checklist test also checks phone width, note editing, reload and migration. It could not launch in this workspace because the Chromium executable behind its wrapper was missing. Run it on a machine with Python Playwright and Chromium. Set `CHROME` to a working executable. The Android checks require the SDK and JDK in [Check the update](README.md#check-the-update).

```sh
python3 tests/checklist.py
python3 tests/tour_choices.py
python3 tests/keyboard_visibility.py
python3 tests/volume_keys.py
python3 tests/display_pace.py
python3 tests/audio_render.py
python3 tools/check-scraping.py
```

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
