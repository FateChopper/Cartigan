"""Run from any directory with Python 3, Node and Python Playwright installed."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run
from sys import executable
import os
from concurrent.futures import ThreadPoolExecutor

root = Path(__file__).resolve().parents[1]
tests = root / "tests"
single = root / "Cartigan-R352-Preview.html"
dual = root / "Cartigan-R352-Dual.html"
if not os.getenv("CHROME"):
    from playwright.sync_api import sync_playwright
    with sync_playwright() as pw:
        os.environ["CHROME"] = pw.chromium.executable_path

with TemporaryDirectory() as tmp:
    scratch = Path(tmp)
    jobs = []
    def verify(name, *args):
        jobs.append((name, args))

    def check(job):
        name, args = job
        with TemporaryDirectory(dir=tmp) as cwd:
            test = run([executable, tests/(name + ".py"), *args], cwd=cwd,
                       capture_output=True, text=True)
            print("Running", name, flush=True)
            print(test.stdout + test.stderr, end="", flush=True)
            return (name, test.returncode)
    run([executable,root/"tools/export.py",tmp],cwd=tmp,check=True)
    for html in [single, dual]:
        if (scratch/html.name).read_bytes()!=html.read_bytes():
            raise SystemExit("Preview differs from its source " + html.name)
    verify("offline_assets",root)
    verify("audio_discontinuity")
    for name in ["audio","catalog","frontend","preview","routes","music_interruption","music_crossfade"]:
        run(["node",tests/(name+".cjs")],cwd=root,check=True)
    verify("keyboard_focus_ink",dual)
    verify("media_targets",single,dual)
    verify("music_foreground",single,dual)
    verify("hero_balance",dual)
    verify("stage_ink",dual)
    verify("solo_caption",single)
    verify("collection_caption",dual)
    verify("glance",dual)
    verify("folder_finish",dual)
    verify("folder_display",single,dual)
    verify("listening",single,dual)
    verify("alpha_openings",dual)
    verify("boot_emulator",single,dual)
    verify("route_separation",single)
    verify("installed_picker",single)
    verify("installed_target",single)
    verify("peanuts",single,dual)
    verify("playmat",dual)
    verify("title_companion",dual)
    verify("spin_checks",dual)
    verify("case_motion")
    verify("pixel_shift")
    verify("spotlight_layout")
    verify("spotlight_fallback")
    verify("keycaps")
    verify("dsp_ui")
    verify("vibration")
    verify("console_ui")
    verify("dual_controls",dual)
    verify("startup_demo",dual)
    verify("keyboard_visibility")
    verify("inputqa",single,dual)
    verify("paired_home",dual)
    verify("hex_keys",dual)
    verify("peanut_shelf")
    verify("peanut_home",dual)
    verify("peanut_navigation")
    verify("peanut_repair")
    verify("live_scenes",dual)
    verify("sustained",dual)
    verify("playback_test",dual)
    verify("scenery_controls",dual)
    verify("flight_watchdog",dual)
    verify("flight_targets")
    verify("flight_reverse")
    verify("live_search",dual)
    verify("menu_controls",single,dual)
    verify("editor",single,dual)
    verify("key_gestures",single,dual)
    verify("dock_themes",dual)
    verify("dock_profiles",dual)
    verify("ayn_menu")
    verify("volume_bridge")
    verify("startup_preferences")
    verify("launcher_check",single,dual)
    verify("player_lookup",single)
    verify("boot_choice",single,dual)
    verify("one_launch",single,dual)
    verify("tv_guide",single)
    verify("quick_saved",single,dual)
    verify("quick_replay",single,dual)
    verify("quick_folders",single,dual)
    verify("quick_focus",single,dual)
    verify("lower_layout",single)
    verify("grid_focus",single)
    verify("gamecases",single)
    verify("refined_controls",dual)
    verify("dock_input",dual)
    verify("dock_refresh")
    verify("pin_launch")
    verify("home_confirm")
    verify("cover_compare",dual)
    verify("scrape_bridge")
    verify("scrape_settings",single,dual)
    verify("title_binding")
    verify("profile_ack")
    verify("return_profile")
    verify("profile_report")
    verify("lift",dual)
    verify("ribbon",single,dual)
    verify("hub_pages",single,dual)
    verify("recent_tools",single,dual)
    verify("library_scan")
    verify("motion_scenes",dual)
    verify("revision_20_1",dual)
    for n in range(11,21):
        verify(f"revision_{n}",single,dual)
    verify("file_tab",single,dual)
    for name in ["grid_density","upper_guard","media_lounge","player_r10","compact_console","webview_compat"]:
        verify(name,single)
    for name in ["simulator_r9","typography","swap_tour","dual","companion","eco_profile"]:
        verify(name,dual)
    verify("home_press")
    # Isolate transition timings from competing browser tests.
    workers = max(1, min(4, int(os.getenv("CARTIGAN_JOBS", "1"))))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        results = list(pool.map(check, jobs))
    jobs.clear()
    verify("folder_motion",dual)
    verify("caption_motion",dual)
    verify("continuity",dual,scratch/"frames")
    verify("paired_launch",dual)
    verify("slot_join",dual)
    results.extend(map(check, jobs))
    failed = [name for name, code in results if code]
    if failed:
        raise SystemExit("Failed checks: " + ", ".join(failed))
print("Cartigan offline checks passed")
