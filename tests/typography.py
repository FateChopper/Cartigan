"""Check all 31 rendered themes on both stage screens. Pass Cartigan-R8-Dual.html."""
import os
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright


# Qualify each label under main. Check document-wide ID uniqueness separately
# so a wallpaper SVG with the same ID can't masquerade as a zero-width label.
CHECK = """async ({screen, theme}) => {
    const root = document.documentElement;
    const stage = document.querySelector('main.showcase');
    const get = id => stage.querySelector('#' + id);
    const box = id => get(id).getBoundingClientRect();
    const duplicates = () => [...document.querySelectorAll('#day')].map(el =>
        el.localName + ':' + el.getBoundingClientRect().width);
    showHero({
        theme, swapped: screen === 'lower', id: 'typography',
        title: 'The Extremely Long Cartridge Name That Needs Two Lines to Fit',
        system: 'Mega System XL', widgets: ['Clock','Battery','Date'], battery: 100
    });
    const before = duplicates();
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const after = duplicates();
    const issues = [];
    if (root.dataset.theme !== theme || root.dataset.screen !== screen)
        issues.push('stage changed during measurement');
    if (before.length !== 1 || after.length !== 1)
        issues.push('day matches before paint ' + before + ' and after paint ' + after);
    const sky = document.getElementById('tb-sky');
    if (sky.querySelector('[fill="url(#day)"]')) issues.push('wallpaper references date label');
    if (['Dusk','Cloud Parade'].includes(theme) &&
        (!sky.querySelector('defs #tb-day') || !sky.querySelector('rect[fill="url(#tb-day)"]')))
        issues.push('missing sky gradient');
    const clean = s => s.toLowerCase().replaceAll('"','').replaceAll(' ','');
    const style = getComputedStyle(root);
    const type = clean(style.getPropertyValue('--type'));
    for (const variable of ['--type','--facet','--depth','--keyline'])
        if (!style.getPropertyValue(variable).trim()) issues.push('missing ' + variable);
    for (const id of ['day','now','charge','name','subtitle']) {
        const el = get(id), r = box(id), text = getComputedStyle(el);
        if (clean(text.fontFamily) !== type) issues.push(id + ' font ' + text.fontFamily);
        if (!el.textContent.trim() || r.width <= 0 || r.height <= 0 ||
            text.visibility !== 'visible' || text.opacity === '0')
            issues.push(id + ' missing or hidden');
        if (r.top < 0 || r.left < 0 || r.right > innerWidth || r.bottom > innerHeight)
            issues.push(id + ' out of bounds ' + JSON.stringify(r));
    }
    for (const [a,b] of [['day','now'],['now','charge']])
        if (box(a).right > box(b).left) issues.push(a + ' overlaps ' + b);
    if (box('name').top < box('object').bottom) issues.push('title overlaps mount');
    if (box('name').bottom > box('subtitle').top) issues.push('subtitle overlaps title');
    return {type, issues};
}"""


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROME'))
    page = browser.new_page(viewport={'width': 864, 'height': 1080})
    page.set_default_timeout(6000)
    failures = []
    page.on('pageerror', lambda error: failures.append(str(error)))
    page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
    grid = page.frame(name='cartigan-preview')
    stage = page.frame(name='cartigan-stage')
    grid.get_by_text('Skip setup', exact=True).click()
    stage.wait_for_selector('.folio')
    grid.evaluate("receive('input','a')")
    stage.wait_for_selector('.ld-cover img')
    themes = stage.evaluate("Themes.names")
    assert len(set(themes)) == len(themes) == 31, themes
    for screen in ('upper', 'lower'):
        if screen == 'lower':
            page.locator('#swap').click()
        stage.wait_for_selector(f'html[data-screen="{screen}"]')
        for theme in themes:
            result = stage.evaluate(CHECK, {'theme': theme, 'screen': screen})
            print(screen, theme, result['type'], result['issues'] or 'OK', flush=True)
            if result['issues']:
                failures.append((screen, theme, result['issues']))
        # The second reference is the lake reflection, only on the lower screen.
        refs = stage.evaluate("""screen => {
            showHero({theme:'Pearl Mint', wallpaper:'Twilight Lake', swapped:screen==='lower'});
            const sky = document.getElementById('tb-sky');
            return [...sky.querySelectorAll('[fill="url(#tb-day)"]')].map(el => el.localName);
        }""", screen)
        assert refs == (['rect'] if screen == 'upper' else ['rect','path']), (screen, refs)
        print(screen, 'Twilight Lake gradient references', refs)
    browser.close()
    assert not failures, failures
    print(len(themes)*2, 'rendered stage typography checks passed')
