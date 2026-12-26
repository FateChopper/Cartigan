// Films the browser preview, to show what is new in a build. The clock is moved by hand, so every
// film of the same build is the same, however slow the machine is.
//   node film.js film.json out.mp4 [folder of the built preview]
// film.json is a list of clips: { caption, seconds, query, prefs, before: [steps], steps: [[at, step, hold]] }
// A step is a button, or a finger that goes along a path in pixels: { screen: 'upper', path: [[x, y], ...] }
const { chromium } = require('playwright');
const assert = require('assert'), fs = require('fs'), http = require('http'), os = require('os'), path = require('path');
const { spawn } = require('child_process');

const [film, out, folder = path.join(__dirname, '../target/web')] = process.argv.slice(2);
const clips = JSON.parse(fs.readFileSync(film, 'utf8'));
const FPS = Number(process.env.FPS ?? 60), WIDE = 1080, HIGH = 1310, FADE = 0.3;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
const font = fs.readFileSync(path.join(__dirname, '../cartigan-ui/fonts/Title.ttf')).toString('base64');

/** Everything here runs in the page. */
const prepare = async ({ clip, FPS, WIDE, HIGH, FADE, font }) => {
  const { sound_samples, sample_rate } = await import(new URL('./pkg/cartigan_web.js', location).href);
  document.fonts.add(await new FontFace('Film', `url(data:font/ttf;base64,${font})`).load());
  const { app } = cartigan;
  let finger = null;
  const along = ({ path }, share) => {
    const at = Math.min(Math.max(share, 0), 1) * (path.length - 1), i = Math.min(Math.floor(at), path.length - 1);
    const [from, to] = [path[i], path[Math.min(i + 1, path.length - 1)]];
    return [0, 1].map(axis => from[axis] + (to[axis] - from[axis]) * (at - i));
  };
  const press = (step, t, down, hold) => {
    if (step.path) {
      app.touch(step.screen === 'lower', down ? 0 : 2, ...along(step, down ? 0 : 1), t);
      finger = down ? { step, since: t, hold } : null;
    }
    else if (step === 'Home') { if (down) app.home(t); }
    else if (step === 'Ayn') { if (down) app.ayn(t); }
    else if (step === 'Louder' || step === 'Quieter') app.rocker(!down ? 2 : step === 'Louder' ? 1 : -1, t);
    else if (step === 'Message') { if (down) app.message(t); }
    else app.button(step, down, t);
  };
  let start = 0;
  for (const step of clip.before ?? [1]) {
    if (typeof step === 'number') {
      for (let i = 1; i <= 4; i++) cartigan.at(start + step * i / 4);
      start += step;
    } else { press(step, start, true); press(step, start, false); }
  }
  const events = [];
  for (const [at, step, hold = 0.09] of clip.steps) events.push([at, step, true, hold], [at + hold, step, false]);
  events.sort((a, b) => a[0] - b[0]);
  const picture = document.createElement('canvas');
  picture.width = WIDE; picture.height = HIGH;
  const context = picture.getContext('2d', { alpha: false });
  const rate = sample_rate(), sound = new Float32Array(Math.ceil(clip.seconds * rate) * 2);
  const rounded = (canvas, x, y, w, h) => {
    context.save(); context.beginPath(); context.roundRect(x, y, w, h, 16); context.clip();
    context.drawImage(canvas, x, y, w, h); context.restore();
  };
  app.sounds();
  window.shoot = frame => {
    const at = frame / FPS;
    while (events.length && events[0][0] <= at + 1e-6) { const [, step, down, hold] = events.shift(); press(step, start + at, down, hold); }
    const touch = finger && along(finger.step, (start + at - finger.since) / finger.hold);
    if (touch) app.touch(finger.step.screen === 'lower', 1, ...touch, start + at);
    // Not cartigan.at(), because that also plays the sounds.
    app.frame(start + at); app.log();
    const played = app.sounds();
    for (let i = 0; i < played.length; i += 2) {
      const samples = sound_samples(played[i]), from = Math.round(at * rate) * 2;
      for (let j = 0; j < samples.length && from + j < sound.length; j++) sound[from + j] += samples[j] * played[i + 1];
    }
    context.fillStyle = '#0b2030'; context.fillRect(0, 0, WIDE, HIGH);
    context.fillStyle = '#fff'; context.font = '600 34px Film'; context.textAlign = 'center';
    context.fillText(clip.caption, WIDE / 2, 56);
    rounded(document.getElementById('upper'), 6, 84, 1068, 601);
    rounded(document.getElementById('lower'), 200, 697, 680, 592);
    if (touch) {
      const [x, y, scale] = finger.step.screen === 'lower' ? [200, 697, 680 / 1240] : [6, 84, 1068 / 1920];
      context.beginPath(); context.arc(x + touch[0] * scale, y + touch[1] * scale, 17, 0, 7);
      context.fillStyle = '#fff9'; context.fill(); context.lineWidth = 3; context.strokeStyle = '#fff'; context.stroke();
    }
    const dark = Math.max(1 - at / FADE, 1 - (clip.seconds - at) / FADE, 0);
    if (dark > 0) { context.fillStyle = `rgba(11,32,48,${dark})`; context.fillRect(0, 0, WIDE, HIGH); }
    return picture.toDataURL('image/jpeg', 0.93).split(',')[1];
  };
  window.tape = data => {
    const bytes = new Uint8Array(data.buffer); let text = '';
    for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
    return btoa(text);
  };
  window.heard = () => tape(sound);
  // The first page also makes the music for the whole film, in one piece.
  window.score = seconds => {
    const all = new Float32Array(seconds * rate * 2), part = rate / 10;
    for (let at = 0; at < all.length;) { const made = app.music(part); all.set(made.subarray(0, all.length - at), at); at += made.length; }
    return tape(all);
  };
  return rate;
};

const encoder = (file, ...args) => {
  const child = spawn('ffmpeg', ['-y', '-loglevel', 'error', ...args, file], { stdio: ['pipe', 'inherit', 'inherit'] });
  const done = new Promise((good, bad) => child.on('close', code => code ? bad(new Error(`ffmpeg ${code}`)) : good()));
  return { child, done };
};

(async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'film-'));
  const server = http.createServer((request, response) => {
    const file = path.join(folder, path.normalize(new URL(request.url, 'http://localhost').pathname.replace(/\/$/, '/index.html')));
    if (!fs.existsSync(file)) return response.writeHead(404).end();
    response.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'text/plain' });
    response.end(fs.readFileSync(file));
  });
  await new Promise(done => server.listen(0, done));
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const total = clips.reduce((sum, clip) => sum + clip.seconds, 0);
  const sounds = [];
  let rate, music;
  const shoot = async index => {
    const clip = clips[index], page = await browser.newPage();
    page.on('pageerror', error => { throw error; });
    const prefs = clip.prefs ? '&prefs=' + encodeURIComponent(JSON.stringify(clip.prefs)) : '';
    await page.goto(`http://localhost:${server.address().port}/?test&${clip.query ?? 'games=60'}${prefs}`);
    await page.waitForFunction('window.cartigan');
    rate = await page.evaluate(prepare, { clip, FPS, WIDE, HIGH, FADE, font });
    const { child, done } = encoder(path.join(work, `${index}.mp4`), '-f', 'image2pipe', '-c:v', 'mjpeg', '-framerate', `${FPS}`, '-i', '-',
      '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '19', '-pix_fmt', 'yuv420p');
    const frames = Math.round(clip.seconds * FPS);
    for (let from = 0; from < frames; from += 10) {
      const block = await page.evaluate(([from, to]) => { const all = []; for (let i = from; i < to; i++) all.push(shoot(i)); return all; }, [from, Math.min(from + 10, frames)]);
      for (const each of block) child.stdin.write(Buffer.from(each, 'base64'));
    }
    child.stdin.end();
    await done;
    sounds[index] = Buffer.from(await page.evaluate(() => heard()), 'base64');
    if (index === 0) music = Buffer.from(await page.evaluate(seconds => score(seconds), Math.ceil(total)), 'base64');
    await page.close();
  };
  const waiting = clips.map((_, index) => index);
  await Promise.all([1, 2, 3].map(async () => { while (waiting.length) await shoot(waiting.shift()); }));
  await browser.close();
  server.close();
  assert.ok(music.some(byte => byte !== 0), 'the music is silent');
  const mix = new Float32Array(music.buffer.slice(music.byteOffset, music.byteOffset + music.byteLength));
  let at = 0;
  clips.forEach((clip, index) => {
    const one = sounds[index], own = new Float32Array(one.buffer.slice(one.byteOffset, one.byteOffset + one.byteLength));
    const from = Math.round(at * rate) * 2;
    for (let i = 0; i < own.length && from + i < mix.length; i++) mix[from + i] += own[i];
    at += clip.seconds;
  });
  for (let i = 0; i < mix.length; i++) mix[i] = Math.max(-1, Math.min(1, mix[i]));
  fs.writeFileSync(path.join(work, 'sound.f32'), Buffer.from(mix.buffer));
  fs.writeFileSync(path.join(work, 'list.txt'), clips.map((_, index) => `file '${index}.mp4'`).join('\n'));
  const { child, done } = encoder(out, '-f', 'concat', '-i', path.join(work, 'list.txt'), '-f', 'f32le', '-ar', `${rate}`, '-ac', '2', '-i', path.join(work, 'sound.f32'),
    '-af', `afade=t=out:st=${total - 1.5}:d=1.5`, '-c:v', 'copy', '-c:a', 'aac', '-b:a', '256k', '-t', `${total}`, '-movflags', '+faststart');
  child.stdin.end();
  await done;
  fs.rmSync(work, { recursive: true });
  console.log(`${total} seconds in ${out}`);
})().catch(error => { console.error(error); process.exit(1); });
