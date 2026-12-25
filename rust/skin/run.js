const {chromium} = require('playwright');
const fs = require('fs');
const path = require('path');
const B = require('./bake.js');

const DIES = {standard: '3DS', switch: 'Switch', advance: 'GBA', ds: 'NDS', disc: 'PS2'};

(async () => {
  const browser = await chromium.launch({args: ['--use-angle=swiftshader', '--force-color-profile=srgb']});
  const stage = await B.open(browser);
  const {page, frames} = stage;
  await frames.stage.evaluate(() => {
    const show = window.showHero;
    window.showHero = data => { window.__data = data; if (!window.__held) show(data); };
    window.__show = show;
  });
  const theme = wallpaper => Promise.all(Object.values(frames).map(f => f.evaluate(wallpaper => {
    const d = window.__data || window.parent.frames[0].__data || {};
    Themes.apply({Light: 'Mint Waves', Dark: 'Night Glass', AMOLED: 'Graphite'}[wallpaper], '', wallpaper, true, '', d.dim, d.wallCompat, d);
  }, wallpaper)));
  const rect = (handle, grow = [0, 0, 0, 0]) => handle.evaluate((e, g) => {
    const r = e.getBoundingClientRect();
    return {x: r.x - g[0], y: r.y - g[1], w: r.width + g[0] + g[2], h: r.height + g[1] + g[3]};
  }, grow);
  // Snapping to whole pixels of the capture keeps the edges sharp.
  const snap = b => { const x = Math.floor(b.x), y = Math.floor(b.y); return {x, y, w: Math.ceil(b.x + b.w) - x, h: Math.ceil(b.y + b.h) - y}; };
  const sprite = async (name, frame, selector, mode, grow, {tint, skip = [], index = 0, flat = true} = {}) => {
    const handle = (await frame.$$(selector))[index];
    if (!handle) return console.log('missing', name);
    await handle.evaluate((e, skip) => skip.forEach(s => e.querySelectorAll(s).forEach(x => { x.dataset.skip = ''; })), skip);
    await B.isolate(stage, frame, flat);
    const at = await rect(handle), box = snap(await rect(handle, grow));
    let picture;
    if (tint) {
      await tint(handle, '#000000');
      const black = await B.shot(stage, frame, handle, mode, box);
      await tint(handle, '#ffffff');
      picture = B.tinted(black, await B.shot(stage, frame, handle, mode, box));
    } else picture = await B.shot(stage, frame, handle, mode, box);
    await B.restore(stage, frame);
    await handle.evaluate(e => e.querySelectorAll('[data-skip]').forEach(x => delete x.dataset.skip));
    B.pictures.push({name, ...picture, x: box.x - at.x, y: box.y - at.y, cw: box.w, ch: box.h});
  };
  const lower = async () => {
    const grid = frames.grid;
    const tint = (e, color) => e.evaluate((e, color) => e.closest('.ld-folder').style.setProperty('--tint', color), color);
    for (const [tone, wallpaper] of [['light', 'Light'], ['dark', 'Dark'], ['black', 'AMOLED']]) {
      await theme(wallpaper);
      await page.waitForTimeout(700);
      const look = (frame, list) => frame.evaluate(list => list.map(([s, p]) => {
        const e = document.querySelector(s); if (!e) return s + ' missing';
        const c = getComputedStyle(e, p || null);
        return `${s}${p || ''} col=${c.color} bg=${c.backgroundColor} ${c.backgroundImage.slice(0, 160)} sh=${c.boxShadow} bd=${c.borderColor} ts=${c.textShadow}`;
      }), list);
      console.log(tone, (await look(frames.grid, [['.ld-folder.chosen .ld-caption'], ['.ld-folder:not(.chosen) .ld-caption'], ['.ld-pocket b'], ['.ld-tools', '::before'], ['.ld-tool'], ['.ld-samples i']])).join('\n'));
      console.log(tone, (await look(frames.stage, [['#day'], ['.readings'], ['#now'], ['#charge', '::after'], ['#name'], ['#subtitle'], ['#subtitle', '::before'], ['.plaque']])).join('\n'));
      if (tone === 'light') {
        await sprite('folder_back', grid, '.ld-folder:not(.chosen) .ld-file', 'all', [4, 8, 4, 8], {tint, skip: ['.ld-samples', '.ld-pocket']});
        await sprite('folder_pocket', grid, '.ld-folder:not(.chosen) .ld-pocket', 'all', [4, 2, 4, 8], {tint, skip: ['.ld-badge', 'b']});
        await sprite('dash', frames.stage, '#subtitle', 'before', [40, 0, 0, 0]);
      }
      await sprite('focus_' + tone, grid, '.ld-folder.chosen .ld-file', 'pseudo', [12, 24, 12, 14]);
      if (tone === 'light') for (let i = 0; i < 4; i++) await sprite('dock_' + ['profile', 'music', 'browser', 'trophies'][i], grid, '.home-ribbon button', 'all', [2, 2, 2, 2], {index: i, flat: false});
      await sprite('ground_' + tone, frames.stage, '#ground', 'all', [12, 8, 12, 8]);
    }
    await theme('Light');
    await page.waitForTimeout(500);
    await grid.evaluate(() => document.querySelector('.ld-folder.chosen').click());
    await page.waitForTimeout(2500);
    const poses = await grid.evaluate(() => ['.chosen', ':not(.chosen)'].map(s => {
      const cart = document.querySelector('.ld-slot' + s + ' .ld-cart'), mesh = cart.querySelector('.case-mesh'), c = getComputedStyle(cart), m = getComputedStyle(mesh);
      return {cart: c.transform, cartOrigin: c.transformOrigin, mesh: m.transform, meshOrigin: m.transformOrigin, persp: [c.perspective, c.perspectiveOrigin, getComputedStyle(cart.parentElement).perspective, m.perspective], solid: c.transformStyle};
    }));
    console.log(JSON.stringify(poses));
    await B.model(stage, grid, 'tile', '.ld-slot:not(.chosen) .case-mesh', null, ['.ld-label b', '.ld-cover']);
    B.models.tile.poses = poses;
  };
  // The player passport and the music room, on both screens.
  const rooms = async () => {
    const {grid, stage: top} = frames, click = (selector, index = 0) => grid.evaluate(([s, i]) => document.querySelectorAll(s)[i].click(), [selector, index]);
    await click('.home-ribbon button', 0);
    await page.waitForTimeout(1500);
    await sprite('medal_bezel', top, '.pp-bezel', 'all', [28, 28, 28, 34], {skip: ['.pp-lens', '.pp-pin']});
    await sprite('medal_glass', top, '.pp-lens', 'pseudo', [0, 0, 0, 0], {skip: ['img']});
    await sprite('medal_pin', top, '.pp-pin', 'all', [8, 4, 8, 12]);
    for (const star of ['sun', 'ice', 'snow', 'lemon']) await sprite('star_' + star, top, '.pp-' + star, 'all', [3, 3, 3, 5]);
    await sprite('pass', grid, '.player-pass', 'all', [6, 4, 6, 8], {skip: ['.player-ribbon', '.player-face', '.player-name', '.player-caption']});
    await sprite('pass_face', grid, '.player-face', 'all', [14, 8, 14, 20], {skip: ['svg']});
    // The parts of a portrait, white where they take a color.
    const looks = [...[0, 1, 2, 3, 4, 5].map(i => ['hair', [0, 0, i, 0, 0, 4]]), ...[0, 1, 2, 3].map(i => ['mood', [0, 0, 5, 0, i, 4]]), ...[0, 1, 2, 3].map(i => ['extra', [0, 0, 5, 0, 0, i]]), ['base', [0, 0, 5, 0, 0, 4]], ['skin', [0, 0, 5, 0, 0, 4]], ['buns', [0, 0, 4, 0, 0, 4]]];
    const parts = await grid.evaluate(looks => looks.map(([kind, style]) => {
      const svg = new DOMParser().parseFromString(decodeURIComponent(Social.portrait(style).src.split(',').slice(1).join(',')), 'image/svg+xml').documentElement;
      const all = [...svg.children], buns = all.findIndex(e => e.tagName === 'g' && e.children.length === 2 && e.querySelector('circle[r="16"]')), at = buns < 0 ? 5 : 6;
      // The backdrop, light, stars, body and collar, then the head, hair and expression.
      const keep = {base: all.slice(1, 5), buns: [all[buns]], skin: [all[at]], hair: [all[at + 1]], mood: [all[at + 2]], extra: all.slice(at + 3)}[kind];
      if (/hair|skin|buns/.test(kind)) keep.forEach(e => e.setAttribute('fill', '#fff'));
      svg.replaceChildren(...keep);
      return [kind === 'base' || kind === 'skin' || kind === 'buns' ? kind : kind + style[{hair: 2, mood: 4, extra: 5}[kind]], svg.outerHTML];
    }), looks);
    const face = await browser.newPage({viewport: {width: 640, height: 640}});
    for (const [name, svg] of parts) {
      await face.setContent(`<style>body{margin:0}svg{display:block;width:480px;height:480px;clip-path:circle(50%)}</style>${svg}`);
      const whole = B.premultiply(B.decode(await face.screenshot({omitBackground: true, clip: {x: 0, y: 0, width: 480, height: 480}})));
      let [l, t, r, b] = [480, 480, 0, 0];
      for (let y = 0; y < 480; y++) for (let x = 0; x < 480; x++) if (whole.data[(y * 480 + x) * 4 + 3]) { l = Math.min(l, x); t = Math.min(t, y); r = Math.max(r, x + 1); b = Math.max(b, y + 1); }
      if (r <= l) { console.log('empty', name); continue; }
      const w = r - l, h = b - t, data = Buffer.alloc(w * h * 4);
      for (let y = 0; y < h; y++) whole.data.copy(data, y * w * 4, ((t + y) * 480 + l) * 4, ((t + y) * 480 + r) * 4);
      B.pictures.push({name: 'face_' + name, w, h, data, x: l / 4, y: t / 4, cw: w / 4, ch: h / 4});
    }
    await page.keyboard.press('Escape');
    await page.waitForTimeout(800);
    await click('.home-ribbon button', 1);
    await page.waitForTimeout(1500);
    for (const track of [0, 1, 2]) {
      await click('.mr-line:nth-of-type(' + (track + 1) + ') button', 0);
      await page.waitForTimeout(900);
      // Its print has turns of its own, which a flat capture would lose.
      const print = await top.evaluate(() => [document.querySelector('.rec-frame').getAttribute('style'), document.querySelector('.rec-jacket svg').outerHTML]);
      await face.setContent(`<style>body{margin:0}svg{display:block;width:603px;height:603px}</style><div style="${print[0]}">${print[1]}</div>`);
      B.pictures.push({name: 'sleeve' + track, ...B.premultiply(B.decode(await face.screenshot({omitBackground: true, clip: {x: 0, y: 0, width: 603, height: 603}}))), x: 0, y: 0, cw: 201, ch: 201});
      await sprite('sleeve_side' + track, top, '.rec-binding', 'all', [0, 0, 0, 0]);
      await sprite('record_label' + track, top, '.rec-label', 'all', [3, 3, 3, 3]);
      await sprite('sleeve_small' + track, grid, '.mr-art', 'all', [0, 6, 0, 12], {flat: false});
    }
    await sprite('sleeve_edge', top, '.rec-seam.bottom', 'all', [0, 0, 0, 0]);
    await sprite('sleeve_back', top, '.rec-pocket', 'all', [0, 0, 0, 0]);
    await sprite('record_rim', top, '.rec-vinyl span', 'all', [0, 0, 0, 0], {index: 9});
    await sprite('record_shine', top, '.rec-disc', 'after', [0, 0, 0, 0]);
    await B.style(top, 'gloss', '.rec-disc::after{content:none!important}');
    await sprite('record', top, '.rec-disc', 'all', [0, 0, 0, 0], {skip: ['.rec-label']});
    await B.style(top, 'gloss', '');
    await face.close();
    await page.keyboard.press('Escape');
    await page.waitForTimeout(800);
  };
  const icons = async () => {
    const source = fs.readFileSync(path.join(process.env.R370 || '/tmp/r370/Cartigan', 'app/src/main/assets/ui.js'), 'utf8');
    const cut = (from, to) => { const i = source.indexOf(from); return source.slice(i + from.length, source.indexOf(to, i)); };
    const lines = new Function('return {' + cut('const paths={', '\n  };') + '}')();
    const solid = new Function('return {' + cut('const pocketGlyphs={', '\n  };') + '}')();
    const big = {};
    for (const kind of ['three', 'all']) {
      const i = source.indexOf(kind === 'three' ? 'data-pocket="three"' : 'if (kind === "all")');
      big[kind] = /<path d="([^"]+)"/.exec(source.slice(i))[1];
    }
    const extra = {
      user: 'M12 3.5a4.5 4.5 0 1 1-.01 0M4 21c0-9 16-9 16 0', music: 'M9 18V6l11-3v12M9 18a3 3 0 1 1-6 0 3 3 0 1 1 6 0M20 15a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
      down: 'M5 9l7 7 7-7', check: 'M4 12l6 6L21 6', note: 'M6 3h9l4 4v14H6ZM9 11h7M9 15h7', flip: 'M4 12a8 8 0 0 1 14-5l2 2m0-6v6h-6M20 12a8 8 0 0 1-14 5l-2-2m0 6v-6h6',
      volume_down: 'M3 9h4l5-4v14l-5-4H3ZM16 12h5', volume_up: 'M3 9h4l5-4v14l-5-4H3ZM16 12h5M18.500 9.500v5', eject: 'M12 4 21 14H3ZM4 19h16', moon: 'M20 14.500A8.500 8.500 0 1 1 9.500 4 7 7 0 0 0 20 14.500Z',
      palette: 'M12 3a9 9 0 1 0 0 18q2.500 0 2-2.500t1.500-2.500H18q3 0 3-4a9 9 0 0 0-9-9ZM7.500 11h.1M10 7.500h.1M14.500 7.500h.1M17 11h.1', plus: 'M12 5v14M5 12h14',
      previous: 'M6 5v14m13-14L9 12l10 7z', forward: 'M18 5v14M5 5l10 7-10 7z', stop: 'M6 6h12v12H6z', go: 'M6 4l13 8-13 8z',
      shuffle: 'M3 6h2.500c5 0 7 12 12 12H21m-3-3 3 3-3 3M3 18h2.500q2 0 4-3m5-6q1.800-3 4-3H21m-3-3 3 3-3 3', heart: 'M12 20C6 15 2 12 2 8a5 5 0 0 1 10-1A5 5 0 0 1 22 8c0 4-4 7-10 12Z',
      playlist: 'M3 5h12M3 10h9M3 15h6m11 1V6h2m-2 10a3.600 3.600 0 1 1-7.200 0 3.600 3.600 0 1 1 7.200 0', record: 'M12 2a10 10 0 1 1 0 20 10 10 0 1 1 0-20m0 7a3 3 0 1 1 0 6 3 3 0 1 1 0-6',
      remove: 'M6 6l12 12M18 6 6 18', up: 'M5 15l7-7 7 7', sleep: 'M20 14A9 9 0 0 1 10 3a9.250 9.250 0 1 0 10 11ZM15 4h6l-6 6h6', star: 'M12 2l2.800 7.200L22 12l-7.200 2.800L12 22l-2.800-7.200L2 12l7.200-2.800z',
      speaker: 'M3 9h4l5-5v16l-5-5H3zm13-1q4 4 0 8m3-11q6 7 0 14'};
    const sheet = await browser.newPage({viewport: {width: 1600, height: 1400}, deviceScaleFactor: 1});
    const all = [];
    for (const [name, d] of Object.entries({...solid, ...big})) all.push(['pocket_' + name.replace(/-/g, '_'), 144, `<svg viewBox="${big[name] ? '0 0 40 40' : '0 0 24 24'}" width="144" height="144" fill="#fff" fill-rule="evenodd"><path d="${d}"/></svg>`]);
    for (const [name, d] of Object.entries({...lines, ...extra})) all.push(['line_' + name, 84, `<svg viewBox="0 0 24 24" width="84" height="84" fill="none" stroke="#fff" stroke-width="2.1" stroke-linejoin="round" stroke-linecap="round"><path ${/^(previous|forward|stop|go)$/.test(name) ? 'fill="#fff" ' : ''}d="${d}"/></svg>`]);
    await sheet.setContent('<style>body{margin:0;display:flex;flex-wrap:wrap;gap:4px;align-content:start}svg{display:block}</style>' + all.map(a => a[2]).join(''));
    const boxes = await sheet.$$eval('svg', l => l.map(e => { const r = e.getBoundingClientRect(); return {x: r.x, y: r.y, w: r.width, h: r.height}; }));
    const whole = B.premultiply(B.decode(await sheet.screenshot({omitBackground: true})));
    all.forEach(([name, size], i) => {
      const data = Buffer.alloc(size * size * 4);
      for (let y = 0; y < size; y++) whole.data.copy(data, y * size * 4, ((boxes[i].y + y) * whole.w + boxes[i].x) * 4, ((boxes[i].y + y) * whole.w + boxes[i].x + size) * 4);
      B.pictures.push({name, w: size, h: size, data, x: 0, y: 0, cw: size / 3, ch: size / 3});
    });
    // The brand mark on the box of all games.
    const mark = await browser.newPage({viewport: {width: 160, height: 160}});
    const brand = fs.readFileSync(path.join(process.env.R370 || '/tmp/r370/Cartigan', 'app/src/main/assets/brand.webp')).toString('base64');
    await mark.setContent(`<body style="margin:0"><img style="filter:brightness(0) invert(1);width:160px;height:160px" src="data:image/webp;base64,${brand}">`);
    await mark.waitForTimeout(200);
    B.pictures.push({name: 'brand', ...B.premultiply(B.decode(await mark.screenshot({omitBackground: true}))), x: 0, y: 0, cw: 53, ch: 53});
  };
  await rooms();
  for (const p of B.pictures) p.upper = /^(medal|star_|sleeve(?!_small)|record)/.test(p.name);
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowLeft');
  await page.waitForTimeout(1200);
  const tint = (root, color) => root.evaluate((e, color) => e.style.setProperty('--cloth', color), color);
  await B.model(stage, frames.stage, 'folio', '#object .folio', tint, ['.pocket > img', '.pocket > svg', '.inserts img', '.inserts b']);

  await sprite('cards', frames.stage, '#subtitle', 'before', [0, 0, 0, 0]);
  for (const [die, system] of Object.entries(DIES)) {
    await frames.stage.evaluate(system => { window.__held = true; window.__show({...window.__data, folder: false, hubKey: '', title: 'Alpine Rush', system, id: 'bake-' + system, spin: false}); }, system);
    await page.waitForTimeout(900);
    await B.style(frames.stage, 'gloss', '.ld-label::before,.ld-label::after{content:none!important}');
    await B.model(stage, frames.stage, die, '#object .game-pack', null, ['.ld-label b', '.ld-cover', '.pack-code']);
    await B.style(frames.stage, 'gloss', '');
    const label = await frames.stage.evaluate(() => {
      const css = document.createElement('style');
      css.textContent = '*{transform:none!important;scale:none!important;perspective:none!important;animation:none!important}';
      document.head.append(css);
      const root = document.querySelector('#object .game-pack'), r = s => { const q = root.querySelector(s).getBoundingClientRect(); return {x: q.x, y: q.y, w: q.width, h: q.height}; };
      const c = s => getComputedStyle(root.querySelector(s));
      const out = {cart: r('.ld-cart'), label: r('.ld-label'), strip: r('.ld-label b'), cover: r('.ld-cover'), radius: c('.ld-label').borderRadius,
        stripBg: c('.ld-label b').background, ink: c('.ld-label b').color, icon: r('.ld-label b svg'), text: r('.ld-label b span'), font: c('.ld-label b').font, img: c('.ld-cover img').objectFit, clip: c('.ld-label').clipPath};
      css.remove();
      return out;
    });
    await B.isolate(stage, frames.stage);
    await B.style(frames.stage, 'gloss', '.ld-label::before{content:none!important}');
    const handle = await frames.stage.$('#object .ld-label');
    const picture = await B.shot(stage, frames.stage, handle, 'after', label.label);
    await B.restore(stage, frames.stage);
    await B.style(frames.stage, 'gloss', '');
    B.models[die].label = label;
    B.models[die].gloss = picture;
    console.log(die, JSON.stringify(label));
  }
  await lower();
  await icons();
  await browser.close();
  require('./pack.js')(B);
})();
