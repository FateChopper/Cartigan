// Opens the page in Chromium and tries everything on it. Needs Playwright. Run it as: node check.js
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), http = require('http'), assert = require('assert');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.webp': 'image/webp', '.jpg': 'image/jpeg', '.mp4': 'video/mp4', '.woff2': 'font/woff2' };
const server = http.createServer((request, response) => {
  const file = path.join(__dirname, '..', path.normalize(new URL(request.url, 'http://x').pathname.replace(/\/$/, '/index.html')));
  if (!fs.existsSync(file)) return response.writeHead(404).end();
  response.writeHead(200, { 'content-type': TYPES[path.extname(file)] || 'text/plain' });
  response.end(fs.readFileSync(file));
});

(async () => {
  await new Promise(done => server.listen(0, done));
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  let failed = 0;
  // node check.js phone runs only the checks with that word in their name.
  const test = async (name, options, run) => {
    if (process.argv[2] && !name.includes(process.argv[2])) return;
    const context = await browser.newContext({ viewport: { width: 1200, height: 760 }, ...options });
    const page = await context.newPage(), problems = [];
    page.on('pageerror', error => problems.push(error.message));
    page.on('console', line => line.type() === 'error' && problems.push(line.text()));
    page.state = () => page.evaluate(() => { const s = cartigan.state(); return { ...s, app: s.app.split('|') }; });
    page.until = (run, arg, timeout = 15000) => page.waitForFunction(run, arg, { timeout });
    page.ready = async () => { await page.goto(`http://localhost:${server.address().port}/`); await page.until(() => window.cartigan, null, 45000); };
    try { await run(page); if (!page.expected) assert.deepEqual(problems, []); console.log('ok  ', name); }
    catch (error) { failed++; console.log(await page.evaluate(() => window.cartigan && [JSON.stringify(cartigan.state()), cartigan.app.selected(), scrollY]).catch(() => ''));console.log('FAIL', name, '\n    ', String(error.stack).split('\n').slice(0, 9).join('\n     ')); }
    await context.close();
  };
  // Four pages at a time, because each one draws the app without a graphics chip.
  const tests = [
    ['keyboard: open, choose, close, leave', {}, async page => {
      await page.ready();
      await page.focus('#lower');
      await page.click('#again');
      await page.focus('#lower');
      // The last game comes first, and all games are below it.
      await page.keyboard.press('ArrowDown');
      await page.keyboard.press('Enter');
      assert.equal((await page.state()).mine, true);
      assert.equal((await page.state()).script, 0);
      await page.until(() => cartigan.state().app.startsWith('Collection'));
      const before = (await page.state()).app[2];
      await page.keyboard.press('ArrowRight');
      assert.notEqual((await page.state()).app[2], before);
      await page.until(() => document.getElementById('said').textContent);
      await page.keyboard.press('Escape');
      await page.until(() => cartigan.state().app.startsWith('Home'));
      await page.keyboard.press('Tab');
      assert.notEqual(await page.evaluate(() => document.activeElement.id), 'lower');
    }],
    ['mouse: folder, start, Home, start over', {}, async page => {
      await page.ready();
      await page.locator('#lower').scrollIntoViewIfNeeded();
      await page.click('#again');
      await page.waitForTimeout(600);
      const at = await page.locator('#lower').boundingBox();
      const tap = () => page.mouse.click(at.x + at.width * .14, at.y + at.height * .66);
      await tap();
      await page.waitForTimeout(900);
      // The tour may have moved on just before. Then the first tap only chooses the folder.
      if (await page.evaluate(() => cartigan.state().app.startsWith('Home'))) await tap();
      await page.until(() => cartigan.state().app.startsWith('Collection'));
      await page.waitForTimeout(900);
      await page.click('[data-key=A]');
      await page.until(() => cartigan.state().app.startsWith('Playing'));
      await page.click('[data-key=Home]');
      await page.until(() => cartigan.state().app.startsWith('Paused'));
      await page.click('#again');
      await page.until(() => cartigan.state().app.startsWith('Home') && !cartigan.state().mine);
      await page.click('#sound');
      assert.equal((await page.state()).sound, true);
    }],
    ['themes: page and app change together and stay', {}, async page => {
      await page.ready();
      for (const [name, label] of [['Dark', 'Dark'], ['AMOLED', 'Black']]) {
        await page.locator('.looks label', { hasText: label }).click();
        assert.equal(await page.evaluate(() => document.documentElement.dataset.look), name);
        await page.locator('#live').scrollIntoViewIfNeeded();
        await page.until(name => cartigan.app.shown_theme() === name, name);
      }
      await page.reload(); await page.until(() => window.cartigan);
      assert.equal(await page.evaluate(() => cartigan.app.shown_theme()), 'AMOLED');
      // The landscapes in view become night pictures and stay so.
      await page.until(() => document.querySelector('#hero .world').dataset.air === 'black');
      assert(await page.evaluate(() => [...document.querySelectorAll('[data-world]:not([data-world=neon]) > .world img')].every(i => i.getAttribute('src').endsWith('-black.webp'))));
    }],
    ['scrolling: nothing sticks, and recordings play only in view', {}, async page => {
      await page.ready();
      const stuck = await page.evaluate(() => [...document.querySelectorAll('body *')].filter(el => ['sticky', 'fixed'].includes(getComputedStyle(el).position) && !el.closest('dialog')).length);
      assert.equal(stuck, 0);
      for (const clip of ['browse', 'insert', 'cart', 'disc', 'grid', 'looks', 'story', 'pause', 'you', 'shots', 'music', 'charge']) {
        await page.locator(`[data-clip=${clip}]`).evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await page.until(clip => [...document.querySelectorAll(`[data-clip=${clip}] video`)].every(v => !v.paused && v.currentTime > .1), clip);
      }
      await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }));
      await page.until(() => [...document.querySelectorAll('[data-clip] video')].every(v => v.paused));
    }],
    ['pause and film', {}, async page => {
      await page.ready();
      await page.click('#motion');
      await page.locator('#live').scrollIntoViewIfNeeded();
      const { time } = await page.state();
      await page.waitForTimeout(500);
      assert.equal((await page.state()).time, time);
      await page.click('#watch');
      await page.until(() => document.querySelector('#film video').currentTime > .2);
      await page.keyboard.press('Escape');
      await page.until(() => !document.getElementById('film').open && document.querySelector('#film video').paused);
    }],
    ['phone and widths', { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true }, async page => {
      await page.ready();
      await page.locator('[data-key=A]').scrollIntoViewIfNeeded();
      await page.tap('#again');
      // The last game comes first, so A starts it.
      await page.tap('[data-key=A]');
      await page.until(() => /^(Ritual|Playing)/.test(cartigan.state().app));
      for (const width of [320, 390, 600, 844, 1100, 1440, 2560, 3840]) {
        await page.setViewportSize({ width, height: 800 });
        const wide = await page.evaluate(() => { scrollBy(200, 0); const x = scrollX; scrollTo(0, scrollY); return [x, document.documentElement.scrollWidth - innerWidth]; });
        assert.deepEqual(wide, [0, 0], `The page is too wide at ${width}`);
      }
    }],
    ['lite phone: few videos at once, and nothing moves by itself', { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true }, async page => {
      await page.ready();
      for (const clip of ['browse', 'insert', 'cart', 'disc', 'grid', 'looks', 'story', 'pause', 'you', 'shots', 'music', 'charge']) {
        await page.locator(`[data-clip=${clip}]`).evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await page.until(clip => [...document.querySelectorAll(`[data-clip=${clip}] video`)].every(v => !v.paused && v.currentTime > .1), clip);
        const [playing, loaded] = await page.evaluate(() => { const all = [...document.querySelectorAll('[data-clip] video')]; return [all.filter(v => !v.paused).length, all.filter(v => v.src).length]; });
        assert.ok(playing <= 2 && loaded <= 6, `${clip}: ${playing} play and ${loaded} are loaded`);
      }
      await page.locator('#get').evaluate(el => el.scrollIntoView({ behavior: 'instant' }));
      await page.until(() => ![...document.querySelectorAll('[data-clip] video')].some(v => v.src));
      assert.equal(await page.evaluate(() => document.querySelectorAll('.land').length + document.getAnimations().filter(a => a.effect.getTiming().iterations === Infinity).length), 0);
    }],
    ['downloads: the links give real files', { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, acceptDownloads: true }, async page => {
      await page.ready();
      for (const [name, least] of [['Download for Android', 8e6], ['Download the app', 8e6], ['Download the trailer, ', 1.5e7]]) {
        const link = page.locator('main a', { hasText: name });
        await link.scrollIntoViewIfNeeded();
        assert.ok((await link.boundingBox()).height >= 44);
        const [file] = await Promise.all([page.waitForEvent('download'), link.tap()]);
        assert.ok(fs.statSync(await file.path()).size > least);
        assert.match(file.suggestedFilename(), /\.(apk|mp4)$/);
      }
    }],
    ['reduced motion', { reducedMotion: 'reduce' }, async page => {
      await page.ready();
      assert.equal((await page.state()).script, 0);
      await page.locator('[data-clip=insert]').scrollIntoViewIfNeeded();
      await page.waitForTimeout(700);
      assert.equal(await page.evaluate(() => [...document.querySelectorAll('[data-clip] video')].every(v => v.paused)), true);
      await page.focus('#lower'); await page.keyboard.press('ArrowDown'); await page.keyboard.press('Enter');
      await page.until(() => cartigan.state().app.startsWith('Collection'));
    }],
    ['other folders: a folder that closes halfway stays in one piece', {}, async page => {
      await page.ready();
      const card = page.locator('#tiles li').nth(1);
      await card.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await page.until(() => document.querySelectorAll('.folder.live canvas').length === 6);
      const at = await card.boundingBox(), open = () => page.evaluate(() => cartigan.state().wall[1]);
      await page.mouse.move(at.x + at.width / 2, at.y + at.height / 2);
      await page.until(() => cartigan.state().wall[1] > 0);
      await page.mouse.move(2, 2);
      // The picture is drawn anew each time, so its edges stay empty. A cut folder would touch them.
      for (let i = 0; i < 6; i++) {
        const edge = await page.evaluate(() => {
          const c = document.querySelectorAll('.folder canvas')[1], p = c.getContext('2d'), sum = d => d.reduce((n, x, i) => n + (i % 4 === 3 ? x : 0), 0);
          return sum(p.getImageData(0, 0, 1, c.height).data) + sum(p.getImageData(c.width - 1, 0, 1, c.height).data);
        });
        assert.equal(edge, 0);
        await page.waitForTimeout(40);
      }
      await page.until(() => cartigan.state().wall[1] === 0);
      assert.equal(await open(), 0);
    }],
    ['nothing goes blank for a moment', {}, async page => {
      // Remembers every canvas that got a new size, which empties it, until something is drawn on it.
      await page.addInitScript(() => {
        const empty = new Set(); window.blanks = []; window.sizes = 0;
        for (const side of ['width', 'height']) {
          const old = Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, side);
          Object.defineProperty(HTMLCanvasElement.prototype, side, { ...old, set(x) { old.set.call(this, x); if (this.isConnected) { empty.add(this); window.sizes++; } } });
        }
        const flat = [CanvasRenderingContext2D, 'drawImage'], solid = [WebGL2RenderingContext, 'drawElements', 'drawElementsInstanced', 'drawArrays', 'drawArraysInstanced'];
        for (const [kind, ...names] of [flat, solid]) for (const name of names) {
          const old = kind.prototype[name];
          kind.prototype[name] = function (...a) { empty.delete(this.canvas); return old.apply(this, a); };
        }
        const after = new MessageChannel();
        after.port1.onmessage = () => { for (const c of empty) window.blanks.push(c.id || c.className || c.parentNode?.className); empty.clear(); };
        const look = () => { requestAnimationFrame(look); after.port2.postMessage(0); };
        requestAnimationFrame(look);
      });
      await page.ready();
      await page.evaluate(() => { window.blanks = []; });
      for (const place of ['#hero', '#play', '#inside', '#get']) {
        await page.locator(place).evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await page.waitForTimeout(3000);
      }
      const { width, height } = page.viewportSize();
      await page.locator('#play').evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await page.setViewportSize({ width: width - 90, height }); await page.waitForTimeout(1500);
      const [blanks, sizes] = await page.evaluate(() => [window.blanks, window.sizes]);
      assert.ok(sizes > 4); assert.deepEqual(blanks, []);
    }],
    ['backgrounds move with the page', {}, async page => {
      await page.ready();
      const where = await page.evaluate(async () => {
        const el = document.querySelector('[data-clip=insert]'), out = [];
        for (const by of [-400, 0, 400]) {
          el.scrollIntoView({ block: 'center', behavior: 'instant' }); scrollBy({ top: by, behavior: 'instant' });
          await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
          const image = el.querySelector('.world img'), area = el.getBoundingClientRect(), half = area.height / 2;
          const p = Math.max(-1, Math.min(1, (innerHeight / 2 - area.top - half) / (innerHeight / 2 + half)));
          out.push([new DOMMatrix(getComputedStyle(image).transform).m42, -.09 * p * image.offsetHeight]);
        }
        return out;
      });
      for (const [is, should] of where) assert.ok(Math.abs(is - should) < 1.5, JSON.stringify(where));
      assert.ok(where[0][0] > where[2][0]);
    }],
    ['no WebGL', {}, async page => {
      await page.addInitScript(() => { const get = HTMLCanvasElement.prototype.getContext; HTMLCanvasElement.prototype.getContext = function (type, ...rest) { return /webgl/.test(type) ? null : get.call(this, type, ...rest); }; });
      await page.goto(`http://localhost:${server.address().port}/`);
      await page.until(() => /can’t run/.test(document.getElementById('note').textContent));
      assert.equal(await page.locator('.keys button:disabled').count(), 8);
      page.expected = true;
    }],
  ];
  await Promise.all([0, 1, 2, 3].map(async () => { while (tests.length) await test(...tests.shift()); }));
  // Alone, because drawing a landscape without a graphics chip keeps the whole computer busy.
  await test(
'landscape: draws, and stays a picture without a graphics chip', { viewport: { width: 700, height: 460 } }, async page => {
      await page.goto(`http://localhost:${server.address().port}/?land`); await page.until(() => window.cartigan, null, 60000);
      await page.until(() => cartigan.land()?.on && cartigan.land().world === 'hills', null, 60000);
      await page.evaluate(() => document.getElementById('play').scrollIntoView({ behavior: 'instant', block: 'center' }));
      await page.until(() => !cartigan.land().on && !document.querySelector('.land'));
      await page.goto(`http://localhost:${server.address().port}/`); await page.until(() => window.cartigan);
      await page.waitForTimeout(1200);
      assert.equal(await page.locator('.land').count(), 0);
    });
  // A browser that doesn't wait for a screen shows whether anything on the page still does.
  const free = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-frame-rate-limit', '--disable-gpu-vsync'] });
  try {
    const page = await free.newPage({ viewport: { width: 800, height: 500 } });
    await page.goto(`http://localhost:${server.address().port}/?fps`); await page.waitForFunction(() => window.cartigan, null, { timeout: 45000 });
    await page.locator('[data-clip=browse]').evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await page.waitForFunction(() => cartigan.state().rate > 150, null, { timeout: 15000 });
    assert.match(await page.locator('.meter').textContent(), /frames a second/);
    console.log('ok   no frame limit:', Math.round(await page.evaluate(() => cartigan.state().rate)), 'frames a second');
  } catch (error) { failed++; console.log('FAIL no frame limit', error.message); }
  await free.close(); await browser.close(); server.close();
  process.exit(failed ? 1 : 0);
})();
