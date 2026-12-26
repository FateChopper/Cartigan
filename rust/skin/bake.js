// Turns R370's own interface into pictures that the Rust app draws, so that the shapes, colors and
// light stay exactly as they were.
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
// Folders fill much more of the Thor's lower screen than they did in R370.
const FINE = 6;
const PAGE = 2048;

const pictures = []; // {name, w, h, data (RGBA, premultiplied), cw, ch: size in CSS pixels}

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

async function open(browser, scale = SCALE) {
  const page = await browser.newPage({viewport: {width: 1440, height: 900}, deviceScaleFactor: scale});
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

module.exports = {pictures, open, style, shot, isolate, restore, encode, decode, tinted, premultiply, SCALE, FINE, PAGE, OUT, ROOT};
if (require.main === module) require('./run.js');
