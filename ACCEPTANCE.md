# R370 acceptance review

The table carries forward the R369 baseline. R370 adds regression coverage recorded in VERIFICATION.md.

57 of 63 open items have related automated checks in this build. Each row still requires the indicated evidence. The 90 earlier software entries retain their historical status.

| Task | Remaining work | Related tests |
| --- | --- | --- |
| Full library | Upgrade and launch on Thor | profile_boundary, storage_startup |
| Native recovery | Induce renderer failure on device | display_health, startup_record, startup_lifecycle |
| Welcome tour | Verify first launch and controller prompts on Thor | routes368 |
| Every menu | Complete the menu and focus audit across remaining routes | responsive369, keyboard_visibility |
| One logo | Compare Android icon, startup and handheld header | surface_4k |
| One type system | Unify remaining native type styles and verify large text | responsive369 |
| Upper header | Check contrast, sleep and reconnect on hardware | surface_4k |
| Status indicators | Compare device telemetry while charging and unplugging | battery |
| Live wallpapers | Confirm motion in both native WebViews on Thor | wave_cycles, wallpaper369 |
| Screen savers | Verify long idle, wake and panel retention on device | sleep |
| Fully 3D cartridges | Complete remaining system molds and inspect installed covers | cartridge_mesh, cartridge_turn, cartridge_print, surface_4k |
| Cocoon-inspired bottom-screen redesign | Judge reach, stick travel and clutter on the handheld | landing, dock_input, grid_focus, responsive369 |
| Handheld grid | Check custom sizes and screen insets on real panels | landing, grid_focus, responsive369 |
| Smart folders | Review overlapping membership, pinning and long names | grid_focus |
| Folder motion | Inspect reverse and interrupted handoffs on Thor | flight_reverse, flight_faces, folder_motion |
| Dock and shortcuts | Test dock styles and muscle memory on the handheld | dock_input, quick_return |
| Browser | Complete browser redesign and test real web pages | browser_activity, browser_deck |
| Theme changes | Check persistence, imported presets and recovery | wallpaper369 |
| Widgets | Audit widget privacy and refresh behavior | widget_focus, glance |
| In-game companion | Complete native companion parity and emulator exit support | playmat, companion_pages, wallpaper369 |
| Slow rotation | Check 360 degree spin with actual game artwork | cartridge_turn |
| Touch companion pages | Verify wake and drag on the lower touchscreen | companion_pages, playmat |
| OLED behavior | Inspect dim and black modes on OLED hardware | playmat |
| Dual-screen games | Launch DS and 3DS titles on both displays | boot_emulator |
| Docked landscape | Attach a TV and hot-unplug during transitions | dock_bridge, dock_refresh |
| Thor controls | Complete hardware input mapping and touch parity | dock_input, controller_retry |
| AYN and Quick | Check firmware key delivery and lock state | ayn_upper, ayn_service |
| Keyboard | Check Bluetooth keyboard, paste and focus recovery | keyboard_visibility |
| Volume rocker | Exercise hardware rocker and external audio routing | volume_keys, volume_bridge, paired_hud |
| Boot and launch | Test cold start, interrupted launch and confirmed game exit | paired_launch, wallpaper369 |
| Music, sound effects and haptics | Audition music, cues and haptics on the device | score368, audio_render, music_foreground |
| DSP | Measure external audio routing and distortion | audio_render |
| Sleep and lighting | Test device lock and hardware lighting | sleep |
| File discovery | Validate nested real libraries and removable storage | rom_fingerprint, scan_safety |
| SD data | Unplug a backed-up SD card during a managed transfer | storage_snapshots, storage_startup |
| Default players | Test installed emulators and launch defaults | player_once, boot_emulator |
| Peanuts Native | Launch a linked title on an installed build | peanut_builds, peanut_links, peanut_detection, peanut_recents |
| Settings → Games → Scrape | Check real artwork and live scrape responses | scrape_counts, scrape_layout, scrape_resume |
| Accuracy and speed | Measure cover accuracy and throughput on a known set | scrape_session, scrape_prepare, scrape_publish |
| Services and privacy | Complete live account links, revocation and offline recovery | service_keys, service_input, service_focus |
| Media and player lounges | Verify local media, album art and dual-display seeking | media_targets, paired_hud, score368 |
| Other launchers | Review setup and interaction quality against reference launchers | routes368 |
| Ten core departments | Complete cross-discipline review and record unresolved issues | Pending |
| Research and design review | Finish reference comparisons and independent design review | Pending |
| Performance and quality | Profile real frame times, heat and memory | frame_pacing, display_pace |
| Distribution | Sign, align, verify certificate and test in-place upgrade | update_installer |
| Final alpha and trailer | Freeze R1000 and produce final alpha trailer | Pending |
| Handheld display rates | Record supported and active refresh modes on device | display_pace |
| Cartridge motion on the Thor | Observe independent motion controls at both refresh rates | cartridge_turn, wallpaper369 |
| Listening session | Audition two full loops per score and test headphones | audio_render, music_foreground |
| Public release | Verify public release links after approval gates pass | Pending |
| Update verification | Verify signed candidate and release manifest | update_installer |
| Live update on the Thor | Perform real update and verify retained data | update_installer |
| Game notes during play | Check notes, saves and privacy during actual gameplay | game_notes |
| Black companion on the Thor | Check black mode and touch wake during a real game | playmat |
| Peanuts on the Thor | Import prepared games on device and verify return paths | peanut_links, peanut_recents |
| Live artwork search | Validate live provider search and interrupted downloads | scrape_publish, scrape_resume |
| Manuals and achievements | Test PDF viewer with real files and authenticated achievements | manual_reader, manual_picker, manual_store |
| Game-specific hardware settings | Verify supported per-game controls against firmware | Pending |
| PC shortcuts and companion widgets | Review optional PC controls and companion widgets | Pending |
| Private social features | Complete social privacy and consent review | profile_boundary, glance |
| Manual and touch on the Thor | Choose and navigate a real PDF while playing | manual_identity, manual_picker, manual_reader, manual_store |
| Input during play | Test keyboard, volume and hot-plug while playing | volume_keys, keyboard_visibility, controller_retry |
