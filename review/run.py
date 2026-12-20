"""Run test commands on the local candidate. No personal data or device actions."""
import subprocess as sp, os,sys,concurrent.futures as cf,pathlib
root=pathlib.Path.cwd()
out=root/'build'/'checks'
out.mkdir(exist_ok=True,parents=True)
p='build/web/Cartigan-R355-Preview.html'
d=p.replace('Preview','Dual')
a='build/Cartigan-R355-Test.apk'
env=os.environ.copy()
tests={}
def add(names,*extra):
 for name in names.split():
  tests[name]=['python3',f'tests/{name}.py',*extra]
if len(sys.argv)>1 and sys.argv[1]=='apk':
 add('settings_pages quick_repeat handheld_settings',a)
 tests['webview74']=['node','tests/legacy/webview74.cjs',a]
 tests['apkVerify']=['apksigner','verify','--verbose','--print-certs',a]
 tests['alignment']=['zipalign','-c','-P','16','4',a]
else:
 add('display_pace scene_delivery widget_focus app_companion recovery_generation battery keyboard_setup ime native_keys volume_keys outside_volume shelf_rocker ayn_service pocket_search volume_bridge quick_return quick_route quick_frame quick_smooth keyboard_visibility scrape_bridge scrape_session scrape_layout release_feed update_installer native_check display_health home_press companion_art companion_pages companion_clock flight_targets flight_reverse')
 add('menu_controls quick_focus quick_replay quick_folders quick_saved',p,d)
 add('menu_motion compact_console grid_focus',p)
 add('keyboard_focus_ink alpha_openings folder_motion motion_scenes caption_motion swap_tour live_search idle_budget',d)
 add('offline_assets','build/web')
 for name in 'frontend audio catalog routes preview'.split():
  tests[name]=['node',f'tests/{name}.cjs']
 add('tour_choices tv_host sleep control_guide ayn_keys ayn_menu ayn_upper browser_activity browser_deck keycaps handheld_settings')
 add('simulate',d)
 add('inputqa',p,d)
 add('tv_guide',p)
 add('saver',p,d)
 add('cartridge_print cartridge_mesh dock_input dock_themes',d)
 add('vibration peanut_import rom_browser return_profile peanut_shelf peanut_repair profile_report ime_deck audio_discontinuity quick_panel')
 add('hex_keys dual_controls',d)
 add('installed_target player_lookup route_separation',p)
 add('editor key_gestures peanuts boot_choice boot_emulator listening',p,d)
 add('checkpoint')
 for n in ('music_interruption','music_crossfade'):
  tests[n]=['node','tests/'+n+'.cjs']
 if sys.argv[1:]:
  tests={n:tests[n] for n in sys.argv[1:]}
def run(name):
 with (out/(name+'.log')).open('wb') as log:
  try:rc=sp.run(tests[name],env=env,stdout=log,stderr=sp.STDOUT,timeout=90).returncode
  except sp.TimeoutExpired:rc=124
 print(name,'ok' if not rc else 'FAIL',rc,flush=True)
 return rc
with cf.ThreadPoolExecutor(3) as pool:failed=list(pool.map(run,tests))
print(len(failed),'tests,',sum(bool(r) for r in failed),'failures')
sys.exit(any(failed))
