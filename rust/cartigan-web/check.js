// Drives the browser preview and checks what reaches the screen. Run build.sh first.
// Pass a folder to keep the pictures.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');

const root = path.join(__dirname, '..', 'target', 'web');
const pictures = process.argv[2];
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };

/** Presses buttons and moves the clock. A number waits that many seconds. */
const drive = (page, steps) => page.evaluate(steps => {
  let t = cartigan.now();
  let log = '';
  for (const step of steps) {
    if (typeof step === 'number') {
      // Pictures asked for by one frame arrive before the next.
      for (let i = 1; i <= 3; i++) log += cartigan.at(t + step * i / 3).log + '\n';
      t += step;
    } else if (step === 'Home') cartigan.app.home(t);
    else if (step === 'Closed') cartigan.app.game_closed(t);
    else { cartigan.app.button(step, true, t); cartigan.app.button(step, false, t); }
  }
  return { state: cartigan.app.state(), log };
}, steps);

/** Average brightness and number of distinct colors of a screen. */
const look = (page, id) => page.evaluate(id => {
  const small = document.createElement('canvas');
  small.width = 96; small.height = 54;
  const context = small.getContext('2d');
  context.drawImage(document.getElementById(id), 0, 0, 96, 54);
  const { data } = context.getImageData(0, 0, 96, 54);
  let sum = 0;
  const colors = new Set();
  for (let i = 0; i < data.length; i += 4) {
    sum += data[i] + data[i + 1] + data[i + 2];
    colors.add((data[i] >> 4) << 8 | (data[i + 1] >> 4) << 4 | data[i + 2] >> 4);
  }
  return { light: sum / (96 * 54 * 3), colors: colors.size };
}, id);

// A opens the folder of all games.
const scenes = {
  home: { steps: [1, 'Right', 1], state: /^Home\|/ },
  dark: { prefs: { theme: 'Dark' }, steps: [1, 'Right', 'Down', 1], state: /^Home\|/, dark: true },
  black: { prefs: { theme: 'Amoled' }, steps: [1, 'A', 1], state: /^Collection\|140\|/, dark: true },
  opening: { steps: [1, 'A', 0.12], state: /^Collection\|140\|/ },
  collection: { steps: [1, 'A', 1, 'Right', 'Down', 1], state: /^Collection\|140\|/ },
  closing: { steps: [1, 'A', 1, 'B', 0.15], state: /^Home\|/ },
  dense: { prefs: { columns: 6 }, steps: [1, 'A', 1, 'Down', 1], state: /^Collection/ },
  still: { prefs: { reducedMotion: true }, steps: [1, 'A', 0.01, 'Right', 0.01], state: /^Collection/ },
  inHand: { steps: [1, 'A', 1, 'Y', 1, 'Y', 1], state: /^Inspect/ },
  back: { steps: [1, 'A', 1, 'Y', 1, 'Right', 'A', 1], state: /^Inspect/ },
  insert: { steps: [1, 'A', 1, 'A', 0.6], state: /^Ritual/, log: /Check/ },
  playing: { steps: [1, 'A', 1, 'A', 3.6, 1], state: /^Playing/, log: /Launch .*resume: false/ },
  paused: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1], state: /^Paused/ },
  resumed: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1, 'A', 1], state: /^Playing/, log: /Launch .*resume: true/ },
  closed: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Closed', 1, 'Home', 1], state: /^Home\|/ },
  passport: { query: 'games=12', steps: [1, 'Up', 'Right', 'Right', 'A', 1, 'R1', 'R1', 'R1', 'Down', 'Down', 'A', 1], state: /^Home\|/, log: /SavePrefs/ },
  music: { query: 'games=12', steps: [1, 'Up', 'Right', 'Right', 'Right', 'A', 1, 'R1', 5], state: /^Home\|/, log: /Music .*track: 4/ },
  account: { query: 'games=12', steps: [1, 'Up', 'Right', 'Right', 'Right', 'Right', 'Right', 'A', 1, 'A', 1, 'Down', 'A', 'Start', 1, 'A', 'Start', 1], state: /^Home\|/, log: /SaveAccount[^]*Ask .*secret/ },
  studio: { steps: [1, 'X', 0.5, 'Down', 'A', 1, 'Right', 'Right', 'A', 1], state: /^Home\|/ },
  row: { steps: [1, 'A', 1, 'R3', 'Right', 'Right', 1], state: /^Collection\|140\|/ },
  list: { steps: [1, 'A', 1, 'R3', 'R3', 'Down', 1], state: /^Collection\|140\|/ },
  categories: { steps: [1, 'A', 1, 'R3', 'R3', 'R3', 'Right', 'Down', 1], state: /^Collection\|140\|/ },
  physical: { steps: [1, 'A', 1, 'R3', 'R3', 'R3', 'R3', 'Right', 1], state: /^Collection\|140\|/ },
  quick: { query: 'games=12', steps: [1, 'Up', 'A', 1], state: /^Home\|/ },
  activity: { steps: [1, 'Up', 'Right', 'Right', 'Right', 'Right', 'Right', 'Right', 'Right', 'A', 1, 'Down', 'Down', 'L1', 1], state: /^Home\|/ },
  apps: { steps: [1, 'Select', 1], state: /^Apps/ },
  settings: { steps: [1, 'Start', 1], state: /^Settings/ },
  search: { steps: [1, 'Y', 'A', 1], state: /^Search\|/ },
  note: { steps: [1, 'A', 1, 'Y', 'Down', 'Down', 'Right', 'A', 'A', 'Right', 'A', 'L1', 'A', 1], state: /^Inspect/ },
  shelf: { steps: [1, 'A', 1, 'Y', 'Down', 'Down', 'A', 'A', 'A', 'Right', 'A', 'Start', 1], state: /^Inspect/ },
  saver: { steps: [1, 'Right', 1, 65, 9], state: /^Home/, dark: true, off: true },
  empty: { query: 'empty', steps: [1], state: /^Home\|0\|/ },
};

(async () => {
  const server = http.createServer((request, response) => {
    const name = new URL(request.url, 'http://localhost').pathname.replace(/\/$/, '/index.html');
    const file = path.join(root, path.normalize(name));
    if (!fs.existsSync(file)) return response.writeHead(404).end();
    response.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'text/plain' });
    response.end(fs.readFileSync(file));
  });
  await new Promise(done => server.listen(0, done));
  const base = `http://localhost:${server.address().port}/`;
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const problems = [];
  const open = async query => {
    const page = await browser.newPage({ viewport: { width: 1100, height: 1200 } });
    page.on('pageerror', error => problems.push(error.message));
    page.on('console', message => {
      if (message.type() === 'error' && !/favicon|404/.test(message.text())) problems.push(message.text());
    });
    await page.goto(base + query);
    return page;
  };
  try {
    const check = async ([name, scene]) => {
      const prefs = scene.prefs ? '&prefs=' + encodeURIComponent(JSON.stringify(scene.prefs)) : '';
      const page = await open(`?test&${scene.query ?? ''}${prefs}`);
      await page.waitForFunction('window.cartigan');
      const { state, log } = await drive(page, scene.steps);
      assert.match(state, scene.state, name);
      if (scene.log) assert.match(log, scene.log, name);
      const [upper, lower] = [await look(page, 'upper'), await look(page, 'lower')];
      assert.ok(upper.colors > (scene.dark ? 4 : 12), `${name}: upper screen is blank`);
      assert.ok(scene.off ? lower.light === 0 : lower.colors > 3, `${name}: lower screen is ${JSON.stringify(lower)}`);
      assert.equal(upper.light < 90, scene.dark ?? false, `${name}: upper screen is ${upper.light}`);
      if (pictures) await page.screenshot({ path: path.join(pictures, `${name}.png`) });
      await page.close();
    };
    // A few at a time, because every page draws in software here.
    const waiting = Object.entries(scenes);
    await Promise.all([1, 2, 3, 4].map(async () => {
      while (waiting.length) await check(waiting.shift());
    }));

    // The real page: keyboard, mouse and saved choices, with the clock running.
    const page = await open('');
    const state = () => page.evaluate(() => document.title);
    await page.waitForTimeout(800);
    assert.equal(await state(), 'Cartigan preview');
    await page.keyboard.press('ArrowRight');
    const box = await page.locator('#lower').boundingBox();
    // Settings in the row of buttons, then the row that changes the theme.
    await page.mouse.click(box.x + box.width * 0.8, box.y + box.height * 0.06);
    await page.waitForTimeout(400);
    await page.mouse.click(box.x + box.width * 0.5, box.y + box.height * 0.53);
    await page.waitForTimeout(400);
    const saved = await page.evaluate(() => JSON.parse(localStorage.getItem('cartigan')));
    assert.equal(saved.theme, 'Dark');
    assert.deepEqual(problems, []);
    console.log(`${Object.keys(scenes).length} scenes and the live page look right`);
  } finally {
    await browser.close();
    server.close();
  }
})().catch(error => { console.error(error); process.exit(1); });
