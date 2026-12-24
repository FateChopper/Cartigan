// Turns R370's own interface into pictures and planes that the Rust app draws, so that the
// shapes, colors and light stay exactly as they were.
//
//   node rust/skin/bake.js   (needs Playwright and Chromium, and pngjs from Playwright's copy)
//
// Writes cartigan-ui/skin/page*.png and cartigan-ui/src/skin_data.rs.
const {chromium} = require('playwright');
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const ROOT = path.resolve(__dirname, '../..');
const OUT = path.join(ROOT, 'rust/cartigan-ui');
const SCALE = 3;
const PAGE = 2048;

const pictures = []; // {name, w, h, data (RGBA, premultiplied), cw, ch: size in CSS pixels}
const models = {};

// ---- PNG -------------------------------------------------------------------------------------
function decode(buffer) {
  const w = buffer.readUInt32BE(16), h = buffer.readUInt32BE(20), kind = buffer[25];
  const parts = [];
  for (let at = 8; at < buffer.length;) {
    const size = buffer.readUInt32BE(at), type = buffer.toString('latin1', at + 4, at + 8);
    if (type === 'IDAT') parts.push(buffer.subarray(at + 8, at + 8 + size));
    at += size + 12;
  }
  const raw = zlib.inflateSync(Buffer.concat(parts)), n = kind === 6 ? 4 : 3, line = w * n;
  const out = Buffer.alloc(w * h * 4), row = Buffer.alloc(line), last = Buffer.alloc(line);
  for (let y = 0; y < h; y++) {
    const filter = raw[y * (line + 1)];
    for (let i = 0; i < line; i++) {
      const v = raw[y * (line + 1) + 1 + i], a = i >= n ? row[i - n] : 0, b = last[i], c = i >= n ? last[i - n] : 0;
      let p = 0;
      if (filter === 1) p = a; else if (filter === 2) p = b; else if (filter === 3) p = (a + b) >> 1;
      else if (filter === 4) {
        const q = a + b - c, pa = Math.abs(q - a), pb = Math.abs(q - b), pc = Math.abs(q - c);
        p = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      }
      row[i] = v + p;
    }
    row.copy(last);
    for (let x = 0; x < w; x++) for (let k = 0; k < 4; k++) out[(y * w + x) * 4 + k] = k < n ? row[x * n + k] : 255;
  }
  return {w, h, data: out};
}
const table = Array.from({length: 256}, (_, n) => {
  for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1;
  return n >>> 0;
});
const crc = b => { let c = ~0; for (const v of b) c = table[(c ^ v) & 255] ^ (c >>> 8); return ~c >>> 0; };
function encode({w, h, data}) {
  const lines = [];
  for (let y = 0; y < h; y++) {
    let best = null, score = Infinity;
    for (const f of [0, 1, 2]) {
      const row = Buffer.alloc(w * 4 + 1);
      row[0] = f;
      let sum = 0;
      for (let i = 0; i < w * 4; i++) {
        const at = y * w * 4 + i;
        const v = (data[at] - (f === 1 && i >= 4 ? data[at - 4] : f === 2 && y ? data[at - w * 4] : 0)) & 255;
        row[i + 1] = v; sum += v < 128 ? v : 256 - v;
      }
      if (sum < score) { score = sum; best = row; }
    }
    lines.push(best);
  }
  const chunk = (type, body) => {
    const out = Buffer.alloc(body.length + 12);
    out.writeUInt32BE(body.length); out.write(type, 4, 'latin1'); body.copy(out, 8);
    out.writeUInt32BE(crc(out.subarray(4, body.length + 8)), body.length + 8);
    return out;
  };
  const head = Buffer.alloc(13); head.writeUInt32BE(w); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 6;
  return Buffer.concat([Buffer.from('89504e470d0a1a0a', 'hex'), chunk('IHDR', head),
    chunk('IDAT', zlib.deflateSync(Buffer.concat(lines), {level: 9})), chunk('IEND', Buffer.alloc(0))]);
}
function premultiply(p) {
  for (let i = 0; i < p.data.length; i += 4)
    for (let k = 0; k < 3; k++) p.data[i + k] = Math.round(p.data[i + k] * p.data[i + 3] / 255);
  return p;
}
// Two captures, one with a black and one with a white tint, give what the light adds and how much
// of the tint shows: the upper half holds light (RGB) and tint (A), the lower half the outline.
function tinted(black, white) {
  const {w, h} = black, data = Buffer.alloc(w * h * 8);
  for (let i = 0; i < w * h * 4; i += 4) {
    let gain = 0;
    for (let k = 0; k < 3; k++) { data[i + k] = black.data[i + k]; gain += white.data[i + k] - black.data[i + k]; }
    data[i + 3] = Math.max(0, Math.min(255, Math.round(gain / 3)));
    data.fill(black.data[i + 3], w * h * 4 + i, w * h * 4 + i + 4);
  }
  return {w, h: h * 2, data, tint: true};
}
// A picture that is the same in every column or row only needs one of them.
function collapse(p, half) {
  const at = (x, y) => p.data.readUInt32LE((y * p.w + x) * 4);
  const near = (a, b) => [0, 8, 16, 24].every(s => Math.abs((a >>> s & 255) - (b >>> s & 255)) <= 3);
  let {w, h, data} = p;
  const mid = w >> 1;
  let same = w > 4;
  for (let y = 0; same && y < h; y++) for (let x = 0; x < w; x++) if (!near(at(x, y), at(mid, y))) { same = false; break; }
  if (same) {
    const out = Buffer.alloc(h * 2 * 4);
    for (let y = 0; y < h; y++) for (let x = 0; x < 2; x++) out.writeUInt32LE(at(mid, y), (y * 2 + x) * 4);
    return {...p, w: 2, data: out};
  }
  if (half) return p;
  const my = h >> 1;
  same = h > 4;
  for (let x = 0; same && x < w; x++) for (let y = 0; y < h; y++) if (!near(at(x, y), at(x, my))) { same = false; break; }
  if (same) {
    const out = Buffer.alloc(w * 2 * 4);
    for (let y = 0; y < 2; y++) for (let x = 0; x < w; x++) out.writeUInt32LE(at(x, my), (y * w + x) * 4);
    return {...p, h: 2, data: out};
  }
  return p;
}

/** Parts seldom start on a whole pixel, so the outer lines of a capture are often half empty. Next to
 * another part that shows as a broken line, so they take over the first full line. */
function trim(p) {
  const {w, h: all, data} = p, parts = p.tint ? 2 : 1, h = all / parts, off = p.tint ? w * h * 4 : 0;
  const side = (count, long, at) => {
    if (count < 8 || long < 3) return;
    const line = i => {
      let sum = 0, n = 0;
      for (let j = Math.floor(long * 0.3); j < Math.ceil(long * 0.7); j++, n++) sum += data[off + at(i, j) * 4 + 3];
      return sum / n;
    };
    const full = line(3);
    let first = 0;
    while (first < 3 && line(first) < full * 0.85) first++;
    if (full < 20) return;
    for (let part = 0; part < parts; part++) for (let i = 0; i < first; i++) for (let j = 0; j < long; j++)
      data.writeUInt32LE(data.readUInt32LE((part * w * h + at(first, j)) * 4), (part * w * h + at(i, j)) * 4);
  };
  side(w, h, (i, j) => j * w + i);
  side(w, h, (i, j) => j * w + w - 1 - i);
  side(h, w, (i, j) => i * w + j);
  side(h, w, (i, j) => (h - 1 - i) * w + j);
  return p;
}

/** Fills the corners outside of a round face with the color next to them. The shape cuts them off. */
function square(p) {
  const {w, data} = p, h = p.tint ? p.h / 2 : p.h, off = p.tint ? w * h * 4 : 0, full = (x, y) => data[off + (y * w + x) * 4 + 3] === 255;
  const todo = [];
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (!full(x, y)) {
    // Toward the middle, at 45 degrees while there is room.
    let [sx, sy] = [x, y];
    for (let i = 0; i < 2 * w && !full(sx, sy); i++) { sx += Math.sign((w >> 1) - sx); sy += Math.sign((h >> 1) - sy); }
    if (full(sx, sy)) todo.push([x, y, sx, sy]);
  }
  for (const [x, y, sx, sy] of todo) for (const part of p.tint ? [0, h] : [0])
    data.writeUInt32LE(data.readUInt32LE(((part + sy) * w + sx) * 4), ((part + y) * w + x) * 4);
}

/** Lets a highlight run out at its ends and its lower edge, where R370 cuts it off. */
function melt(p, ends, foot) {
  const {w, data} = p, h = p.tint ? p.h / 2 : p.h, ease = t => { t = Math.min(1, t); return t * t * (3 - 2 * t); };
  for (let y = 0; y < p.h; y++) for (let x = 0; x < w; x++) {
    const by = ease(Math.min(x, w - 1 - x) / ends) * ease((h - 1 - y % h) / foot);
    for (let k = 0; k < 4; k++) data[(y * w + x) * 4 + k] = Math.round(data[(y * w + x) * 4 + k] * by);
  }
}

/** Hidden and plain planes don't need every pixel. */
function shrink(p, by) {
  const half = p.tint ? p.h / 2 : p.h, w = Math.max(1, Math.round(p.w / by)), h = Math.max(1, Math.round(half / by));
  if (p.w <= 4 || half <= 4) return p;
  const parts = p.tint ? 2 : 1, data = Buffer.alloc(w * h * parts * 4);
  for (let part = 0; part < parts; part++) for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) for (let k = 0; k < 4; k++) {
    let sum = 0, n = 0;
    for (let sy = Math.floor(y * half / h); sy < Math.max(Math.floor(y * half / h) + 1, Math.floor((y + 1) * half / h)); sy++)
      for (let sx = Math.floor(x * p.w / w); sx < Math.max(Math.floor(x * p.w / w) + 1, Math.floor((x + 1) * p.w / w)); sx++) { sum += p.data[((part * half + sy) * p.w + sx) * 4 + k]; n++; }
    data[((part * h + y) * w + x) * 4 + k] = Math.round(sum / n);
  }
  return {...p, w, h: h * parts, data};
}

// ---- Capture ---------------------------------------------------------------------------------
const FLAT = `*,*::before,*::after{transform:none!important;translate:none!important;rotate:none!important;
 scale:none!important;perspective:none!important;animation:none!important;transition:none!important}
 html,body{background:none!important;color-scheme:normal!important}`;
const HIDE = `*,*::before,*::after{visibility:hidden!important}
 [data-shot=own],[data-shot=all],[data-shot=all]::before,[data-shot=all]::after,
 [data-shot=all] *,[data-shot=all] *::before,[data-shot=all] *::after,
 [data-shot=pseudo]::before,[data-shot=pseudo]::after,[data-shot=before]::before,[data-shot=after]::after{visibility:visible!important}
 [data-shot] [data-skip],[data-shot] [data-skip] *,[data-shot] [data-skip]::before,[data-shot] [data-skip]::after,
 [data-shot] [data-skip] *::before,[data-shot] [data-skip] *::after{visibility:hidden!important}
 [data-keep]{visibility:visible!important;opacity:1!important;clip-path:none!important;overflow:visible!important}`;

async function open(browser) {
  const page = await browser.newPage({viewport: {width: 1440, height: 900}, deviceScaleFactor: SCALE});
  await page.goto('file://' + path.join(ROOT, 'progress/r370.html'));
  await page.waitForTimeout(4000);
  const frames = {};
  for (const id of ['stage', 'grid']) frames[id] = await (await page.$('#' + id)).contentFrame();
  return {page, frames};
}

async function style(target, id, css) {
  await target.evaluate(([id, css]) => {
    let node = document.getElementById(id);
    if (!css) return node && node.remove();
    if (!node) { node = document.createElement('style'); node.id = id; document.head.append(node); }
    node.textContent = css;
  }, [id, css]);
}

/** Photographs one element by itself. `box` is in the frame's CSS pixels. */
async function shot({page}, frame, handle, mode, box) {
  const host = await frame.frameElement(), outer = await host.boundingBox();
  await handle.evaluate((e, mode) => {
    e.dataset.shot = mode;
  }, mode);
  const picture = await page.screenshot({omitBackground: true, clip:
    {x: outer.x + box.x, y: outer.y + box.y, width: box.w, height: box.h}});
  await handle.evaluate(e => delete e.dataset.shot);
  return premultiply(decode(picture));
}

async function isolate({page, frames}, frame, flat = true) {
  await page.evaluate(id => {
    for (const f of document.querySelectorAll('iframe')) if (f.id === id) {
      f.dataset.keep = '';
      for (let p = f.parentElement; p; p = p.parentElement) p.dataset.keep = '';
    }
  }, Object.keys(frames).find(id => frames[id] === frame));
  const clear = `*,*::before,*::after{box-shadow:none!important;background:none!important;border-color:transparent!important;filter:none!important;backdrop-filter:none!important}
   #stage,#grid{border-radius:0!important}`;
  await style(page, 'bake', HIDE + FLAT + clear);
  await style(frame, 'bake', HIDE);
  await style(frame, 'flat', flat ? FLAT : '*,*::before,*::after{animation:none!important;transition:none!important} html,body{background:none!important}');
}
async function restore({page}, frame) {
  await style(page, 'bake', '');
  await style(frame, 'bake', '');
  await style(frame, 'flat', '');
}

/** Finds every flat plane of a 3D model with its place in the model. */
function planes(root) {
  const list = [], tree = [];
  const nodes = [root, ...root.querySelectorAll('*')];
  // Transforms first, then the untransformed layout.
  const info = new Map(nodes.map(e => {
    const c = getComputedStyle(e), pseudo = {};
    for (const p of ['before', 'after']) {
      const s = getComputedStyle(e, '::' + p);
      if (s.content === 'none' || s.content === 'normal' || s.display === 'none' || s.opacity === '0') continue;
      pseudo[p] = {t: s.transform, o: s.transformOrigin, l: parseFloat(s.left), y: parseFloat(s.top),
        w: parseFloat(s.width), h: parseFloat(s.height), box: s.boxSizing,
        b: parseFloat(s.borderLeftWidth) || 0, cull: s.backfaceVisibility === 'hidden'};
    }
    return [e, {t: e === root ? 'none' : c.transform, o: c.transformOrigin, solid: c.transformStyle === 'preserve-3d',
      cull: c.backfaceVisibility === 'hidden', b: [parseFloat(c.borderLeftWidth) || 0, parseFloat(c.borderTopWidth) || 0],
      paint: c.backgroundImage !== 'none' || c.backgroundColor !== 'rgba(0, 0, 0, 0)' || c.boxShadow !== 'none', pseudo}];
  }));
  const css = document.createElement('style');
  css.textContent = '*,*::before,*::after{transform:none!important;translate:none!important;rotate:none!important;scale:none!important;perspective:none!important;animation:none!important}';
  document.head.append(css);
  const rects = new Map(nodes.map(e => { const r = e.getBoundingClientRect(); return [e, {x: r.x, y: r.y, w: r.width, h: r.height}]; }));
  css.remove();
  const about = (matrix, t, origin, x, y) => {
    const [ox, oy, oz] = origin.split(' ').map(parseFloat);
    return matrix.translate(x + ox, y + oy, oz || 0).multiply(new DOMMatrix(t === 'none' ? '' : t)).translate(-ox, -oy, -(oz || 0));
  };
  const r0 = rects.get(root);
  let id = (window.__planes ||= []).length;
  const add = (e, mode, matrix, box, cull, flat) => {
    (window.__planes ||= [])[id] = e;
    // A moulded part is drawn as one solid piece: how round it is, and how deep down to its back.
    let mould;
    if (e.matches('.mould-front')) {
      const depth = [e, e.parentElement.querySelector(':scope > .mould-back')].map(x => new DOMMatrix(getComputedStyle(x).transform).m43);
      mould = {radius: parseFloat(getComputedStyle(e).borderTopLeftRadius), depth: depth[0] - depth[1]};
    }
    list.push({id: id++, mode, mould, m: Array.from(matrix.toFloat32Array()), box, cull, flat,
      name: (e.getAttribute('class') || e.tagName.toLowerCase()).split(' ').pop()});
  };
  const walk = (e, parent, px, py) => {
    const i = info.get(e), r = rects.get(e);
    // The bent corners hang on a point without a size of its own.
    if (e.hidden || !(r.w && r.h || i.solid && e.matches('.case-bend'))) return;
    const m = about(parent, i.t, i.o, r.x - px, r.y - py);
    if (!i.solid) return add(e, 'all', m, r, i.cull, true);
    const moulded = [...e.children].some(c => c.classList.contains('mould-front'));
    if (i.paint && !moulded && !e.matches('.ld-model')) add(e, 'own', m, r, i.cull);
    for (const [name, p] of Object.entries(i.pseudo)) {
      const w = p.w + (p.box === 'border-box' ? 0 : 2 * p.b), h = p.h + (p.box === 'border-box' ? 0 : 2 * p.b);
      const x = i.b[0] + p.l, y = i.b[1] + p.y;
      add(e, name, about(m, p.t, p.o, x, y), {x: r.x + x, y: r.y + y, w, h}, p.cull);
    }
    for (const c of e.children) walk(c, m, r.x, r.y);
  };
  walk(root, new DOMMatrix(), r0.x, r0.y);
  return {list, w: r0.w, h: r0.h, origin: getComputedStyle(root).transformOrigin.split(' ').map(parseFloat)};
}

async function model(stage, frame, name, selector, tints, skip) {
  const root = await frame.$(selector);
  await root.evaluate((root, skip) => { for (const s of skip) for (const e of root.querySelectorAll(s)) e.dataset.skip = ''; }, skip);
  const found = await root.evaluate(planes);
  await isolate(stage, frame);
  const out = [];
  for (const plane of found.list) {
    // The rim goes with the front.
    if (plane.name === 'mould-edge') continue;
    // A plane id moves to the last plane of an element, so look the element up by any of them.
    const handle = await frame.evaluateHandle(id => window.__planes[id], plane.id);
    if (await handle.evaluate(e => e.closest('[data-skip]') !== null)) { out.push({...plane, picture: null}); continue; }
    const {box} = plane;
    const take = async (handle, mode, box) => {
      if (!tints) return shot(stage, frame, handle, mode, box);
      await tints(root, '#000000');
      const black = await shot(stage, frame, handle, mode, box);
      await tints(root, '#ffffff');
      const both = tinted(black, await shot(stage, frame, handle, mode, box));
      const gains = Array.from({length: both.w * both.h / 2}, (_, i) => both.data[i * 4 + 3]);
      return Math.max(...gains.filter((_, i) => i % 7 === 0)) < 3 ? black : both;
    };
    let picture = await take(handle, plane.mode, box);
    // The faces of a game have a shape of their own.
    if (!/^ld-/.test(plane.name)) trim(picture);
    if (/^mould-(front|back)$/.test(plane.name)) square(picture);
    if (plane.name === 'pocket' && plane.mode === 'before') melt(picture, 36, 5);
    let any = false;
    for (let i = 3; i < picture.data.length; i += 4) if (picture.data[i] > 2) { any = true; break; }
    if (!any) continue;
    const by = plane.name === 'ld-rim' ? 6 : /mould-back|mould-edge|pack-|^i$|^other$|gusset|cover-back|spine/.test(plane.name) || plane.mode === 'before' && plane.name === 'span' ? 2 : 1;
    picture = collapse(picture, picture.tint);
    let rim;
    if (plane.mould) {
      // The rim without the light that depends on where it faces. The longest edge is on top.
      const edge = await handle.evaluateHandle(e => [...e.parentElement.querySelectorAll(':scope > .mould-edge')].pop());
      await edge.evaluate(e => { e.dataset.light = e.style.getPropertyValue('--facet-light'); e.style.setProperty('--facet-light', 'transparent'); });
      const r = await edge.evaluate(e => { const r = e.getBoundingClientRect(); return {x: r.x, y: r.y, w: r.width, h: r.height}; });
      rim = trim(await take(edge, 'own', r));
      rim = collapse(rim, rim.tint);
      await edge.evaluate(e => e.style.setProperty('--facet-light', e.dataset.light));
    }
    out.push({...plane, picture: by > 1 ? shrink(picture, by) : picture, rim});
  }
  await restore(stage, frame);
  models[name] = {w: found.w, h: found.h, origin: found.origin, planes: out};
  console.log(name, found.w.toFixed(1), found.h.toFixed(1), out.length, 'planes');
}

module.exports = {pictures, models, open, style, shot, isolate, restore, planes, model, encode, decode, collapse, tinted, premultiply, SCALE, PAGE, OUT, ROOT};
if (require.main === module) require('./run.js');
