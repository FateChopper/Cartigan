import init, { Preview, sample_rate, sound_samples } from './app/cartigan_web.js?v=36';
import { ICONS } from './app/icons.js';
import { makeFolders } from './folders.js?v=36';
import { GAMES, STILLS, picture } from './games.js?v=36';
import { makeLand } from './land.js?v=36';

const here = new URL('.', import.meta.url).href;
const $ = id => document.getElementById(id);
const root = document.documentElement;
const upper = $('upper'), lower = $('lower'), live = $('live'), note = $('note');
const calm = matchMedia('(prefers-reduced-motion: reduce)');
// Set in the page's head for phones and tablets.
const lite = root.classList.contains('lite'), small = here + (lite ? 'phone/' : 'worlds/');
root.classList.add('js');

/* ---- The other folders ---- */
const FEATURES = [
  ['Your library, untouched', 'Cartigan reads your ROM, ES-DE and Pegasus folders and never writes to them. It looks up missing covers, and games on a memory card wait while it’s out.'],
  ['Favorites', 'Games you love get a folder of their own. Make shelves for the rest, or find any game with a few letters.'],
  ['Power and lights', 'On an AYN Thor, change the performance mode, the fan and the stick lights, also from a menu over any app. Each game can bring its own mode.'],
  ['Manuals and the web', 'Read a PDF manual, write a note, or open a website. With two screens, the whole page is above and a close-up below.'],
  ['Two-screen games', 'With two screens, DS and 3DS games are set up to use both. Other games open on the screen you choose, with a chat, a guide or a video below.'],
  ['One screen works too', 'On a phone or handheld with one screen, everything fits on it. Connect a controller, and a TV shows it in one picture.'],
];
$('tiles').innerHTML = FEATURES.map(([name, text], i) =>
  `<li><div class="folder" data-from="${small}folder-${i}.webp"></div><h3>${name}</h3><p>${text}</p></li>`).join('');
// Their pictures are large, so they wait until the wall comes near.
new IntersectionObserver(([entry], watch) => {
  if (!entry.isIntersecting) return;
  watch.disconnect();
  for (const folder of $('tiles').querySelectorAll('.folder')) folder.style.backgroundImage = `url(${folder.dataset.from})`;
}, { rootMargin: '150%' }).observe($('inside'));
// Without a mouse they open as they come into view.
if (!lite && matchMedia('(hover: none)').matches) {
  const open = new IntersectionObserver(list => list.forEach(({ target, isIntersecting }) => target.classList.toggle('open', isIntersecting)), { rootMargin: '-30% 0px -30%' });
  for (const li of $('tiles').children) open.observe(li);
}

/* ---- Blocks that broke loose from the landscape: picture, left, top, size, how far they move ---- */
const LOOSE = {
  play: [[0, '3%', '12%', 11, -9], [4, '87%', '8%', 13, 10], [2, '85%', '84%', 10, -14], [5, '4%', '80%', 14, 12]],
  browse: [[5, '55%', '5%', 9, -12], [1, '89%', '16%', 12, 10], [3, '78%', '78%', 13, -16], [0, '-3%', '76%', 12, 12]],
  insert: [[2, '37%', '4%', 9, -12], [4, '-2%', '12%', 13, 11], [5, '17%', '80%', 12, -15], [6, '92%', '80%', 11, 14]],
  giants: [[4, '84%', '7%', 14, 14], [1, '76%', '40%', 9, -12], [6, '3%', '55%', 15, 12], [2, '12%', '90%', 9, -9]],
  grid: [[0, '37%', '4%', 9, -12], [3, '-2%', '12%', 13, 11], [1, '17%', '80%', 12, -15], [5, '92%', '80%', 11, 14]],
  charge: [[4, '55%', '5%', 9, -12], [1, '89%', '15%', 12, 11], [6, '79%', '79%', 12, -15], [2, '-3%', '76%', 12, 12]],
  story: [[1, '37%', '4%', 9, -12], [6, '-2%', '13%', 13, 11], [3, '17%', '81%', 12, -15], [4, '91%', '79%', 11, 14]],
  pause: [[3, '56%', '4%', 9, -12], [2, '88%', '13%', 13, 12], [0, '66%', '82%', 11, -14], [6, '-3%', '78%', 12, 10]],
  you: [[6, '55%', '5%', 9, -12], [0, '89%', '14%', 12, 11], [3, '78%', '80%', 12, -15], [1, '-3%', '74%', 12, 12]],
  friends: [[4, '55%', '5%', 9, -12], [2, '89%', '13%', 12, 11], [5, '80%', '80%', 12, -15], [0, '-3%', '76%', 12, 12]],
  more: [[3, '37%', '4%', 9, -12], [0, '-2%', '13%', 13, 11], [2, '18%', '81%', 12, -15], [5, '91%', '79%', 11, 14]],
  inside: [[3, '2%', '3%', 11, 10], [5, '85%', '2%', 12, -10]],
};
const sections = [...document.querySelectorAll('main > section')];
for (const section of sections) {
  for (const [i, x, y, s, far] of LOOSE[section.id || section.dataset.clip || section.className] || []) {
    const block = document.createElement('div');
    block.className = 'loose'; block.setAttribute('aria-hidden', 'true');
    block.style.cssText = `left:${x};top:${y};--s:${s}vw;--far:${far}vw;--t:${3 + i * .4}s`;
    block.innerHTML = `<img src="${small}loose-${i}.webp" alt="" loading="lazy" width="560" height="560">`;
    section.append(block);
  }
}

/* ---- Everything moves a little as it passes ---- */
const movers = [...sections, ...document.querySelectorAll('.giant')];
let waiting = false, scrolled = -1000;
addEventListener('scroll', () => { scrolled = performance.now(); }, { passive: true });
function drift() {
  waiting = false;
  if (calm.matches || lite) return;
  const spots = movers.map(el => el.getBoundingClientRect());
  movers.forEach((el, i) => {
    const { top, bottom, height } = spots[i];
    if (bottom < -200 || top > innerHeight + 200) return;
    el.style.setProperty('--p', Math.max(-1, Math.min(1, (innerHeight / 2 - top - height / 2) / (innerHeight / 2 + height / 2))).toFixed(4));
  });
}
for (const type of ['scroll', 'resize']) addEventListener(type, () => { if (!waiting) { waiting = true; requestAnimationFrame(drift); } }, { passive: true });
drift();

/* ---- Recordings of the app ---- */
let paused = false;
const scenes = [...document.querySelectorAll('[data-clip]')].map(el => {
  const name = el.dataset.clip, frame = el.querySelector('.tilt');
  const videos = (frame.classList.contains('duo') ? ['upper', 'lower'] : ['upper']).map(side => {
    const slab = document.createElement('div'), video = document.createElement('video');
    slab.className = `slab ${side}`;
    slab.innerHTML = '<div class="glass"></div>';
    Object.assign(video, { muted: true, playsInline: true, preload: 'none' });
    video.dataset.still = `${here}phone/${name}-${side}.webp?v=36`;
    video.dataset.from = `${here}${lite ? 'phone' : 'clips'}/${name}-${side}.mp4?v=36`;
    video.setAttribute('aria-hidden', 'true'); video.tabIndex = -1;
    slab.firstChild.append(video); frame.append(slab);
    return video;
  });
  const scene = { el, videos, on: false, timer: 0 };
  scene.load = () => { for (const v of videos) if (!v.getAttribute('src')) { v.preload = 'auto'; v.src = v.dataset.from; } };
  // A video holds on to its decoder and its pictures until its address is gone. Phones have few of either.
  scene.unload = () => { for (const v of videos) if (v.getAttribute('src')) { v.pause(); v.removeAttribute('src'); v.load(); } };
  // Both screens begin together, once both have a picture. Some phones load nothing before play, so the wait has an end.
  scene.start = () => {
    clearTimeout(scene.timer); scene.load();
    for (const v of videos) if (v.currentTime) v.currentTime = 0;
    const end = performance.now() + 1500;
    const go = () => {
      if (videos.some(v => v.readyState < 3 || v.seeking) && performance.now() < end) scene.timer = setTimeout(go, 50);
      else for (const v of videos) v.play().catch(() => {});
    };
    go();
  };
  // The lower screen runs a little faster or slower when it is not where the upper one is.
  const [upper, lower] = videos;
  lower?.addEventListener('timeupdate', () => {
    const behind = upper.ended ? 0 : upper.currentTime - lower.currentTime;
    lower.playbackRate = Math.abs(behind) < .06 ? 1 : Math.min(2, Math.max(.5, 1 + behind));
  });
  videos[0].addEventListener('ended', () => { scene.timer = setTimeout(() => scene.on && !paused && scene.start(), 900); });
  // With reduced motion one still picture is enough.
  for (const v of videos) v.addEventListener('loadedmetadata', () => { if (calm.matches) v.currentTime = 2.4; });
  return scene;
});
// The still pictures come a little before the recordings.
const soon = new IntersectionObserver(list => list.forEach(({ target, isIntersecting }) => {
  if (!isIntersecting) return;
  soon.unobserve(target);
  for (const v of scenes.find(s => s.el === target).videos) v.poster = v.dataset.still;
}), { rootMargin: '200%' });
const near = new IntersectionObserver(list => list.forEach(({ target, isIntersecting }) => {
  const scene = scenes.find(s => s.el === target);
  if (isIntersecting) scene.load(); else scene.unload();
}), { rootMargin: lite ? '35%' : '100%' });
const shares = new Map();
/** Plays what is in view. Phones play only the scene that shows the most. */
function choose() {
  const most = Math.max(...shares.values());
  let chosen = false;
  for (const scene of scenes) {
    const share = shares.get(scene.el) || 0, on = share >= .3 && (!lite || share === most && !chosen);
    if (on) chosen = true;
    if (scene.on === on) continue;
    scene.on = on;
    if (!on) { clearTimeout(scene.timer); scene.videos.forEach(v => v.pause()); }
    else if (!paused && !calm.matches) scene.start();
  }
}
const inView = new IntersectionObserver(list => {
  for (const { target, intersectionRatio } of list) {
    shares.set(target, intersectionRatio);
    if (intersectionRatio >= .3) target.classList.add('seen');
  }
  choose();
}, { threshold: [0, .3, .5, .7, .9] });
for (const { el } of scenes) { soon.observe(el); near.observe(el); inView.observe(el); }

/* ---- The 3D folders, first in the hero and then again at the end ---- */
const canvas = $('folders');
let folders, place = 0, age = 0, showing = false;
const homes = [$('hero'), $('get')];
new IntersectionObserver(list => {
  for (const { target, isIntersecting } of list) {
    if (isIntersecting && homes[place] !== target) {
      place = homes.indexOf(target); target.querySelector('.world').after(canvas); age = 0; folders?.resize();
    }
    if (homes[place] === target) showing = isIntersecting;
  }
}).observe(homes[0]);
new IntersectionObserver(([entry]) => {
  if (entry.isIntersecting && place === 0) { place = 1; homes[1].querySelector('.world').after(canvas); age = 0; folders?.resize(); showing = true; }
  else if (!entry.isIntersecting && place === 1) showing = false;
}).observe(homes[1]);
for (const home of homes) {
  const at = event => { const r = home.getBoundingClientRect(); return folders?.point((event.clientX - r.x) / r.width * 2 - 1, 1 - (event.clientY - r.y) / r.height * 2); };
  home.addEventListener('pointermove', event => { home.style.cursor = at(event) && !event.target.closest('a, button') ? 'pointer' : ''; });
  home.addEventListener('pointerleave', () => folders?.point(9, 9));
  home.addEventListener('click', event => { if (!event.target.closest('a, button')) { at(event); folders?.press(); } });
}
(async () => {
  try {
    folders = await makeFolders(canvas, lite, picture);
    folders.resize(); new ResizeObserver(() => { folders.resize(); folders.draw(age, 0, 0, calm.matches || age > 2 && paused); }).observe(canvas);
  } catch (error) { console.warn(error); canvas.remove(); folders = null; }
})();

/* ---- The landscapes. The one behind the live app stays still, so the app gets the whole graphics chip. ---- */
let land;
addEventListener('load', () => setTimeout(() => { if (!calm.matches && !lite) land = makeLand(sections, ['play']); }, 600));

/* ---- The live app. Times are in seconds. ---- */
const TOUR = [[1.2, 'Right'], [1.9, 'Right'], [2.6, 'Down'], [3.3, 'Left'], [4, 'Left'], [4.6, 'Up'], [5.5, 'A'], [7.2, 'Right'],
  [8.4, 'Y'], [10, 'Y'], [12, 'B'], [13, 'Down'], [14, 'A'], [20, 'Home'], [24, 'B'], [26, 'B']];
let app, time = 0, last = 0, seen = false, broken = false, mine = false, script = [], tourEnd = 0;
let look = 'Light', audio, sound = false, said = '';
try { look = localStorage.getItem('cartigan-look') || look; } catch {}

function setLook(name) {
  if (!['Light', 'Dark', 'AMOLED'].includes(name)) name = 'Light';
  look = root.dataset.look = name;
  for (const input of document.querySelectorAll('[name=look]')) input.checked = input.value === name;
  try { localStorage.setItem('cartigan-look', name); } catch {}
}
setLook(look);

const prefs = () => JSON.stringify({
  theme: look === 'AMOLED' ? 'Amoled' : look, saverMinutes: 0, reducedMotion: calm.matches, waves: !calm.matches,
  favorites: ['demo-2', 'demo-5'], recent: ['demo-6', 'demo-0', 'demo-4'],
  stamps: { hours: 2, games: 1, devoted: 1, systems: 2, row: 1, days: 1, weekends: 1, mix: 1 },
});

function press(name, down = true) {
  if (name === 'Home') { if (down) app.home(time); } else app.button(name, down, time);
}

/** Leaves the last picture on top and fades it out, so starting over never jumps. */
function fade() {
  for (const screen of [upper, lower]) {
    screen.parentNode.querySelector('.old')?.remove();
    const old = document.createElement('canvas');
    old.className = 'old'; old.width = screen.width; old.height = screen.height;
    old.getContext('2d').drawImage(screen, 0, 0);
    screen.after(old);
    requestAnimationFrame(() => requestAnimationFrame(() => old.classList.add('gone')));
    setTimeout(() => old.remove(), 450);
  }
}

/** Shows the app around until the visitor takes over. With reduced motion they start everything. */
function tour() {
  mine = false;
  if (app.shown_theme() !== look) setLook(app.shown_theme());
  fade();
  app.reset(prefs(), GAMES, time);
  app.sounds();
  script = calm.matches ? [] : TOUR.flatMap(([at, key]) => key === 'Home' ? [[time + at, key, true]] : [[time + at, key, true], [time + at + .09, key, false]]);
  tourEnd = time + 29;
}

function take() {
  if (!app) return;
  mine = true;
  for (const [, name, down] of script.splice(0)) if (!down) press(name, false);
  if (paused) pause(false);
}

function pause(on) {
  paused = on;
  $('motion').setAttribute('aria-pressed', on);
  root.classList.toggle('still', on);
  for (const scene of scenes) {
    clearTimeout(scene.timer);
    for (const v of scene.videos) if (on) v.pause(); else if (scene.on && !calm.matches) v.play().catch(() => {});
  }
}
$('motion').onclick = () => pause(!paused);

const buffers = new Map();
/** `data` holds pairs of left and right. */
function stereo(data) {
  const buffer = audio.createBuffer(2, data.length / 2, sample_rate());
  for (const side of [0, 1]) {
    const channel = buffer.getChannelData(side);
    for (let i = 0; i < channel.length; i++) channel[i] = data[2 * i + side];
  }
  return buffer;
}
function hear(index, loudness) {
  if (!sound || !audio) return;
  if (!buffers.has(index)) {
    const samples = sound_samples(index);
    if (!samples.length) return;
    buffers.set(index, stereo(samples));
  }
  const source = audio.createBufferSource(), gain = audio.createGain();
  source.buffer = buffers.get(index); gain.gain.value = loudness;
  source.connect(gain).connect(audio.destination); source.start();
}
// The app makes its music while it plays, a little ahead, as long as it is in view.
let ahead = 0;
setInterval(() => {
  if (!sound || !app || broken || !seen || paused || document.hidden || audio?.state !== 'running') return;
  while (ahead < audio.currentTime + .6) {
    const source = audio.createBufferSource();
    source.buffer = stereo(app.music(sample_rate() / 5));
    source.connect(audio.destination);
    ahead = Math.max(ahead, audio.currentTime + .05);
    source.start(ahead); ahead += .2;
  }
}, 100);

// Sharp up to 4K, and less sharp when the device can't keep up. The app's text needs a few pixels.
let detail = 1, slow = 0, frames = 0;
function size() {
  for (const [screen, ratio, least, most] of [[upper, 9 / 16, lite ? 720 : 960, 3840], [lower, 1080 / 1240, lite ? 620 : 720, 2480]]) {
    const width = Math.round(Math.min(Math.max(screen.clientWidth * Math.min(devicePixelRatio, lite ? 2 : 3) * detail, least), most) / 2) * 2;
    if (screen.clientWidth && screen.width !== width) { screen.width = width; screen.height = Math.round(width * ratio); app?.redraw(); }
  }
}

function loop(now) {
  requestAnimationFrame(loop);
  const passed = Math.min((now - last) / 1000, .1), whole = now - last; last = now;
  if (passed <= 0 || paused) return;
  if (folders && showing) {
    const r = canvas.getBoundingClientRect(); age += passed;
    // Fewer pixels empty the canvas, so that comes before the drawing.
    folders.pace(whole);
    folders.draw(age, passed, place ? 0 : Math.max(0, Math.min(1, -r.top / r.height)), calm.matches);
  }
  land?.draw(passed, whole);
  // On phones the app waits while a finger moves the page, so that the page gets the whole graphics chip.
  if (!app || broken || !seen || lite && now - scrolled < 150) return;
  if (whole < 250) {
    slow += whole;
    if (++frames === 30) {
      if (slow / 30 > 20 && detail > .5) { detail = Math.max(.5, detail * .75); size(); }
      slow = frames = 0;
    }
  }
  time += passed;
  if (!mine && !calm.matches && time > tourEnd) tour();
  while (script.length && script[0][0] <= time) { const [, name, down] = script.shift(); press(name, down); }
  pads();
  app.frame(time);
  const sounds = app.sounds();
  for (let i = 0; i < sounds.length; i += 2) hear(sounds[i], sounds[i + 1]);
  app.log();
  // The theme can also be changed inside the app.
  if (app.shown_theme() !== look) setLook(app.shown_theme());
}
last = performance.now(); requestAnimationFrame(loop);

const PAD = ['A', 'B', 'X', 'Y', 'L1', 'R1', 'L2', 'R2', 'Select', 'Start', 'L3', 'R3', 'Up', 'Down', 'Left', 'Right'], held = {};
function pads() {
  for (const pad of navigator.getGamepads?.() || []) pad?.buttons.forEach((button, i) => {
    if (PAD[i] && button.pressed !== !!held[i]) { held[i] = button.pressed; take(); press(PAD[i], button.pressed); }
  });
}

/** Says what is chosen, for screen readers. */
function tell() {
  const name = app.selected();
  if (name && name !== said) $('said').textContent = said = name;
}

function controls() {
  const keys = { ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right', Enter: 'A', ' ': 'A',
    Backspace: 'B', Escape: 'B', x: 'X', y: 'Y', q: 'L1', e: 'R1', 1: 'L2', 3: 'R2', l: 'L3', r: 'R3', h: 'Home' };
  for (const type of ['keydown', 'keyup']) lower.addEventListener(type, event => {
    const name = keys[event.key.length === 1 ? event.key.toLowerCase() : event.key];
    if (!name || event.ctrlKey || event.metaKey || event.altKey) return;
    event.preventDefault();
    if (event.repeat && !name.match(/Up|Down|Left|Right/)) return;
    take(); press(name, type === 'keydown');
    if (type === 'keyup') setTimeout(tell, 350);
  });
  lower.addEventListener('blur', () => { for (const name of ['A', 'Up', 'Down', 'Left', 'Right']) press(name, false); });
  for (const screen of [upper, lower]) {
    ['pointerdown', 'pointermove', 'pointerup', 'pointercancel'].forEach((type, phase) => screen.addEventListener(type, event => {
      if (phase === 1 && !event.buttons) return;
      if (phase === 0) { take(); screen.setPointerCapture(event.pointerId); }
      const at = screen.getBoundingClientRect();
      app.touch(screen === lower, phase, (event.clientX - at.x) / at.width * screen.width, (event.clientY - at.y) / at.height * screen.height, time);
    }));
  }
  for (const button of document.querySelectorAll('[data-key]')) {
    const name = button.dataset.key;
    let down = false;
    const up = () => { if (down) { down = false; button.classList.remove('on'); press(name, false); } };
    button.addEventListener('pointerdown', event => { down = true; button.classList.add('on'); button.setPointerCapture(event.pointerId); take(); press(name); });
    button.addEventListener('pointerup', up); button.addEventListener('pointercancel', up);
    // A keyboard or a screen reader clicks without a pointer.
    button.addEventListener('click', event => { if (event.detail === 0) { take(); press(name); press(name, false); setTimeout(tell, 350); } });
    button.addEventListener('contextmenu', event => event.preventDefault());
  }
  $('again').onclick = () => { if (paused) pause(false); tour(); };
  $('sound').onclick = () => {
    sound = !sound;
    if (sound) { audio ??= new AudioContext(); audio.resume(); }
    $('sound').setAttribute('aria-pressed', sound);
  };
}

async function load() {
  // The covers and the stills come together with the app. One that is missing only leaves its place empty.
  const names = [...Array.from({ length: GAMES }, (_, i) => [`cover:${i}`, i]), ...STILLS.map(name => [`cover:${name.replace('-', ':')}`, name])];
  const pictures = Promise.all(names.map(([name, file]) => picture(file).then(art => [name, art], () => null))).then(list => list.filter(Boolean));
  const response = await fetch(new URL('./app/cartigan_web_bg.wasm?v=36', import.meta.url));
  if (!response.ok) throw new Error(`The app didn't load: ${response.status}`);
  const parts = [], reader = response.body.getReader();
  for (let got = 0; ;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value); got += value.length;
    note.textContent = `Loading the app, ${(got / 1e6).toFixed(1)} MB`;
  }
  // A screen reader hears that the app is ready, but not every step on the way.
  note.setAttribute('aria-live', 'polite');
  await init({ module_or_path: await new Blob(parts).arrayBuffer() });
  size();
  const made = new Preview(upper, lower, prefs());
  for (const [name, art] of await pictures) {
    const sheet = document.createElement('canvas'); sheet.width = art.width; sheet.height = art.height;
    const pen = sheet.getContext('2d', { willReadFrequently: true });
    pen.drawImage(art, 0, 0);
    made.cover(name, art.width, art.height, new Uint8Array(pen.getImageData(0, 0, art.width, art.height).data.buffer));
  }
  for (const [name, [top, bottom, shape]] of Object.entries(ICONS)) {
    const sheet = document.createElement('canvas'); sheet.width = sheet.height = 384;
    const pen = sheet.getContext('2d', { willReadFrequently: true }), fill = pen.createLinearGradient(0, 0, 0, 384);
    fill.addColorStop(0, top); fill.addColorStop(1, bottom); pen.fillStyle = fill; pen.fillRect(0, 0, 384, 384);
    pen.translate(192, 192); pen.scale(3.1, 3.1); pen.fillStyle = '#fff'; pen.fill(new Path2D(shape), 'evenodd');
    made.cover(name, 384, 384, new Uint8Array(pen.getImageData(0, 0, 384, 384).data.buffer));
  }
  app = made;
  const clock = () => { const now = new Date(); app.status(
    now.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' }),
    now.toLocaleDateString('en-US', { weekday: 'short', month: 'short', day: 'numeric' }), 86,
    Math.floor((now - now.getTimezoneOffset() * 60000) / 86400000)); };
  clock(); setInterval(clock, 20000);
  app.reset(prefs(), GAMES, 0);
  app.frame(0);
  new ResizeObserver(size).observe(live);
  new IntersectionObserver(([entry]) => { seen = entry.isIntersecting; }).observe(live);
  for (const screen of [upper, lower]) screen.addEventListener('webglcontextlost', () => fail());
  controls();
  live.classList.add('on');
  note.textContent = matchMedia('(hover: hover)').matches ? 'This is the real app. Click it, or use your arrow keys.' : 'This is the real app. Tap a folder to open it.';
  tour();
  // Kept for the tests in check.js.
  window.cartigan = { app, land: () => land?.state, state: () => ({ look, paused, sound, mine, script: script.length, app: app.state(), time }) };
}

function fail(error) {
  if (error) console.warn(error);
  broken = true;
  note.setAttribute('aria-live', 'polite');
  live.classList.remove('on');
  note.textContent = 'The live app can’t run in this browser. Scroll on to see it recorded.';
  for (const button of document.querySelectorAll('.keys button')) button.disabled = true;
}

for (const input of document.querySelectorAll('[name=look]')) input.addEventListener('change', () => { setLook(input.value); app?.theme(input.value); });

const film = $('film'), reel = film.querySelector('video');
$('watch').onclick = () => { film.showModal(); reel.play().catch(() => {}); };
film.addEventListener('close', () => reel.pause());
film.addEventListener('click', event => { if (event.target === film) film.close(); });

// The app is large, so the top of the page comes first. With data saver on, the app waits until it is in view.
let begun = false;
const begin = () => { if (!begun) { begun = true; load().catch(fail); } };
new IntersectionObserver(([entry], watch) => { if (entry.isIntersecting) { watch.disconnect(); begin(); } }).observe(live);
if (!navigator.connection?.saveData) document.readyState === 'complete' ? begin() : addEventListener('load', begin);
