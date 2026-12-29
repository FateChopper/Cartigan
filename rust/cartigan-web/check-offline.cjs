// Run after offline.cjs. Exercise the final file with no server, no account and no network.
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const errors = [];
  try {
    const baseURL = pathToFileURL(path.resolve(__dirname, '../target/web') + path.sep).href;
    const page = await browser.newPage({ baseURL, offline: true, viewport: { width: 390, height: 844 }, hasTouch: true, reducedMotion: 'reduce' });
    page.setDefaultTimeout(180000);
    page.on('pageerror', error => errors.push(error.message));
    page.on('request', request => {
      if (/^https?:/.test(request.url())) errors.push('Unexpected network request');
    });
    await page.addInitScript(() => {
      window.opened = [];
      window.AudioContext = class extends AudioContext {
        constructor(...args) { super(...args); window.opened.push(this); }
      };
    });
    await page.goto("./Cartigan-Preview.html");
    await page.waitForFunction(() => !!window.cartigan);
    const saved = () => page.evaluate(() => JSON.parse(cartigan.app.prefs()).guestbook);
    const scene = async name => {
      await page.locator('[data-mode="' + name + '"]').click();
      await page.waitForFunction(wanted => window.cartigan.scene === wanted, name);
      assert.ok(await page.evaluate(() => cartigan.app === window.firstApp));
    };
    await page.evaluate(() => { window.firstApp = cartigan.app; });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await page.locator('#hint b').allTextContents(), ['Leave a pick', 'Save pick']);
    assert.equal(await page.evaluate(() => JSON.parse(cartigan.app.prefs()).reducedMotion), true);
    assert.equal(await page.locator('#sound').getAttribute('aria-pressed'), 'false');
    assert.equal(await page.evaluate(() => opened.length), 0);
    await page.locator('#sound').tap();
    await page.waitForFunction(() => opened[0]?.state === 'running');
    await page.locator('#sound').tap();
    await page.waitForFunction(() => opened[0]?.state === 'closed');
    await page.locator('#help').tap();
    await page.locator('#enlarge').tap();
    const screen = page.locator('#detail[open] #lower');
    const rect = await screen.boundingBox();
    const tap = (x, y) => page.touchscreen.tap(rect.x + rect.width * x / 418, rect.y + rect.height * y / 364);
    await tap(209, 305);
    await tap(376, 130);
    await tap(376, 186);
    await tap(376, 241);
    await tap(209, 316);
    assert.deepEqual(await saved(), [{ id: 'demo-9', name: '', style: 1, note: 1 }]);
    await page.locator('#collapse').tap();
    await page.waitForSelector('#slot #lower');
    await page.setViewportSize({ width: 1440, height: 900 });
    await scene('library');
    await scene('player');
    assert.deepEqual(await page.locator('#hint b').allTextContents(), ['Y']);
    await page.keyboard.press('y');
    await scene('guestbook');
    assert.ok((await page.textContent('#hint')).includes('Find game'));
    assert.equal(await page.locator('#hint bdi').textContent(), 'A guest');
    await page.locator('[data-key="A"]').click();
    assert.equal(await page.evaluate(() => cartigan.app.state()), 'Collection|12|Echo Tactics');
    await page.reload();
    await page.waitForFunction(() => !!window.cartigan);
    assert.equal((await saved())[0].id, 'demo-9');
    await page.keyboard.press('a');
    assert.equal(await page.evaluate(() => cartigan.app.state()), 'Collection|12|Echo Tactics');
    // Another tab removed the card. Closing this unchanged tab cannot bring it back.
    const previous = await page.evaluate(() => {
      const key = 'cartigan.offline.preview.1';
      localStorage.removeItem(key);
      dispatchEvent(new Event('pagehide'));
      return localStorage.getItem(key);
    });
    assert.equal(previous, null);
    // Sign a pick ten games into the larger shelf, then reopen the plain file.
    await page.goto('./Cartigan-Preview.html?games=140');
    await page.waitForFunction(() => !!window.cartigan);
    await page.keyboard.press('a');
    await page.keyboard.press('e');
    await page.keyboard.press('s');
    const signed = [{ id: 'demo-55', name: '', style: 0, note: 0 }];
    assert.deepEqual(await saved(), signed);
    await page.waitForFunction(() => localStorage.getItem('cartigan.offline.preview.1') !== null);
    await page.goto('./Cartigan-Preview.html');
    await page.waitForFunction(() => !!window.cartigan);
    assert.deepEqual(await saved(), signed);
    await page.keyboard.press('a');
    assert.equal(await page.evaluate(() => cartigan.app.state()), 'Collection|140|Copper Courier');
    assert.deepEqual(await saved(), signed);
    // An explicit small shelf can hide the newest pick. Paging to the
    // next one must focus Find game, even if Remove had focus before.
    const pair = [...signed, { id: 'demo-9', name: 'Jo', style: 1, note: 1 }];
    await page.evaluate(cards => localStorage.setItem('cartigan.offline.preview.1',
      JSON.stringify(cards)), pair);
    await page.goto('./Cartigan-Preview.html?games=12');
    await page.waitForFunction(() => !!window.cartigan);
    assert.match(await page.textContent('#hint'), /^2 picks are waiting/);
    assert.equal(await page.locator('#hint bdi').count(), 0);
    await page.keyboard.press('e');
    await page.keyboard.press('Enter');
    assert.equal(await page.evaluate(() => cartigan.app.state()), 'Collection|12|Echo Tactics');
    assert.deepEqual(await saved(), pair);
    await page.evaluate(() => {
      const cards = Array.from({length:12}, (_, i) => ({id:'demo-'+i, name:'', style:0, note:0}));
      localStorage.setItem('cartigan.offline.preview.1', JSON.stringify(cards));
    });
    await page.reload();
    await page.waitForFunction(() => !!window.cartigan);
    assert.match(await page.textContent('#hint'), /^All 12 cards are signed/);
    assert.deepEqual(await page.locator('#hint b').allTextContents(), ['Find game']);
    assert.deepEqual(errors, []);
    console.log('Offline touch, keyboard, scenes, save, reload, stale tab, both shelf sizes and missing-card navigation passed.');
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
