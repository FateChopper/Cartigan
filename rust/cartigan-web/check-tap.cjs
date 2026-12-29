// Stall only presentation, leaving timers, real canvas hit testing and the Rust clock live.
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader']});
  const errors = [];
  try {
    const baseURL = pathToFileURL(path.resolve(__dirname, '../target/web') + path.sep).href;
    const page = await browser.newPage({baseURL, offline: true, hasTouch: true,
      reducedMotion: 'no-preference', viewport: {width: 390, height: 844}});
    page.setDefaultTimeout(180000);
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => {
      const raf = requestAnimationFrame.bind(window);
      window.requestAnimationFrame = callback => {
        if (callback.name !== 'frame') return raf(callback);
        window.parkedFrame = callback;
        return 0;
      };
    });
    await page.goto('./Cartigan-Preview.html');
    await page.waitForFunction(() => !!window.parkedFrame);
    await page.locator('[data-mode="library"]').tap();
    await page.waitForFunction(() => cartigan.scene === 'library');
    const state = () => page.evaluate(() => cartigan.app.state().split('|')[0]);
    assert.equal(await state(), 'Home');
    const lower = await page.locator('#lower').boundingBox();
    await page.touchscreen.tap(lower.x + lower.width * 0.53, lower.y + lower.height * 0.912);
    await page.waitForTimeout(1400);
    const before = await state();
    await page.evaluate(() => window.parkedFrame());
    const after = await state();
    console.log('One tap, stalled presentation, then resumed:', before, after);
    assert.equal(before, 'Settings');
    assert.equal(after, 'Settings');
    assert.deepEqual(errors, []);
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
