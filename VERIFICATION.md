# R370 · December 21, 2026

The GitHub Pages preview and Android release are separate artifacts. The R370 download has version code 391 and the same update signer as R366. Verified the asset with Android build tools, the GitHub release digest and the previous installation baseline. Earlier R370 Android candidates were tested on software-emulated Android 8, 10 and 15. Only Android 10 reached Home with its system WebView. A virtual secondary display initially mirrored the first. Physical frame presentation, real device audio, OLED power states and service accounts still need acceptance.

QA4 passed 143 automated groups against the signed application sources. Four live web downloads matched the signed file after updating the browser download label and destination. The independent reviewer also verified touch and keyboard state preservation on the download control before the destination changed. The full manual acceptance review is still open.

The first complete browser pass after view changes passed 137 of 138 groups. The remaining setup navigation test had to reflect the active input mode. Independent browser checks reproduced a lost Swap during boot, a stale checklist filter on refresh and settings loss caused by opening archived versions. Each now has a targeted fix and regression coverage. The download link layout was swept in Classic and Focus over 240 size/mode pairs. See AUDIT_LOG.md and SWARM_STATUS.json for exact scope.

# R369 · December 21, 2026

The scripts below passed across targeted runs using offline Chromium, Java host tests, simulated input and mock bridges. This is a subset of the repository suite. The count is by distinct script, including corrected reruns. The Android build check is separate.

The six wallpaper surfaces ran for 49.83 seconds across a 48-second cycle in Chromium. The paired test checked all three choices, changing wave transforms, timing, motion controls, power saving, reduced motion, Back and the launch prompt. The responsive review exercised nine widths on Home and visible control names on selected routes. The native bridge test verifies launch payloads and cancellation using test doubles.

A private Android build of dev.thor.cartigan version 390 passed SDK, DEX, package identity, manifest, asset and CRC checks against the R366 baseline. It was discarded unsigned. No device, live account, external emulator shutdown, sustained refresh rate or update installation was verified.

See [the acceptance review](ACCEPTANCE.md) for the work still required. Each name below identifies a Python test in tests/.

- audio_render.py
- ayn_service.py
- ayn_upper.py
- battery.py
- boot_emulator.py
- browser_activity.py
- browser_deck.py
- caption_motion.py
- cartridge_mesh.py
- cartridge_print.py
- cartridge_turn.py
- checklist.py
- companion_art.py
- companion_clock.py
- companion_pages.py
- controller_retry.py
- display_health.py
- display_pace.py
- dock_bridge.py
- dock_input.py
- dock_refresh.py
- flight_faces.py
- flight_reverse.py
- folder_motion.py
- frame_pacing.py
- game_notes.py
- glance.py
- grid_focus.py
- keyboard_visibility.py
- landing.py
- manual_identity.py
- manual_picker.py
- manual_reader.py
- manual_store.py
- media_targets.py
- music_foreground.py
- paired_hud.py
- paired_launch.py
- peanut_builds.py
- peanut_detection.py
- peanut_links.py
- peanut_recents.py
- player_once.py
- playmat.py
- profile_ack.py
- profile_boundary.py
- profile_clock.py
- quick_return.py
- responsive369.py
- rom_fingerprint.py
- routes368.py
- scan_safety.py
- score368.py
- scrape_bridge.py
- scrape_counts.py
- scrape_layout.py
- scrape_prepare.py
- scrape_publish.py
- scrape_resume.py
- scrape_session.py
- service_focus.py
- service_input.py
- service_keys.py
- sleep.py
- startup_lifecycle.py
- startup_record.py
- storage_snapshots.py
- storage_startup.py
- surface_4k.py
- update_installer.py
- volume_bridge.py
- volume_keys.py
- wallpaper369.py
- wave_cycles.py
- widget_focus.py

# R368 · December 21, 2026

29 targeted test scripts passed in Chromium and host-side Java/Python. This is a subset of the repository suite. A prior companion assertion inspected the hidden cartridge while Quick was active. The revised test returns to Now playing first. The checklist inline script integrity hash was regenerated after updating export filenames. Both checks passed on rerun.

| Area | Passing scripts in tests/ |
| --- | --- |
| Paired navigation and presentation | paired_hud, landing, media_targets, grid_focus, quick_return, folder_motion, cartridge_mesh, cartridge_turn, cartridge_print, frame_pacing, caption_motion, flight_reverse, flight_faces, dock_input, keyboard_visibility |
| Additional flows | routes368, score368, paired_launch, browser_activity, browser_deck, checklist, surface_4k |
| Input and device doubles | ayn_upper, ayn_service, battery, volume_bridge, volume_keys |
| Audio and game companion | audio_render, playmat |

The offline audio render at 24 kHz produced absolute peaks of 0.217, 0.223 and 0.193 for Low Tide, Paper Kite and Night Ferry respectively. The five 3840 × 2160 PNGs capture browser compositions. They do not establish source texture resolution or actual device frame rates.

An unsigned package compiled and passed asset, DEX, CRC, package identity and manifest checks with the R366 baseline. The check discarded the unsigned package. No signing, installation, service login, physical controller input or dual-display benchmark was performed.

## Historical evidence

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
