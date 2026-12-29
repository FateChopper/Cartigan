// Run after offline.cjs with a path to the previous standalone preview.
// Compare the first visible pair of screens, before live animation can hide a late cover.
// By default check the startup optimization. Use --same-draws to require exact parity
// against a preview that already contains that optimization.
'use strict';
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

// Run a second time with --settled to catch changes hidden by paused startup.
// Keep this separate so opening captures still follow the original input path.
const settled = process.argv.includes('--settled');
// Direct return must also work without Player warming the shelf.
const scenes = process.argv.includes('--direct') ? ['guestbook', 'library'] : ['guestbook', 'player', 'library'];

async function capture(browser, filename, saved) {
  const page = await browser.newPage({
    baseURL: pathToFileURL(path.resolve(filename)).href,
    offline: true, reducedMotion: saved ? 'reduce' : 'no-preference',
    viewport: saved ? { width: 1440, height: 900 } : { width: 390, height: 844 },
  });
  page.setDefaultTimeout(180000);
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  try {
    await page.addInitScript(withCard => {
      if (withCard) localStorage.setItem('cartigan.offline.preview.1',
        JSON.stringify([{id: 'demo-9', name: 'Jo', style: 1, note: 1}]));
      const NativeDate = Date;
      window.Date = class extends NativeDate {
        constructor(...args) { super(...(args.length ? args : ['2026-12-27T10:25:06Z'])); }
      };
      Object.defineProperty(performance, 'now', { value: () => 3000 });
      // Allow the two callbacks that switch scenes, but hold the continuous loop.
      const raf = window.requestAnimationFrame.bind(window);
      window.heldLoops = 0;
      window.requestAnimationFrame = fn => {
        if (fn.name !== 'frame') return raf(fn);
        window.resume = fn;
        window.heldLoops++;
        return 0;
      };
      window.draws = 0;
      const gl = WebGL2RenderingContext.prototype;
      for (const key of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced']) {
        const draw = gl[key];
        gl[key] = function(...args) { window.draws++; return draw.apply(this, args); };
      }
    }, saved);
    await page.goto('#preview');
    const results = {};
    for (const scene of scenes) {
      if (scene !== 'guestbook') await page.locator('[data-mode="' + scene + '"]').click();
      await page.waitForFunction(name => window.cartigan?.scene === name, scene);
      results[scene] = await page.evaluate(live => {
        if (live) {
          window.resume();
          const {app, now} = window.cartigan;
          for (let i = 0; i < 64; i++) app.advance(now());
          app.frame(now());
          app.frame(now());
        }
        const draws = window.draws;
        window.draws = 0;
        const snapshot = id => document.getElementById(id).toDataURL();
        return {draws, prefs: cartigan.app.prefs(), upper: snapshot('upper'), lower: snapshot('lower')};
      }, settled);
    }
    assert.equal(await page.evaluate(() => window.heldLoops), settled ? scenes.length + 1 : 1, 'Live animation must be paused');
    assert.deepEqual(errors, []);
    return results;
  } finally { await page.close(); }
}

(async () => {
  assert.ok(process.argv[2], 'Provide the previous standalone HTML file');
  const parity = process.argv.includes('--same-draws');
  const browser = await chromium.launch({args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader']});
  try {
    // A reduction in one scene should not hide a pixel regression in the next.
    // Keep exact draw parity as a separate, strict assertion at the end.
    const mismatches = [];
    for (const saved of [false, true]) {
      const before = await capture(browser, process.argv[2], saved);
      const after = await capture(browser, path.join(__dirname, '../target/web/Cartigan-Preview.html'), saved);
      for (const scene of Object.keys(before)) {
        const label = (saved ? 'Desktop with a pick' : 'Fresh mobile') + ' / ' + scene;
        for (const key of ['prefs', 'upper', 'lower']) {
          assert.ok(before[scene][key] === after[scene][key], label + ' changed ' + key);
        }
        console.log('%s draws %d -> %d', label, before[scene].draws, after[scene].draws);
        assert.ok(after[scene].draws > 0 && after[scene].draws <= before[scene].draws, label);
        if (parity && after[scene].draws !== before[scene].draws)
          mismatches.push({label, before: before[scene].draws, after: after[scene].draws});
      }
      if (!parity && !settled) assert.ok(after.guestbook.draws < before.guestbook.draws, 'Guestbook startup must improve');
    }
    assert.deepEqual(mismatches, [], 'Expected identical draw counts');
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
