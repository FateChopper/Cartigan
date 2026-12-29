// Run after offline.cjs. Only the
// exported Wasm memory capacity is measured, excluding JS, images and GPU.
'use strict';
const assert = require('node:assert/strict');
const {pathToFileURL} = require('node:url');
const path = require('node:path');
const {chromium} = require('playwright');

(async () => {
  const browser = await chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
  try {
    const baseURL = pathToFileURL(path.resolve(__dirname, '../target/web') + path.sep).href;
    const page = await browser.newPage({baseURL, offline:true, reducedMotion:'reduce',
      viewport:{width:390,height:844}});
    const errors = [];
    page.setDefaultTimeout(180000);
    page.on('pageerror', e => errors.push(e.message));
    page.on('request', r => { if (/^https?:/.test(r.url())) errors.push('Network request'); });
    await page.clock.setFixedTime(new Date('2026-12-27T12:00:00Z'));
    await page.addInitScript(() => {
      localStorage.setItem('cartigan.offline.preview.1',JSON.stringify([
        {id:'demo-139', name:'Jo', style:3, note:2}
      ]));
      // Skin pages are the full-width RGBA uploads. Count submitted rows,
      // including the short strip at the end of each page, before mipmaps.
      const gl = WebGL2RenderingContext.prototype;
      const stats = window.transfers = {largest:0, calls:0, rows:0};
      for (const [method, wi] of [['texImage2D',3],['texSubImage2D',4]]) {
        const submit = gl[method];
        gl[method] = function(...args) {
          if (args[1] === 0 && args[wi] === 2048 && args[6] === this.RGBA && args[8] != null) {
            const rows = args[wi+1];
            stats.calls++;
            stats.rows += rows;
            stats.largest = Math.max(stats.largest, rows * 2048 * 4);
          }
          return submit.apply(this, args);
        };
      }
      const instantiate = WebAssembly.instantiateStreaming;
      WebAssembly.instantiateStreaming = async (...args) => {
        const result = await instantiate(...args);
        window.capacity = () => result.instance.exports.memory.buffer.byteLength;
        return result;
      };
      Object.defineProperty(performance,'now',{value:()=>4000});
      const raf = requestAnimationFrame.bind(window);
      window.requestAnimationFrame = fn => {
        if (fn.name !== 'frame') return raf(fn);
        window.step=fn;
        return 0;
      };
    });
    await page.goto('./Cartigan-Preview.html');
    await page.waitForFunction(()=>!!window.step,null,{timeout:180000});
    const results = await page.evaluate(async () => {
      const screens = ['upper','lower'].map(id=>document.getElementById(id));
      const pixels = () => screens.map(c=>c.toDataURL());
      const event = (canvas,type) => new Promise((resolve,reject) => {
        const id = setTimeout(()=>reject(Error(type+' timed out')),30000);
        canvas.addEventListener(type,()=>{clearTimeout(id);resolve();},{once:true});
      });
      window.step();
      // Check the first reset against startup as raw pixels. Chromium's
      // rebuilt glyph atlas can round one channel by one at this scale.
      const rgba = canvas => {
        const copy = document.createElement('canvas');
        copy.width = canvas.width;
        copy.height = canvas.height;
        const ctx = copy.getContext('2d');
        ctx.drawImage(canvas, 0, 0);
        return ctx.getImageData(0, 0, copy.width, copy.height).data;
      };
      const initial = screens.map(rgba);
      let changed = 0;
      let first;
      const original = cartigan.app.prefs();
      const sizes=[capacity()];
      for(let round=0;round<6;round++){
        const extensions = screens.map(c=>c.getContext('webgl2').getExtension('WEBGL_lose_context'));
        const lost = screens.map(c=>event(c,'webglcontextlost'));
        extensions.forEach(ext=>ext.loseContext());
        await Promise.all(lost);
        if (cartigan.app.frame(cartigan.now()) !== 0) throw Error('Unexpected draw during loss');
        await new Promise(resolve=>setTimeout(resolve,50));
        const restored=screens.map(c=>event(c,'webglcontextrestored'));
        extensions.reverse().forEach(ext=>ext.restoreContext());
        await Promise.all(restored);
        if (cartigan.app.frame(cartigan.now()) !== 2) throw Error('Missing redraw');
        const after = pixels();
        if (!first) {
          screens.forEach((canvas, i) => {
            const next = rgba(canvas);
            for (let j = 0; j < next.length; j++) {
              const delta = Math.abs(initial[i][j] - next[j]);
              if (delta > 1 || (delta && ++changed > 1)) throw Error('First restoration mismatch');
            }
          });
          first = after;
        }
        if (after.some((image,i)=>image !== first[i])) throw Error('Frame mismatch on round '+round);
        if (cartigan.app.prefs() !== original) throw Error('Preferences changed');
        sizes.push(capacity());
      }
      // Advance without drawing. Old Home requests used to keep decoding
      // under Guestbook, even when neither canvas needed another frame.
      const state = cartigan.app.state();
      if (!cartigan.app.in_guestbook()) throw Error('Guestbook was not open');
      for (let i = 0; i < 64; i++) cartigan.app.advance(cartigan.now());
      if (cartigan.app.state() !== state || cartigan.app.prefs() !== original)
        throw Error('Idle Guestbook changed');
      return {sizes, idle:capacity(), transfers:window.transfers, changed};
    });
    console.log('Wasm bytes at startup and six recoveries, skin transfers', JSON.stringify(results));
    await page.keyboard.press('a');
    const state=await page.evaluate(()=>cartigan.app.state());
    console.log(state);
    assert.equal(state,'Collection|140|Midnight Tactics');
    assert.equal(await page.evaluate(()=>cartigan.app.in_guestbook()), false);
    assert.deepEqual(errors,[]);
    assert.ok(results.transfers.rows >= 7 * 3704, 'Missing skin uploads');
    assert.ok(results.transfers.largest <= 1024 * 1024, 'Skin strip exceeded 1 MiB');
    const [initial, ...rest] = results.sizes;
    assert.ok(Math.max(...rest) - initial < 8 * 1024 * 1024, 'Large heap growth on restore');
    assert.equal(results.idle, rest.at(-1), 'Wasm grew under the stationary Guestbook');
  } finally { await browser.close(); }
})().catch(e=>{console.error(e);process.exitCode=1;});
