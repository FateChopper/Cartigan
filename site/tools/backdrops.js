// Saves the pictures in worlds/. Needs Playwright and ffmpeg. Run it as: node tools/backdrops.js [name] [width]
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), http = require('http'), { execFileSync } = require('child_process');
const root = path.join(__dirname, '..'), TYPES = { '.html': 'text/html', '.js': 'text/javascript' };
const LOOSE = [['#ef3f7c', [.3, .5, -.16]], ['#8a5ee8', [.34, -.5, .14]], ['#0ea58c', [-.3, .52, .16]], ['#e03a55', [.36, .42, .2]], ['#1f78e6', [-.26, -.5, -.14]], ['#f0921e', [.3, -.42, -.2]], ['#3f9447', [-.32, .46, -.12]]];
const FOLDERS = [['gba', '#1f78e6', .5, 0], ['favorite', '#ef3f7c', -.5, 1], ['recent', '#8a5ee8', .45, 2], ['media', '#0ea58c', -.45, 3], ['ds', '#e03a55', .5, 6], ['switch', '#0f8fb4', -.5, 7]];
const server = http.createServer((q, r) => {
  const file = path.join(root, path.normalize(new URL(q.url, 'http://x').pathname));
  if (!fs.existsSync(file)) return r.writeHead(404).end();
  r.writeHead(200, { 'content-type': TYPES[path.extname(file)] || 'text/plain' }); r.end(fs.readFileSync(file));
});
server.listen(0, async () => {
  const [, , only, width = 2560] = process.argv, w = +width;
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const page = await browser.newPage(); page.on('pageerror', e => console.log(e.message));
  await page.goto(`http://localhost:${server.address().port}/tools/backdrops.html`); await page.waitForFunction('window.ready');
  const save = (name, url) => execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', '-', '-c:v', 'libwebp', '-quality', '80', '-compression_level', '6', path.join(root, 'worlds', `${name}.webp`)], { input: Buffer.from(url.split(',')[1], 'base64') });
  for (const name of ['hills', 'sea', 'berry', 'leaf', 'sun', 'neon', 'dusk']) if (!only || only === name) save(name, await page.evaluate(a => draw(...a), [name, w]));
  if (!only || only === 'loose') for (const [i, a] of LOOSE.entries()) save(`loose-${i}`, await page.evaluate(a => loose(...a), [i, ...a]));
  if (!only || only === 'folders') for (const [i, a] of FOLDERS.entries()) save(`folder-${i}`, await page.evaluate(a => strip(...a), a));
  await browser.close(); server.close();
});
