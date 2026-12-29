// Run after offline.cjs. Optionally pass a previous preview for comparison.
// Measure CPU submission only. No GPU readback or wall-time pass threshold.
'use strict';
const assert = require('node:assert/strict');
const path = require('node:path');
const {pathToFileURL} = require('node:url');
const chromium = require('playwright').chromium;

async function measure(browser, file) {
  assert.match(path.basename(file), /^Cartigan-Preview(?:-v\d+(?:\.\d+)*)?\.html$/);
  const page = await browser.newPage({baseURL:pathToFileURL(file).href, offline:true, reducedMotion:'reduce',
    viewport:{width:390,height:844}});
  page.setDefaultTimeout(180000);
  try {
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    page.on('request', req => { if (/^https?:/.test(req.url())) errors.push('Network request'); });
    await page.addInitScript(() => {
      // Keep real timing for the probe and control the preview's clock independently.
      const clock = performance.now.bind(performance);
      Object.defineProperty(performance, 'now', {value:()=>4000});
      const raf = requestAnimationFrame.bind(window);
      window.requestAnimationFrame = fn => fn.name === 'frame' ? 0 : raf(fn);
      const gl = WebGL2RenderingContext.prototype;
      const allocate = gl.texImage2D, strip = gl.texSubImage2D, finish = gl.generateMipmap;
      const pending = new Map();
      const pages = [];
      window.sample = {pages, pending, frame:0};
      gl.texImage2D = function(...a) {
        if (a[1] !== 0 || a[3] !== 2048 || a[6] !== this.RGBA)
          return allocate.apply(this,a);
        if (a[8] != null) throw Error('Expected a strip-backed skin page');
        if (pending.has(this)) throw Error('Incomplete skin page');
        const entry = {screen:this.canvas.id, frame:window.sample.frame, height:a[4], rows:0, calls:0};
        pending.set(this,entry);
        entry.start = clock();
        allocate.apply(this,a);
        entry.submit = clock() - entry.start;
      };
      gl.texSubImage2D = function(...a) {
        const entry = pending.get(this);
        if (!entry && a[1] === 0 && a[4] === 2048 && a[6] === this.RGBA)
          throw Error('Unexpected full-width upload outside a skin page');
        if (!entry) return strip.apply(this,a);
        if (a[1] !== 0 || a[2] !== 0 || a[3] !== entry.rows || a[4] !== 2048 ||
            a[5] <= 0 || a[5] > 128 || a[6] !== this.RGBA || a[8] == null)
          throw Error('Unexpected skin strip');
        entry.rows += a[5];
        entry.calls++;
        const start = clock();
        strip.apply(this,a);
        entry.submit += clock() - start;
      };
      gl.generateMipmap = function(...a) {
        const entry = pending.get(this);
        if (!entry) return finish.apply(this,a);
        const start = clock();
        finish.apply(this,a);
        const end = clock();
        entry.submit += end - start;
        // From allocation after the first strip was decoded through mipmap submission.
        pages.push({screen:entry.screen, frame:entry.frame, height:entry.height, rows:entry.rows,
          calls:entry.calls, submitMs:+entry.submit.toFixed(2), spanMs:+(end-entry.start).toFixed(2)});
        pending.delete(this);
      };
    });
    await page.goto('#preview');
    await page.waitForFunction(()=>window.cartigan?.scene === 'guestbook');
    const result = await page.evaluate(() => {
      const {app, now} = cartigan;
      const prefs = app.prefs();
      const state = app.state();
      // Force both screens past the native driver's 24-draw retry threshold,
      // even on a stationary reduced-motion page.
      for (let frame=1; frame<=30; frame++) {
        window.sample.frame = frame;
        const time = now() + frame/120;
        app.prepare_scene(time);
        if (app.frame(time) !== 2) throw Error('Expected two draws');
      }
      if (window.sample.pending.size || app.prefs() !== prefs || app.state() !== state)
        throw Error('Incomplete transfer or Guestbook state changed');
      return window.sample.pages;
    });
    assert.deepEqual(errors,[]);
    for (const entry of result) assert.equal(entry.rows,entry.height);
    assert.deepEqual([...new Set(result.map(p=>p.screen))].sort(),['lower','upper']);
    console.log(path.basename(file), JSON.stringify(result));
    return result;
  } finally { await page.close(); }
}

(async () => {
  const browser = await chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
  try {
    const previous = process.argv[2] && await measure(browser, path.resolve(process.argv[2]));
    const pages = await measure(browser, path.resolve(__dirname,'../target/web/Cartigan-Preview.html'));
    const startup = list => list.filter(p=>!p.frame).map(p=>[p.screen,p.height,p.calls]);
    assert.deepEqual(startup(pages),[['upper',3704,29],['lower',3704,29],['upper',848,7]]);
    if (previous) assert.deepEqual(startup(pages),startup(previous));
    assert.ok(pages.every(p=>!p.frame), 'Redundant WebGL skin submission after startup');
  } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1;});
