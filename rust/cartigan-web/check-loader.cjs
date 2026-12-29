// Measure the standalone loader up to a real WebAssembly instance. Stop there
// to exclude WebGL, fonts and game data. These are buffer sizes, not process RAM.
'use strict';
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

async function boot(browser, directory, mode) {
  const baseURL = pathToFileURL(path.resolve(directory) + path.sep).href;
  const page = await browser.newPage({ baseURL, offline: true });
  const errors = [];
  try {
    page.on('pageerror', error => errors.push(error.message));
    page.on('request', request => {
      if (/^https?:/.test(request.url())) errors.push('Unexpected network request');
    });
    await page.addInitScript(mode => {
      const stats = { pieces: 0, compressed: 0, largest: 0, buffered: 0, streamed: false };
      function count(size) {
        stats.pieces++;
        stats.compressed += size;
        stats.largest = Math.max(size, stats.largest);
      }
      const decode = Uint8Array.fromBase64;
      const fallback = window.atob.bind(window);
      if (mode === 'legacy' || mode === 'atob-streaming') Uint8Array.fromBase64 = undefined;
      else if (decode) Uint8Array.fromBase64 = text => {
        const bytes = decode(text);
        count(bytes.length);
        return bytes;
      };
      window.atob = text => {
        const binary = fallback(text);
        count(binary.length);
        return binary;
      };
      const instantiate = WebAssembly.instantiate;
      const streaming = WebAssembly.instantiateStreaming;
      async function measured(result) {
        const {instance} = await result;
        if (!(instance instanceof WebAssembly.Instance)) throw Error('No instance');
        stats.exports = Object.keys(instance.exports).length;
        window.bootStats = stats;
        // Leave the import promise pending until the test closes this page.
        return new Promise(() => {});
      }
      WebAssembly.instantiate = (bytes, imports) => {
        stats.buffered = bytes.byteLength;
        return measured(instantiate(bytes, imports));
      };
      if (mode === 'legacy' || mode === 'buffered') WebAssembly.instantiateStreaming = undefined;
      else WebAssembly.instantiateStreaming = (response, imports) => {
        stats.streamed = true;
        return measured(streaming(response, imports));
      };
    }, mode);
    await page.goto('./Cartigan-Preview.html', {timeout: 180000});
    await page.waitForFunction(() => !!window.bootStats, undefined, {timeout: 180000});
    assert.deepEqual(errors, []);
    const stats = await page.evaluate(() => window.bootStats);
    console.log(mode, JSON.stringify(stats));
    return stats;
  } finally { await page.close(); }
}

(async () => {
  const browser = await chromium.launch();
  try {
    const directory = path.resolve(__dirname, '../target/web');
    const before = process.argv[2] && await boot(browser, process.argv[2], 'baseline');
    // Browser support for native base64 and streaming compilation varies
    // independently. Verify the mixed paths too, including the last slice.
    const expectedBytes = require('node:fs').statSync(path.join(directory, 'pkg/cartigan_web_bg.wasm')).size;
    const normal = await boot(browser, directory, 'streaming');
    assert.ok(normal.compressed > 49152 && normal.exports > 0);
    for (const mode of ['streaming', 'atob-streaming', 'buffered', 'legacy']) {
      const run = mode === 'streaming' ? normal : await boot(browser, directory, mode);
      const streamed = mode === 'streaming' || mode === 'atob-streaming';
      assert.equal(run.streamed, streamed, mode);
      assert.equal(run.buffered, streamed ? 0 : expectedBytes, mode);
      assert.equal(run.pieces, Math.ceil(normal.compressed / 49152), mode);
      assert.equal(run.largest, 49152, mode);
      assert.equal(run.compressed, normal.compressed, mode);
      assert.equal(run.exports, normal.exports, mode);
    }
    if (before) {
      assert.equal(normal.compressed, before.compressed);
      assert.equal(normal.exports, before.exports);
      assert.equal(before.buffered, expectedBytes);
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
