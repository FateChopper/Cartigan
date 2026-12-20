"""Test the native preference, persisted profile and live palette in Chromium."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

assets = Path(__file__).resolve().parents[1] / 'app/src/main/assets'
with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce')
    page.set_default_timeout(4000)
    page.add_init_script("""window.Thor = {buzz(){}, send(command,data){
        if(command==='mode')window.mode=JSON.parse(data);
        if(command==='save')window.saved=JSON.parse(data);
    }}""")
    page.goto((assets / 'index.html').as_uri())
    page.evaluate("""receive('profile', JSON.stringify({
      boot:'Off', music:false, theme:'Night Glass', accent:'#2295fe', tourDone:true
    }))""")
    assert page.evaluate("mode.themedVolume && mode.dark && mode.accent==='#2295fe'")
    assert page.evaluate("!mode.volumeMotion && mode.volumeHaptic")
    page.evaluate("receive('input','start')")
    for text in ['Sound & haptics','Volume indicator']:
        page.locator('#sheet button').get_by_text(text, exact=True).first.click()
    assert page.evaluate("!mode.themedVolume && !saved.themedVolume && saved.musicVolume===65")
    page.emulate_media(reduced_motion='no-preference')
    page.evaluate("receive('profile',JSON.stringify({...saved,theme:'Mint Waves',vibration:0}))")
    assert page.evaluate("!mode.themedVolume && !mode.dark && mode.volumeMotion && !mode.volumeHaptic")
    browser.close()
    print('PASS Native indicator preference, reload, independent music gain, accent and tone')
