# R366 · Software verification

These are host checks for parts of the acceptance criteria. Physical hardware, installation and live service tests remain open.

## Every menu

Menu updates, reduced motion, Quick focus and Settings round trips passed.

Tests · `tests/menu_motion.py`, `tests/quick_return.py`

## Upper header

Checked four sizes, eight widget layouts, both tones, long captions and direction changes.

Tests · `tests/hero_balance.py`, `tests/caption_motion.py`

## Live wallpapers

Each display passed 58 wallpaper choices, custom photo handling, visibility, Eco and reduced motion.

Tests · `tests/live_scenes.py`, `tests/mint_idle.py`

## Screen savers

Timer, wake, pause and saved preferences passed in both offline previews.

Tests · `tests/saver.py`

## Fully 3D cartridges

Verified 14 edge panels, front and rear depth, cover replacement, drag and label printing across 59 platforms.

Tests · `tests/cartridge_mesh.py`, `tests/cartridge_print.py`

## Handheld grid

Passed 144 hit tests plus grid sizing, resizes and decoder bounds.

Tests · `tests/flight_targets.py`, `tests/cartridge_grid.py`

## Smart folders

Checked duplicate identity and restored list membership with simulated storage changes.

Tests · `tests/library_scan.py`

## Folder motion

All 21 reversal samples preserved continuity. The drag handoff, 12 returning cases and rapid paging passed.

Tests · `tests/flight_reverse.py`, `tests/flight_faces.py`, `tests/folder_motion.py`

## Dock and shortcuts

Checked all 31 themes with Ink tint, hit targets, saved styles and navigation when browser focus is denied.

Tests · `tests/dock_input.py`, `tests/dock_themes.py`

## Browser

Tested pad navigation, paired scrolling, cancellation and key routing.

Tests · `tests/browser_deck.py`

## Theme changes

Theme and wallpaper changes reached both panels. Applied ribbon overrides matched their preview.

Tests · `tests/dock_themes.py`

## Widgets

Checked 164 moves, day rollover, paging and rescan without unnecessary grid parsing.

Tests · `tests/widget_focus.py`

## In-game companion

Verified 864 companion layouts for image bounds, labels and balanced canvas transforms.

Tests · `tests/companion_art.py`

## Slow rotation

Checked 54,006 native projections, playback across an 18-second cycle, tap to turn, stale input rejection, still mode and dim recovery.

Tests · `tests/turntable.py`, `tests/case_motion.py`, `tests/cartridge_turn.py`

## OLED behavior

Verified motion stops at dim, resumes from the saved pose and does not launch on wake.

Tests · `tests/turntable.py`, `tests/saver.py`

## Thor controls

Simulated four stick axes, direction holds, trigger actions, touch and Quick interruption.

Tests · `tests/dock_input.py`

## Keyboard

Checked resize, focus refusal, physical typing, controller selection and stale taps.

Tests · `tests/keyboard_visibility.py`

## Volume rocker

Checked held buttons, delayed feedback, mute, interruption and 672,000 indicator bounds.

Tests · `tests/volume_keys.py`

## Boot and launch

Sampled 22 openings in both orientations. Verified hinge clearance and more than two million launch state sequences.

Tests · `tests/paired_openings.py`, `tests/paired_launch.py`, `tests/launchpad_test.py`

## DSP

Checked five simulated audio routes, session cleanup and filter responses against browser audio.

Tests · `tests/audio_dsp.py`, `tests/dsp_response.py`

## Sleep and lighting

Simulated 70 seconds of upper-screen color tracking, Eco, stale frames and unsupported driver handling.

Tests · `tests/top_lights.py`

## File discovery

Tested a 4,008-entry library fixture, duplicate names, missing lists, card removal and reconnection.

Tests · `tests/library_scan.py`

## Default players

Checked emulator preferences in the paired preview and a simulated Android launch handoff.

Tests · `tests/boot_emulator.py`

## Performance and quality

Exercised timing calculations, stale callback cancellation and redundant redraw detection.

Tests · `tests/frame_pacing.py`, `tests/widget_focus.py`

## Handheld display rates

Simulated mode selection from 60 to 144 Hz, display swaps, power saver, frame budgets and display loss.

Tests · `tests/display_pace.py`, `tests/frame_pacing.py`

## Cartridge motion on the Thor

Verified the same spinning mesh survives cover changes and screen swaps.

Tests · `tests/cartridge_mesh.py`, `tests/paired_launch.py`

## Update verification

Checked update identity and downgrade guards, 55 rejected feed mutations or failures and 28 blocked installer cases.

Tests · `tests/alpha_upgrade.py`, `tests/release_feed.py`, `tests/update_installer.py`

## Live update on the Thor

Simulated permission requests, install retry, focus loss, manual downloads and stale results.

Tests · `tests/alpha_updates.py`

## Game notes during play

Verified per-game note keys across profiles, platforms and launch routes.

Tests · `tests/manual_identity.py`

## Manuals and achievements

Checked PDF import and rollback, bookmark isolation, unavailable pages and memory limits.

Tests · `tests/manual_reader.py`, `tests/manual_store.py`

## Manual and touch on the Thor

Verified swipe, zoom, pan, cancellation and stale page handling with a simulated PDF renderer.

Tests · `tests/manual_reader.py`

## Input during play

Checked stuck-key prevention on focus loss and keyboard restoration with controller input.

Tests · `tests/volume_keys.py`, `tests/keyboard_visibility.py`

## Open performance issue

In headless Chromium the first 100 rapid moves through eleven sample titles had a 16.7 ms median interval, with a 233.3 ms 95th percentile for R366 and 150 ms for R365. Slow frames clustered near first entry. A repeat on the same loaded screen measured 16.8 ms at the 95th percentile. No selection was lost. This is a browser measurement. Keep cold navigation and actual Thor frame pacing open.
