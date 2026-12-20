set -uo pipefail
status=0
for test in quick_route quick_panel quick_frame ayn_keys ayn_service native_keys native_check cover_import_index adjacent_covers home_role recovery_controls controls_ui_check desk_layout keyboard_setup ime ime_deck peanut_detection native_links peanut_builds peanut_links peanut_import peanut_folder service_keys service_focus service_input console_dialogs volume_keys shelf_rocker dialog_buttons outside_volume sleep audio_dsp top_lights app_companion title_timers companion_art cover_fallback online_compare scan_safety scan_review rom_fingerprint rom_browser storage_snapshots storage_transfer picker_owner storage_startup profile_boundary profile_clock display_health storage_listing panel_input recovery_generation startup_record startup_lifecycle startup_bridge native_home native_backdrop pocket_insets pocket_search pocket_return pocket_tap pocket_stick rescue_stick rescue_library games_task mode_task rescue_confirm player_once collection_jump shelf_layout scrape ra_catalogue catalogue_cache catalogue_job scrape_publish scrape_prepare inbox_count turntable spotlight_native key_probe key_timeout tv_host lower_launch dock_bridge
do
    echo "Test $test"
    if test -s "tests/$test.py" && python3 "tests/$test.py"; then echo "PASS $test"; else echo "FAIL $test"; status=1; fi
done
exit "$status"
