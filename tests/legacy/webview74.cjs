// Offline Linux x64 QA only. Use a trusted local Cartigan build in an isolated test environment.
// npm install --ignore-scripts --legacy-peer-deps puppeteer-core@1.13.0 chrome-aws-lambda@1.13.0
// node tests/legacy/webview74.cjs launcher.apk   (requires unzip)  OR  node tests/legacy/webview74.cjs path/to/assets
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { execFileSync } = require('node:child_process');
const { brotliDecompressSync } = require('node:zlib');
const puppeteer = require('puppeteer-core');

async function scrape(page, assets) {
  await page.setViewport({ width: 720, height: 540 });
  await page.evaluateOnNewDocument(() => {
    window.calls = [];
    window.Thor = { buzz() {}, send(key, data) { calls.push([key, JSON.parse(data)]); } };
  });
  await page.goto(pathToFileURL(path.join(assets, 'index.html')).href);
  assert(await page.evaluate(() => calls.some(([k]) => k === 'ready')), 'No ready event');
  const send = (k, v) => page.evaluate((k, v) => receive(k, JSON.stringify(v)), k, v);
  const pad = (...keys) => page.evaluate(keys => keys.forEach(k => receive('input', k)), keys);
  const pick = name => page.evaluate(name => {
    const target = Array.from(document.querySelectorAll('#sheet button')).find(button =>
      Array.from(button.querySelectorAll('*')).some(el => el.textContent === name));
    if (!target) throw Error('Missing menu item ' + name);
    target.click();
  }, name);

  await send('profile', {
    boot: 'Off', tourDone: true, motion: false, music: false,
    metadata: { 'rom-16': { title: 'Manual edit', manual: true } }
  });
  await send('roms', []);
  await pad('start');
  await pad('r');
  await pick('Scrape');
  await pick('Choose ROM folder');
  assert.equal(await page.evaluate(() => calls[calls.length - 1][0]), 'roms');
  await send('roms', Array.from({ length: 23 }, (_, i) => ({
    id: 'rom-' + i, title: i === 16 ? 'Méteor 2' : 'Dawn ' + i,
    uri: 'content://private/' + i, path: 'secret/' + i,
    system: i % 2 ? 'NDS' : 'GBA', hasArt: false
  })));
  await pick('Entire library');
  await pick('By system');
  await pick('NDS');
  await pad('b');
  await pick('One game');
  await pad('r', 'x');
  await page.waitForSelector('#sheet input');
  await page.evaluate(() => {
    const field = document.querySelector('#sheet input');
    field.value = 'gba meteor';
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await pad('start');
  await pick('Manual edit');
  const batches = await page.evaluate(() => calls.filter(([k]) => k === 'fill').map(([, v]) => v.games));
  assert.deepEqual(batches.map(batch => batch.length), [23, 11, 1]);
  assert(batches[1].every(game => game.system === 'NDS'));
  assert.deepEqual(batches[2], [{ id: 'rom-16', system: 'GBA', title: 'Méteor 2', hasMetadata: true, locked: true }]);
  assert(batches.flat().every(game => !('uri' in game || 'path' in game)));
  console.log('PASS ready, Scrape 23/11/1, keyboard submit, manual title protection');
}

async function stage(page, assets) {
  await page.setViewport({ width: 800, height: 450 });
  await page.evaluateOnNewDocument(() => {
    window.calls = [];
    window.StageBridge = {
      slot(token) { calls.push(['slot', token, performance.now()]); },
      seated(token) { calls.push(['seated', token, performance.now()]); }
    };
  });
  await page.goto(pathToFileURL(path.join(assets, 'stage.html')).href);
  const hero = insertion => page.evaluate(insertion => showHero({
    title: 'Morning tide', id: 'r1', system: 'GBA', battery: 74,
    widgets: ['Clock', 'Battery', 'Date'], insertion
  }), insertion);
  await hero('');
  await page.waitForFunction(() => document.querySelector('#object .ld-model') !== null);
  assert.equal(await page.$eval('#charge', el => el.textContent), '74%');
  await hero('first');
  await page.waitForFunction(() => calls.length >= 2, { timeout: 4500 });
  await hero('');
  await hero('cancelled');
  await page.waitForFunction(() => calls.length >= 3, { timeout: 2000 });
  await page.waitFor(100);
  await hero('');
  // Observe beyond the original 1100 ms to catch stale completion callbacks.
  await page.waitFor(1150);
  const calls = await page.evaluate(() => window.calls);
  assert.deepEqual(calls.map(c => c.slice(0, 2)), [['slot', 'first'], ['seated', 'first'], ['slot', 'cancelled']]);
  const elapsed = Math.round(calls[1][2] - calls[0][2]);
  assert(elapsed >= 990, 'Early seat callback: ' + elapsed + ' ms');
  console.log('PASS stage battery, slot to seat ' + elapsed + ' ms, cancelled launch suppressed');
}

// Legacy Chromium ignores aspect-ratio, flex gaps and :focus-visible.
// Assert the rendered result. A .current class alone can be invisible.
async function quick(page, assets) {
  await page.evaluateOnNewDocument(() => {
    window.Thor = {
      buzz() {},
      send(name, data) {
        if (name === 'quickSurface' && JSON.parse(data).open)
          receive('quickReady', JSON.parse(data).ticket);
      }
    };
  });
  for (const [width, height] of [[340,240], [440,384], [560,315], [800,480], [960,540]]) {
    await page.setViewport({ width, height });
    await page.goto(pathToFileURL(path.join(assets, 'index.html')).href);
    await page.evaluate(() => {
      receive('profile', JSON.stringify({ boot:'Off', tourDone:true, sfx:false, motion:false, music:false }));
      receive('dual', 'true');
      receive('roms', '[]');
      const press = key => receive('input', key);
      press('quick');
      const panel = document.querySelector('.console-quick');
      const rows = [...panel.querySelectorAll('.cq-controls button')];
      function focus() {
        const current = panel.querySelectorAll('.current');
        if (current.length !== 1 || current[0] !== document.activeElement)
          throw Error('Controller focus lost');
        return current[0];
      }
      for (let n = 0; n < 12; n++) {
        if (n) {
          if (n % 4 === 0) {
            press('r');
            for (let i = 0; i < 3; i++) press('up');
          } else press('down');
        }
        const row = focus();
        if (row !== rows[n]) throw Error('Wrong control ' + n);
        const box = row.getBoundingClientRect();
        const icon = row.querySelector('svg').getBoundingClientRect();
        const title = row.querySelector('span').getBoundingClientRect();
        const status = row.querySelector('small').getBoundingClientRect();
        if (icon.height < 10 || title.left - icon.right < 3 || status.bottom > box.bottom + 1 ||
            icon.top < box.top - 1 || title.right > box.right + 1 || status.right > box.right + 1)
          throw Error('Missing icon, spacing or clipped status on ' + n + ' at ' + innerWidth);
        const idle = rows[n ^ 1];
        if (getComputedStyle(row).backgroundColor === getComputedStyle(idle).backgroundColor ||
            getComputedStyle(row).color !== getComputedStyle(row.querySelector('small')).color)
          throw Error('Lost selected row contrast on ' + n);
      }
      press('down');
      if (!focus().closest('.cq-foot') || getComputedStyle(focus()).outlineStyle === 'none')
        throw Error('Missing footer focus');
      press('down');
      if (!focus().closest('.cq-head') || getComputedStyle(focus()).outlineStyle === 'none')
        throw Error('Missing header focus');
    });
  }
  console.log('PASS 12 Quick controls, labels and focus on five screen sizes');
}


async function main(input) {
  if (!input) throw Error('Expected a local APK or assets directory');
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'cartigan-74-'));
  let browser;
  try {
    let assets = path.resolve(input);
    if (!fs.statSync(assets).isDirectory()) {
      execFileSync('unzip', ['-q', assets, 'assets/*', '-d', temp]);
      assets = path.join(temp, 'assets');
    }
    const executablePath = path.join(temp, 'chrome74');
    const archive = require.resolve('chrome-aws-lambda/bin/chromium-74.0.3723.0.br');
    fs.writeFileSync(executablePath, brotliDecompressSync(fs.readFileSync(archive)), { mode: 0o700 });
    browser = await puppeteer.launch({
      executablePath, headless: true,
      args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage', '--disable-background-networking']
    });
    console.log(await browser.version(), path.basename(input));
    for (const check of [quick, scrape, stage]) {
      const page = await browser.newPage();
      const errors = [];
      page.on('pageerror', error => errors.push(String(error)));
      page.setDefaultTimeout(4500);
      await page.setOfflineMode(true);
      await check(page, assets);
      await page.close();
      assert.deepEqual(errors, []);
    }
  } finally {
    if (browser) await browser.close();
    fs.rmSync(temp, { recursive: true, force: true });
  }
}
main(process.argv[2]).catch(error => { console.error(error); process.exitCode = 1; });
