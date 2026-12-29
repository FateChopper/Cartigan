// Saves the pictures in worlds/ and phone/, drawn by the page's own code. Needs Playwright and ffmpeg.
// Run it as: node tools/stills.js [world, folder or block] [folder to save in]
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), http = require('http'), { execFileSync } = require('child_process');
const root = path.join(__dirname, '..'), TYPES = { '.js': 'text/javascript', '.wasm': 'application/wasm', '.webp': 'image/webp' };
const server = http.createServer((q, r) => {
  const name = new URL(q.url, 'http://x').pathname, file = path.join(root, path.normalize(name));
  if (name === '/') return r.writeHead(200, { 'content-type': 'text/html' }).end('<!DOCTYPE html>');
  if (!fs.existsSync(file)) return r.writeHead(404).end();
  r.writeHead(200, { 'content-type': TYPES[path.extname(file)] || 'text/plain' }); r.end(fs.readFileSync(file));
});
server.listen(0, async () => {
  const [, , only, out = path.join(root, 'worlds')] = process.argv;
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const page = await browser.newPage(); page.on('pageerror', e => console.log(e.message));
  await page.goto(`http://localhost:${server.address().port}/`);
  const save = async (file, kind, number, name, size) => {
    if (only && only !== kind) return;
    const url = await page.evaluate(async a => {
      const code = await import('/page/page.js'); await code.default();
      return (await code.still(...a, '/', '0')).toDataURL('image/png');
    }, [kind, number, name, size]);
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', '-', '-c:v', 'libwebp', '-quality', '82', '-compression_level', '6', path.join(out, `${file}.webp`)], { input: Buffer.from(url.split(',')[1], 'base64') });
  };
  // By day, and for the themes Dark and AMOLED. The neon tiles look the same in all three.
  for (const name of ['hills', 'sea', 'berry', 'leaf', 'sun', 'neon', 'dusk'])
    for (const [theme, end] of ['', '-dark', '-black'].entries()) if (!theme || name !== 'neon') await save(name + end, 'world', theme, name, 2560);
  for (let i = 0; i < 6; i++) await save(`folder-${i}`, 'folder', i, '', 640);
  for (let i = 0; i < 7; i++) await save(`loose-${i}`, 'block', i, '', 560);
  await browser.close(); server.close();
});
