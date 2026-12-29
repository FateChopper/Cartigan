// Lose actual WebGL contexts while a Guestbook card is on screen. A fixed
// clock keeps the before and after frames comparable, even with motion on.
'use strict';
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader']});
  try {
    const baseURL = pathToFileURL(path.resolve(__dirname, '../target/web') + path.sep).href;
    const page = await browser.newPage({baseURL, offline: true, hasTouch: true,
      reducedMotion: 'reduce', viewport: {width: 390, height: 844}});
    page.setDefaultTimeout(120000);
    // The date in the upper clock refreshes independently of animation time.
    await page.clock.setFixedTime(new Date("2026-12-27T12:00:00Z"));
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => {
      localStorage.setItem('cartigan.offline.preview.1', JSON.stringify([
        {id:'demo-9', name:'Jo', style:1, note:1}
      ]));
      let time = 4000;
      Object.defineProperty(performance, 'now', {value: () => time});
      window.tick = ms => { time += ms; window.step(); };
      const raf = requestAnimationFrame.bind(window);
      window.requestAnimationFrame = fn => {
        if (fn.name !== 'frame') return raf(fn);
        window.step = fn;
        return 0;
      };
    });
    await page.goto('./Cartigan-Preview.html');
    await page.waitForFunction(() => !!window.step);
    await page.evaluate(() => {
      window.original = cartigan.app;
      window.step();
      window.snapshot = () => {
        const read = id => document.getElementById(id).toDataURL();
        return {upper: read('upper'), lower: read('lower'), prefs: cartigan.app.prefs(),
          sameApp: cartigan.app === window.original, scene: cartigan.scene};
      };
      const next = (canvas, type) => new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(Error(canvas.id + ' timed out waiting for ' + type)), 30000);
        canvas.addEventListener(type, event => { clearTimeout(timer); resolve(event); }, {once:true});
      });
      window.disconnect = async id => {
        const canvas = document.getElementById(id);
        const gl = canvas.getContext('webgl2');
        const extension = gl.getExtension('WEBGL_lose_context');
        if (!extension) throw Error('Missing WEBGL_lose_context');
        const lost = next(canvas, 'webglcontextlost');
        extension.loseContext();
        const event = await lost;
        if (!event.defaultPrevented || !gl.isContextLost()) throw Error(id + ' did not request restoration');
        if (!canvas.inert) throw Error(id + ' is still interactive');
        return async () => {
          const restored = next(canvas, 'webglcontextrestored');
          // Return to the event loop so the browser has finished dispatching loss.
          await new Promise(resolve => setTimeout(resolve, 50));
          extension.restoreContext();
          await restored;
          if (canvas.inert) throw Error(id + ' did not resume input');
          if (gl.isContextLost()) throw Error(id + ' is still lost');
        };
      };
    });
    // Compare the actual canvas images inside the page. Only send changed
    // field names to Node, never large PNG strings or private card contents.
    const comparisons = await page.evaluate(async () => {
      const before = window.snapshot();
      const results = [];
      for (const ids of [['upper'], ['lower'], ['upper', 'lower']]) {
        const restore = await Promise.all(ids.map(window.disconnect));
        window.step();
        for (const reconnect of restore.reverse()) { await reconnect(); window.step(); }
        const after = window.snapshot();
        const changed = Object.keys(before).filter(key => after[key] !== before[key]);
        results.push({screens: ids.join('+'), changed});
      }
      return results;
    });
    for (const {screens, changed} of comparisons) {
      assert.deepEqual(changed, [], screens + ' changed ' + changed.join(', '));
      console.log('Restored', screens, 'with both frames and preferences intact');
    }
    // A stationary press can lose its display before the first pointermove
    // or gotpointercapture. Releasing after restoration must not activate Find.
    const lower = await page.locator('#lower').boundingBox();
    const beforePress = await page.evaluate(() => cartigan.app.state());
    await page.mouse.move(lower.x + lower.width * 337 / 418, lower.y + lower.height * 315 / 364);
    await page.mouse.down();
    await page.evaluate(async () => {
      const reconnect = await window.disconnect('lower');
      await reconnect();
      window.step();
    });
    await page.mouse.up();
    await page.evaluate(() => tick(500));
    assert.equal(await page.evaluate(() => cartigan.app.state()), beforePress);
    console.log('Interrupted press did not open a game after restoration.');
    // A new press at the same spot still works, even if the other display drops.
    await page.mouse.down();
    await page.evaluate(async () => {
      const reconnect = await window.disconnect('upper');
      window.step();
      await reconnect();
      window.step();
    });
    await page.mouse.up();
    await page.evaluate(() => tick(500));
    assert.equal(await page.evaluate(() => cartigan.app.state()), 'Collection|12|Echo Tactics');
    console.log('A fresh lower press survived upper display loss.');
    // Launch the pick and lose the upper display again. Restoring a GPU
    // resource must never start the game twice or clear the active session.
    await page.evaluate(() => tick(1000));
    await page.keyboard.press('a');
    await page.evaluate(() => { for (const ms of [300, 1000, 3000, 1000]) tick(ms); });
    const playing = () => page.evaluate(() => ({
      state: cartigan.app.state(), session: JSON.parse(cartigan.app.prefs()).session,
      sameApp: cartigan.app === window.original,
    }));
    const inserted = await playing();
    assert.match(inserted.state, /^Playing\|/);
    assert.equal(inserted.session.id, 'demo-9');
    await page.evaluate(async () => {
      const reconnect = await window.disconnect('upper');
      window.step();
      await reconnect();
      window.step();
    });
    assert.deepEqual(await playing(), inserted);
    assert.equal(await page.locator('#sound').getAttribute('aria-pressed'), 'false');
    console.log('Upper display restored during play with the original session intact.');
    assert.deepEqual(errors, []);
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
