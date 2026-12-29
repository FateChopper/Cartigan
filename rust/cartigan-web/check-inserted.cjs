// Drive the real standalone file. Use a controlled clock so slow WebGL cannot
// change which part of the insertion sequence receives the next button press.
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader']});
  try {
    const baseURL = pathToFileURL(path.resolve(__dirname, '../target/web') + path.sep).href;
    const page = await browser.newPage({baseURL, offline: true, reducedMotion: 'reduce',
      viewport: {width: 1440, height: 900}});
    page.setDefaultTimeout(180000);
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.addInitScript(() => {
      const raf = requestAnimationFrame.bind(window);
      let time = 3000;
      Object.defineProperty(performance, 'now', {value: () => time});
      window.requestAnimationFrame = fn => {
        if (fn.name !== 'frame') return raf(fn);
        window.tick = ms => { time += ms; fn(); };
        return 0;
      };
    });
    await page.goto('./Cartigan-Preview.html');
    await page.waitForFunction(() => !!window.tick);
    const scene = async name => {
      await page.locator('[data-mode="' + name + '"]').click();
      await page.waitForFunction(which => cartigan.scene === which, name);
    };
    const read = () => page.evaluate(() => {
      const prefs = JSON.parse(cartigan.app.prefs());
      return {state: cartigan.app.state(), id: prefs.session?.id, picks: prefs.guestbook || [],
        reduced: prefs.reducedMotion, pending: cartigan.app.button_deadline()};
    });
    await scene('library');
    await page.keyboard.press('a');
    await page.evaluate(() => tick(1000));
    assert.match((await read()).state, /^Collection\|12\|/);
    await page.keyboard.press('a');
    await page.evaluate(() => { for (const ms of [300, 1000, 3000, 1000]) tick(ms); });
    const inserted = await read();
    assert.match(inserted.state, /^Playing\|/);
    assert.ok(inserted.id);
    for (const name of ['guestbook', 'player', 'library', 'guestbook']) {
      await scene(name);
      const current = await read();
      assert.equal(current.id, inserted.id, name);
      assert.equal(current.reduced, true);
      assert.equal(current.pending, undefined);
      assert.equal(await page.locator('#sound').getAttribute('aria-pressed'), 'false');
    }
    // Sign an adjacent title. Finding that game must not swap the cartridge.
    for (const key of ['a', 'ArrowRight', 's']) await page.keyboard.press(key);
    await page.evaluate(() => tick(1000));
    const signed = await read();
    assert.equal(signed.picks.length, 1);
    assert.notEqual(signed.picks[0].id, inserted.id);
    await page.keyboard.press('a');
    await page.evaluate(() => tick(1000));
    const found = await read();
    assert.match(found.state, /^Collection\|12\|Echo Tactics$/);
    assert.equal(found.id, inserted.id);
    assert.deepEqual(found.picks, signed.picks);
    assert.deepEqual(errors, []);
    console.log('Four scene changes, muted reduced motion and Guestbook reveal kept', inserted.id, 'inserted.');
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
