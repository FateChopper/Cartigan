// Drives the browser preview and checks what reaches the screen. Run build.sh first.
// Pass a folder to keep the pictures, and then 0/3, 1/3 or 2/3 to check only every third scene.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');

const root = path.join(__dirname, '..', 'target', 'web');
const pictures = process.argv[2];
const [part, parts] = (process.argv[3] ?? '0/1').split('/').map(Number);
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };

/** Presses buttons and moves the clock. A number waits that many seconds. */
const drive = page => page.evaluate(() => {
  let t = cartigan.now();
  let log = '';
  for (const step of window.sceneSteps) {
    if (typeof step === 'number') {
      // Pictures asked for by one frame arrive before the next.
      for (let i = 1; i <= 3; i++) log += cartigan.at(t + step * i / 3).log + '\n';
      t += step;
    } else if (step === 'Home') cartigan.app.home(t);
    else if (step === 'Closed') cartigan.app.game_closed(t);
    else if (step === 'Louder') { cartigan.app.rocker(1, t); cartigan.app.rocker(2, t); }
    else if (step === 'Message') cartigan.app.message(t);
    else if (step === 'Guest') cartigan.app.guest(t);
    else if (step === 'Ayn') cartigan.app.ayn(t);
    else if (step === 'Card out') { cartigan.app.card(true, t); cartigan.app.card(false, t); }
    else if (step === 'Card in') cartigan.app.card(true, t);
    else if (step === 'Plug') cartigan.app.charge(0, t);
    else { cartigan.app.button(step, true, t); cartigan.app.button(step, false, t); }
  }
  return { state: cartigan.app.state(), log, t };
});

// The average of an upper screen that is dark. Moonlit backgrounds are brighter: HOME has 71 to 112
// on the twelve of them with the dark theme, most on Stars, and 167 to 214 with the light one.
const DARK = 90, MOONLIT = 140;

/** Average brightness and number of distinct colors of a screen. */
const look = page => page.evaluate(() => [...document.querySelectorAll('canvas')].map(screen => {
  const small = document.createElement('canvas');
  small.width = 96; small.height = 54;
  const context = small.getContext('2d');
  context.drawImage(screen, 0, 0, 96, 54);
  const { data } = context.getImageData(0, 0, 96, 54);
  let sum = 0;
  const colors = new Set();
  for (let i = 0; i < data.length; i += 4) {
    sum += data[i] + data[i + 1] + data[i + 2];
    colors.add((data[i] >> 4) << 8 | (data[i + 1] >> 4) << 4 | data[i + 2] >> 4);
  }
  return { light: sum / (96 * 54 * 3), colors: colors.size };
}));

const guestbook = [1, 'X', 'Right', 'Right', 'A', 1, 'Down', 'Down', 'A', 1];

// A still folder must recover all three covers even if the first writes go missing.
// Count actual WebGL submissions. The test clock can advance while the page rests.
async function checkUploads(open) {
  const prefs = { lookVersion: 3, face: 'Together', guided: true, waves: false, reducedMotion: true, motion: 'Still' };
  const page = await open({ query: 'games=9&scale=0.5', prefs, steps: [] });
  try {
    await page.waitForFunction('window.cartigan');
    const result = await page.evaluate(() => {
      const gl = document.querySelector('#upper').getContext('webgl2');
      const original = gl.texImage2D;
      const slots = new Map();
      let frame = 0;
      gl.texImage2D = function (...args) {
        // In this fixture the three full-size labels are the only pictures of this size.
        if (args[1] === 0 && args[3] === 704 && args[4] === 1024 && ArrayBuffer.isView(args[8])) {
          const texture = gl.getParameter(gl.TEXTURE_BINDING_2D);
          if (!slots.has(texture)) {
            slots.set(texture, []);
            args[8] = new Uint8Array(704 * 1024 * 4);
            if (args.length > 9) args[9] = 0;
          }
          slots.get(texture).push(frame);
        }
        return original.apply(this, args);
      };
      const drawn = [];
      for (; frame < 50; frame++) drawn.push(cartigan.at(1 + frame * 0.12).drawn);
      gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer());
      const recovered = Array.from(slots.keys(), texture => {
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
        const center = new Uint8Array(4);
        gl.readPixels(352, 512, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, center);
        return center[3] > 0;
      });
      return { writes: [...slots.values()], recovered, drawn, error: gl.getError() };
    });
    assert.equal(result.error, 0);
    assert.deepEqual(result.recovered, [true, true, true], 'three covers recovered');
    // A frame has time for one large cover. The small ones stand in until then.
    assert.equal(new Set(result.writes.map(w => w[0])).size, 3, 'one new cover per frame');
    assert.ok(result.writes.every(w => w.length === 3), 'two retries per cover');
    assert.equal(new Set(result.writes.flatMap(w => w.slice(1))).size, 6, 'one retry per frame');
    assert.deepEqual(result.drawn.slice(-3), [0, 0, 0], 'the page rests again');
  } finally {
    await page.close();
  }
}

// A opens the folder of all games.
const scenes = {
  home: { steps: [1, 'Down', 1], state: /^Home\|/ },
  dark: { prefs: { theme: 'Dark' }, steps: [1, 'Down', 'Down', 1], state: /^Home\|/, dark: true },
  black: { prefs: { theme: 'Amoled' }, steps: [1, 'A', 1], state: /^Collection\|140\|/, dark: true },
  opening: { steps: [1, 'A', 0.12], state: /^Collection\|140\|/ },
  collection: { steps: [1, 'A', 1, 'Right', 'Down', 1], state: /^Collection\|140\|/ },
  oneByOne: { prefs: { grid: 1 }, steps: [1, 'A', 1, 'Right', 1], state: /^Collection\|140\|/ },
  twoByTwo: { steps: [1, 'A', 1, ...'12345'.split('').flatMap(() => ['R3', 0.4])], state: /^Collection\|140\|/ },
  largeFolders: { prefs: { folderRows: 2 }, steps: [1, 'Down', 1], state: /^Home\|/ },
  details: { steps: [1, 'A', 1, 'L3', 1], state: /^Collection\|140\|/, dark: true },
  searchFromHome: { steps: [1, 'L3', 1, 'A', 1], state: /^Search\|/ },
  plugged: { steps: [1, 'Plug', 0.7], state: /^Home\|/ },
  cardOut: { steps: [1, 'A', 1, 'Down', 'Card out', 1, 'A', 1], state: /^Collection\|140\|/ },
  cardOutShelf: { prefs: { arrange: 'Shelf' }, steps: [1, 'A', 1, 'Right', 'Right', 'Right', 'Card out', 1], state: /^Collection\|140\|/ },
  cardBack: { steps: [1, 'A', 1, 'Card out', 1, 'Card in', 1], state: /^Collection\|140\|/, log: /Rescan/ },
  colored: { prefs: { theme: 'Dark', accent: 9 }, steps: [1, 'A', 1], state: /^Collection\|140\|/, dark: true },
  roundButtons: { prefs: { bubbles: ['tray', 'keyboard', 'music', 'trophies', 'power'] }, steps: [1, 'Down', 1], state: /^Home\|/ },
  storeChosen: { prefs: { store: 'com.example.store' }, steps: [1, 'Down', 6], state: /^Home\|/ },
  storeGrows: { prefs: { store: 'com.example.store' }, steps: [6, 'Up', 0.4, 'A', 0.4], state: /^Home\|/ },
  storeOpens: { prefs: { store: 'com.example.store' }, steps: [6, 'Up', 0.4, 'A', 0.6, 0.4], state: /^Home\|/, log: /com.example.store/ },
  storeRow: { prefs: { store: 'com.example.store' }, steps: [1, 'Start', 0.5, ...'12345678901234567'.split('').map(() => 'Down'), 6], state: /^Settings/ },
  storeList: { steps: [1, 'Start', 0.5, ...'12345678901234567'.split('').map(() => 'Down'), 'A', 6], state: /^Settings/ },
  closing: { steps: [1, 'A', 1, 'B', 0.15], state: /^Home\|/ },
  dense: { prefs: { columns: 6 }, steps: [1, 'A', 1, 'Down', 1], state: /^Collection/ },
  still: { prefs: { reducedMotion: true }, steps: [1, 'A', 0.01, 'Right', 0.01], state: /^Collection/ },
  inHand: { steps: [1, 'A', 1, 'Y', 1, 'Y', 1], state: /^Inspect/ },
  cores: { prefs: { face: 'Tiles' }, steps: [1, 'A', 1, 'Y', 1, 'Down', 'Down', 'Down', 'Right', 'A', 1, 'Down', 0.5], state: /^Inspect/ },
  back: { steps: [1, 'A', 1, 'Y', 1, 'Right', 'A', 1], state: /^Inspect/ },
  insert: { steps: [1, 'A', 1, 'A', 0.6], state: /^Ritual/, log: /Check/ },
  frontDoor: { query: 'system=NES', steps: [1, 'A', 1, 'A', 0.8], state: /^Ritual/, log: /Check/ },
  discTray: { query: 'system=PS2', steps: [1, 'A', 1, 'A', 0.8], state: /^Ritual/, log: /Check/ },
  turnsAround: { query: 'system=GBA', prefs: { theme: 'Dark' }, steps: [1, 'A', 1, 'A', 1.6], state: /^Ritual/, log: /Check/, dark: true },
  playing: { steps: [1, 'A', 1, 'A', 3.6, 1], state: /^Playing/, log: /Launch .*resume: false/ },
  company: { query: 'trophies&games=60', steps: [1, 'A', 1, 'A', 3.6, 0.5, 0.5, 0.5, 0.5, 4], state: /^Playing/, log: /Ask .*part: 50/ },
  settled: { query: 'trophies&games=60', steps: [1, 'A', 1, 'A', 3.6, 40, 10, 2], state: /^Playing/ },
  unlocked: { query: 'trophies&games=60', steps: [1, 'A', 1, 'A', 3.6, 1, 45, 45, 3, 0.5, 0.5], state: /^Playing/ },
  cabinet: { query: 'trophies&games=12', steps: [1, 'X', 'Down', 'A', 1, 0.5, 0.5], state: /^Home\|/, log: /Fetch .*Badge/ },
  badges: { query: 'trophies&games=12', steps: [1, 'X', 'Down', 'A', 1, 'Down', 'A', 1, 0.5, 0.5], state: /^Home\|/, log: /Ask .*part: 50/ },
  paused: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1], state: /^Paused/ },
  resumed: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1, 'A', 1], state: /^Playing/, log: /Launch .*resume: true/ },
  quickFolder: { prefs: { face: 'Tiles', recent: ['demo-7'] }, steps: [1, 1], state: /^Home\|/, next: ['A', /^Ritual/] },
  quickRail: { prefs: { recent: ['demo-7'] }, steps: [1, 1], state: /^Home\|/, next: ['A', /^Ritual/] },
  quickTurned: { prefs: { face: 'Carousel', recent: ['demo-7'], theme: 'Dark' }, steps: [1, 1], state: /^Home\|/, next: ['A', /^Ritual/], dark: true },
  quickResumed: { prefs: { face: 'Tiles' }, steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1, 'B', 1, 'B', 1, 'Up', 1, 'A', 1], state: /^Playing/, log: /Launch .*resume: true/ },
  closed: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Closed', 1, 'Home', 1], state: /^Home\|/ },
  passport: { query: 'games=12', steps: [1, 'X', 'Right', 'Right', 'A', 1, 'R1', 'R1', 'R1', 'Down', 'Down', 'A', 1], state: /^Home\|/, log: /SavePrefs/ },
  music: { query: 'games=12', steps: [1, 'X', 'Right', 'Right', 'Right', 'A', 1, 'R1', 5], state: /^Home\|/, log: /Music .*track: 4/ },
  noSongs: { query: 'games=12', steps: [1, 'X', 'Right', 'Right', 'Right', 'A', 1, 'Up', 'Right', 'A', 'Down', 0.5], state: /^Home\|/ },
  songs: { query: 'games=12&songs', steps: [1, 'X', 'Right', 'Right', 'Right', 'A', 1, 'Up', 'Right', 'A', 'Down', 'Down', 'A', 'X', 'Y', 'Down', 'Y', 'Down', 'Down', 'Down', 2], state: /^Home\|/, log: /Music .*File .*Night Bus Home\/1/ },
  playlist: { query: 'games=12&songs', prefs: { theme: 'Dark', musicQueue: [2, 'demo:song:Paper Oceans/2', 4, 'demo:song:Insert Coin/0'], musicStars: [2], musicFrom: 3, track: 'demo:song:Paper Oceans/2', shuffle: true, repeatOne: true }, steps: [1, 'X', 'Right', 'Right', 'Right', 'A', 1, 'Up', 'Right', 'Right', 'Right', 'A', 'Down', 1], state: /^Home\|/, log: /Music .*Paper Oceans\/2/, dark: true },
  folderMusic: { query: 'games=12&songs', prefs: { musicStars: ['demo:song:Paper Oceans/2', 'demo:song:Insert Coin/0'] }, steps: [1, 'Y', 0.5, 'Down', 'Down', 'A', 1, 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 1], state: /^Home\|/, log: /Music .*Paper Oceans\/2/ },
  account: { query: 'games=12', steps: [1, 'X', 'Down', 'A', 1, 'A', 1, 'Down', 'A', 'Start', 1, 'A', 'Start', 1], state: /^Home\|/, log: /SaveAccount[^]*Ask .*secret/ },
  studio: { steps: [1, 'Y', 0.5, 'Down', 'A', 1, 'Right', 'Right', 'A', 1], state: /^Home\|/ },
  row: { steps: [1, 'A', 1, 'X', 'Down', 'Down', 'Down', 'A', 'Right', 'Right', 1], state: /^Collection\|140\|/ },
  list: { steps: [1, 'A', 1, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'Down', 1], state: /^Collection\|140\|/ },
  categories: { steps: [1, 'A', 1, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'Right', 'Down', 1], state: /^Collection\|140\|/ },
  physical: { steps: [1, 'A', 1, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'X', 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 'Right', 1], state: /^Collection\|140\|/ },
  tray: { steps: [1, 'X', 'A', 1, 'Right', 1], state: /^Home\|/ },
  pull: { steps: [1, 'X', 'Down', 'Right', 'Right', 'Right', 'A', 1, 'Right', 1], state: /^Home\|/ },
  swap: { steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1, 'B', 1, 'Right', 'A', 1, 'A', 3.6, 30, 'Home', 1, 'Right', 'Right', 'A', 1, 'A', 0.5], state: /^Paused/ },
  update: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'A', 1, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 1], state: /^Settings\|/ },
  access: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'A', 1, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'A', 1, 'Down', 'Down', 'Down', 'Down', 'A', 0.5], state: /^Settings\|/, log: /Allow\(Change\)/ },
  power: { steps: [1, 'X', 'Down', 'Down', 'Right', 'A', 1, 'Down', 'Down', 'Left', 'Down', 'Left', 0.5], state: /^Home\|/, log: /Light\(\d+\)/ },
  underclock: { steps: [1, 'X', 'Down', 'Down', 'Right', 'A', 1, 'Down', 'Down', 'Right', 'Right', 0.8], state: /^Home\|/, log: /Underclock\(2\)/ },
  deepRest: { steps: [1, 'X', 'Down', 'Down', 'Right', 'A', 1, 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'A', 0.8], state: /^Home\|/, log: /DeepRest\(true\)/ },
  thor: { steps: [1, 'X', 'Down', 'Down', 'Right', 'A', 1, 'Right', 'Down', 'Right', 0.5], state: /^Home\|/, log: /Knob\(Speed, 1\)[^]*Knob\(Fan, 5\)/ },
  discord: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'A', 1, 'R1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'Down', 'A', 0.5], state: /^Settings\|/ },
  dsp: { steps: [1, 'X', 'Down', 'Down', 'A', 1, 'Down', 'A', 1, 'Start', 1, 'A', 0.5], state: /^Home\|/, log: /OpenAny\(JamesDsp/ },
  equalizer: { steps: [1, 'X', 'Down', 'Down', 'A', 1, 'Down', 'A', 1, 'Right', 'Up', 'Up', 'Right', 'X', 'X', 0.6], state: /^Home\|/, log: /Tone\(Some/ },
  quick: { query: 'games=12', steps: [1, 'X', 'Down', 'Down', 'A', 1], state: /^Home\|/ },
  speakerFix: { query: 'games=12', steps: [1, 'X', 'Down', 'Down', 'A', 1, 'Down', 'Down', 'Right', 'Right', 0.8], state: /^Home\|/, log: /Tone\(Some[^]*Press/ },
  activity: { steps: [1, 'X', 'Down', 'Right', 'A', 1, 'Down', 'Down', 'L1', 1], state: /^Home\|/ },
  volume: { steps: [1, 'X', 'Down', 'Down', 'A', 1, 'A', 1, 'Down', 'Down', 'Left', 1], state: /^Home\|/, log: /SavePrefs/ },
  brightness: { steps: [1, 'X', 'Down', 'Down', 'A', 1, 'A', 1, 'Down', 'Left', 'Left', 0.6], state: /^Home\|/, log: /Light\(/ },
  everywhere: { steps: [1, 'Start', 0.5, 'R1', 0.3, 'R1', 0.5, 'Down', 'Down', 'Down', 'Right', 1], state: /^Settings\|/, log: /SavePrefs/ },
  volumeBar: { steps: [1, 'Louder', 0.6], state: /^Home\|/, log: /Level .*level: 10/ },
  newer: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'A', 1, 'L1', 0.3, 'L1', 0.5, 'A', 0.5], state: /^Settings\|/, log: /Update \{ get: false/ },
  stamps: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'Right', 'A', 1.6, 'A', 0.5, 'Down', 'Down', 'Down', 'Right', 'A', 1], state: /^Home\|/, log: /SavePrefs/ },
  looks: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'A', 1, 'Down', 'A', 1], state: /^Settings\|/ },
  lookOn: { steps: [1, 'X', 'Down', 'Down', 'Right', 'Right', 'A', 1, 'Down', 'A', 1, 'Down', 'A', 0.8], state: /^Settings\|/, dark: true, wears: { theme: 'Light', wallpaper: 'Sunset' }, log: /SavePrefs/ },
  // The themes that change everything, each with its own layout.
  nightdrive: { prefs: { outfit: 'Nightdrive', wallpaper: 'Sunset', face: 'Carousel' }, steps: [1, 'Right', 1], state: /^Home\|/, dark: true },
  pixelQuest: { prefs: { outfit: 'Pixel', wallpaper: 'Pixels', face: 'Tiles' }, steps: [1, 'Right', 1], state: /^Home\|/ },
  notebook: { prefs: { outfit: 'Notebook', wallpaper: 'Page', face: 'Tiles' }, steps: [1, 'A', 1, 'Right', 1], state: /^Collection\|140\|/ },
  terminal: { prefs: { outfit: 'Terminal', wallpaper: 'Tube', arrange: 'List' }, steps: [1, 'A', 1, 'Right', 1], state: /^Collection\|140\|/, dark: true },
  comic: { prefs: { outfit: 'Pop', wallpaper: 'Halftone', face: 'Tiles', arrange: 'Shelf' }, steps: [1, 'Start', 0.5, 'Down', 'Down', 1], state: /^Settings/ },
  papercraft: { prefs: { outfit: 'Papercraft', wallpaper: 'Paper', face: 'Together', arrange: 'Grid' }, steps: [1, 'A', 1, 'Y', 1], state: /^Inspect/ },
  galleryWalls: { prefs: { outfit: 'Gallery', wallpaper: 'Shapes', face: 'Carousel', arrange: 'Physical' }, steps: [1, 'A', 1, 'Y', 1], state: /^Inspect/ },
  // One screen, where their words lie on the drawings.
  galleryPaused: { one: '640x480', prefs: { outfit: 'Gallery', wallpaper: 'Shapes', face: 'Carousel' }, steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1], state: /^Paused/ },
  pixelAlone: { one: '640x480', prefs: { outfit: 'Pixel', wallpaper: 'Pixels', face: 'Tiles' }, steps: [1, 'Down', 1], state: /^Home\|/ },
  paperSongs: { query: 'games=12', prefs: { outfit: 'Papercraft', wallpaper: 'Paper', musicStars: [2] }, steps: [1, 'X', 'Right', 'Right', 'Right', 'A', 1, 'Up', 'Right', 'A', 'Down', 1], state: /^Home\|/ },
  pixelInsert: { prefs: { outfit: 'Pixel', wallpaper: 'Pixels' }, steps: [1, 'A', 1, 'A', 0.6], state: /^Ritual/, log: /Check/ },
  web: { steps: [1, 'X', 'Right', 'Right', 'Right', 'Right', 'A', 1], state: /^Home\|/ },
  webPage: { steps: [1, 'X', 'Right', 'Right', 'Right', 'Right', 'A', 1, 'A', 1], state: /^Home\|/, log: /Web\(Open[^]*Web\(Show/ },
  webPad: { steps: [1, 'X', 'Right', 'Right', 'Right', 'Right', 'A', 1, 'A', 1, 'Select', 1], state: /^Home\|/, log: /Lens\(None/ },
  gridFlow: { steps: [1, 'A', 1, 'R3', 0.6, 'R3', 0.08], state: /^Collection\|140\|/ },
  gridTwice: { steps: [1, 'R3', 0.12, 'R3', 0.06], state: /^Home\|/ },
  menuBack: { steps: [1, 'A', 1, 'Y', 0.12, 'B', 0.05], state: /^Collection\|140\|/ },
  webType: { steps: [1, 'X', 'Right', 'Right', 'Right', 'Right', 'A', 1, 'A', 1, 'A', 1], state: /^Home\|/, log: /Web\(Click/ },
  widgets: { steps: [1, 'X', 'Down', 'Right', 'Right', 'Right', 'Right', 'A', 1, 'A', 1, 'B', 1], state: /^Home\|/, log: /Widgets\(Some[^]*WidgetOffers/ },
  notices: { steps: [1, 'X', 'Down', 'Right', 'Right', 'A', 1, 'Down', 'X', 1], state: /^Home\|/, log: /Notice .*sample-2.*open: false/ },
  banner: { steps: [1, 'A', 1, 'A', 3.6, 1, 'Message', 0.8], state: /^Playing/ },
  ayn: { steps: [1, 'Ayn', 0.5, 'Right', 'Down', 'Left', 0.6], state: /^Home\|/, log: /Level .*level: 10[^]*Light\(/ },
  guest: { steps: [1, 'Guest', 'Ayn', 0.5, 'Down', 'Down', 'Down', 'Right', 'A', 0.6, 0.6], state: /^Home\|/, log: /Guest\(Next\)/ },
  guestInGame: { prefs: { theme: 'Dark' }, steps: [1, 'A', 1, 'A', 3.6, 1, 'Guest', 'Ayn', 0.5, 'Down', 'Down', 'Down', 'A', 0.6], state: /^Playing/, log: /Guest\(Toggle\)/, dark: true },
  aynInGame: { steps: [1, 'A', 1, 'A', 3.6, 1, 'Ayn', 0.5, 'A', 0.6], state: /^Playing/, log: /Level .*level: 0/ },
  apps: { steps: [1, 'Select', 1], state: /^Apps/ },
  ownButtons: { steps: [1, 'Select', 1, 'Y', 0.5, 'Down', 'A', 1], state: /^Apps/, log: /SavePrefs/ },
  uninstall: { steps: [1, 'Select', 1, 'Y', 0.5, 'Down', 'Down', 'Down', 'A', 1], state: /^Apps/, log: /Uninstall/ },
  tour: { query: 'guide', steps: [1, 'A', 0.5, 'A', 1], state: /^Home\|/, log: /SavePrefs/ },
  nextFolder: { steps: [1, 'Down', 0.08], state: /^Home\|/ },
  nextGame: { steps: [1, 'A', 1, 'Right', 0.12, 'Right', 0.08], state: /^Collection\|140\|/ },
  symbols: { prefs: { wallpaper: 'Symbols' }, steps: [1, 'Down', 1], state: /^Home\|/ },
  dots: { prefs: { wallpaper: 'Dots', theme: 'Dark' }, steps: [1, 'Down', 1], state: /^Home\|/, dark: true },
  // Your own pictures. Pure white and pure black with stripes are the hardest to read names on.
  paperLight: { prefs: { wallpaper: 'Picture', papers: ['paper-black.webp', null] }, steps: [1, 1, 1], state: /^Home\|/ },
  paperDark: { prefs: { wallpaper: 'Picture', papers: ['paper-white.webp', null], theme: 'Dark' }, steps: [1, 1, 1], state: /^Home\|/ },
  paperTwo: { prefs: { wallpaper: 'Picture', papers: ['paper-2.webp', 'paper-3.webp'], face: 'Bubbles' }, steps: [1, 'A', 1, 1], state: /^Collection\|140\|/ },
  menu: { steps: [1, 'A', 1, 'X', 1], state: /^Collection/ },
  bubbles: { steps: [1, 'Up', 'Right', 0.5], state: /^Home\|/ },
  tiles: { prefs: { face: 'Tiles' }, steps: [1, 'Right', 'Down', 1], state: /^Home\|/ },
  tilesOpen: { prefs: { face: 'Tiles' }, steps: [1, 'A', 1, 'Right', 1], state: /^Collection\|140\|/ },
  carousel: { prefs: { face: 'Carousel' }, steps: [1, 'Right', 'Right', 1], state: /^Home\|/ },
  key: { steps: [1, 'X', 'Right', 'A', 0.5, 'A', 0.06], state: /^Search\|/ },
  settings: { steps: [1, 'Start', 0.5, 'Down', 'Down', 1], state: /^Settings/ },
  developer: { steps: [1, 'Start', 0.5, 'L1', 0.5, 'Down', 0.3, 0.5], state: /^Settings/ },
  rehearse: { steps: [1, 'Start', 0.5, 'L1', 0.5, 'Down', 0.3, 'A', 0.5, 0.5, 0.5], state: /^Ritual/ },
  issue: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 'A', 0.5], state: /^Settings\|/, log: /IssueFacts/ },
  issueRow: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 0.5], state: /^Settings\|/ },
  issueRead: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 'A', 0.5, 'Right', 'Right', 'Right', 'Right', 'Down', 'Left', 'Left', 'Left', 'Down', 'Right', 'Down', 'Down', 1, 'A', 0.5], state: /^Settings\|/, log: /Issue \{ title: "Report: The second screen, in another app"/ },
  issueText: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 'A', 0.5, 'Right', 'Right', 'Right', 'Right', 'Down', 'Left', 'Left', 'Left', 'Down', 'Right', 'Down', 'Down', 1], state: /^Settings\|/ },
  issueUp: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 'A', 0.5, 'Right', 'Right', 'Right', 'Right', 'Down', 'Left', 'Left', 'Left', 'Down', 'Right', 'Down', 'Down', 1, 'Up', 1], state: /^Settings\|/ },
  issueUnread: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 'A', 0.5, 'Down', 'Down', 'Down', 'Down', 'A', 0.5], state: /^Settings\|/ },
  issueWords: { steps: [1, 'Start', 0.5, 'L1', 0.3, 'L1', 0.5, 'Down', 'Down', 'Down', 'Down', 'Down', 0.3, 'A', 0.5, 'Right', 'Down', 'Down', 'Down', 'A', 1], state: /^Settings\|/ },
  switches: { prefs: { theme: 'Dark' }, steps: [1, 'Start', 0.5, 'R1', 'R1', 0.5, 'Down', 0.3, 'A', 0.08], dark: true, state: /^Settings/, log: /SavePrefs/ },
  search: { steps: [1, 'X', 'Right', 'A', 'A', 1], state: /^Search\|/ },
  note: { steps: [1, 'A', 1, 'Y', 'Down', 'Down', 'Right', 'A', 'A', 'Right', 'A', 'L1', 'Y', 'Start', 1], state: /^Inspect/ },
  gameSpeed: { steps: [1, 'A', 1, 'Y', 1, 'Down', 'Down', 'Down', 'Down', 'Right', 'A', 0.3, 'A', 0.3, 'A', 1], state: /^Inspect/ },
  about: { steps: [1, 'A', 1, 'Y', 1, 'Down', 'Down', 'Down', 'Down', 'A', 1, 'R1', 1, 1], state: /^Inspect/, dark: true },
  whole: { steps: [1, 'A', 1, 'Y', 1, 'Down', 'Down', 'Down', 'Down', 'A', 1, 'R1', 'A', 1, 1], state: /^Inspect/, dark: true },
  film: { steps: [1, 'A', 1, 'Y', 1, 'Down', 'Down', 'Down', 'Down', 'A', 1, 1], state: /^Inspect/, dark: true, log: /Film\(Some/ },
  prints: { steps: [1, 'A', 1, 1, 1, 1, 1], state: /^Collection/, log: /Film\(Some/ },
  shelf: { steps: [1, 'A', 1, 'Y', 'Down', 'Down', 'A', 'A', 'A', 'Right', 'A', 'Start', 1], state: /^Inspect/ },
  finds: { steps: [1, 'Start', 0.5, 'R1', 'Down', 'Down', 'Down', 'A', 0.5, 'A', 0.5, 0.5, 0.5], state: /^Settings|^Home/, log: /Fetch .*libretro-database/ },
  gridkey: { steps: [1, 'Start', 0.5, 'R1', 'Down', 'Down', 'Down', 'A', 0.5, 'Up', 'A', 1], state: /^Settings|^Home/ },
  igdbkey: { steps: [1, 'Start', 0.5, 'R1', 'Down', 'Down', 'Down', 'A', 0.5, 'Up', 'Up', 1], state: /^Settings|^Home/ },
  picker: { steps: [1, 'A', 1, 'Y', 'Down', 'Down', 'Down', 'A', 0.5, 0.5, 0.5, 0.5, 0.5, 'Right', 0.5], state: /^Inspect|^Collection/, log: /Fetch .*Named_Boxarts/ },
  leftAlone: { steps: [1, 65, 120, 420], state: /^Home\|140\|/, next: ['A', /^Collection\|140\|/] },
  saver: { prefs: { saver: 60 }, steps: [1, 62, 1.6, 1.1], state: /^Home\|/, dark: true, next: ['A', /^Home\|/] },
  saverRow: { steps: [1, 'Start', 0.5, ...'1234567890123456789'.split('').map(() => 'Down'), 'Right', 'Right', 1], state: /^Settings/, log: /SavePrefs/ },
  saverNow: { steps: [1, 'Start', 0.5, ...'12345678901234567890'.split('').map(() => 'Down'), 'A', 4.5], state: /^Settings/, dark: true, next: ['B', /^Settings/] },
  saverLate: { prefs: { saver: 60 }, steps: [1, 62, 40, 2], state: /^Home\|/, dark: true, next: ['A', /^Home\|/] },
  saverOne: { one: '1080x2400', prefs: { saver: 60 }, steps: [1, 62, 4, 3], state: /^Home\|/, dark: true },
  mark: { query: 'boot', steps: [0.03, 0.03, 0.9, 0.5], state: /^Home/, dark: true },
  markOver: { query: 'boot', steps: [0.03, 0.5, 'A', 0.6, 'Down', 1], state: /^Home/ },
  empty: { query: 'empty', steps: [1], state: /^Home\|0\|/ },
  // A device with one screen shows both halves in one window.
  oneWide: { one: '2400x1080', steps: [1, 'Down', 1], state: /^Home\|/ },
  oneTall: { one: '1080x2400', steps: [1, 'A', 1, 'Down', 1], state: /^Collection\|140\|/ },
  oneSquare: { one: '720x720', steps: [1, 'Start', 0.5, 'Down', 1], state: /^Settings/ },
  oneSwap: { one: '1920x1080', steps: [1, 'Right', 1, 'Right', 0.06], state: /^Home\|/ },
  oneQuick: { one: '720x720', prefs: { recent: ['demo-7'] }, steps: [1, 1], state: /^Home\|/, next: ['A', /^Ritual/] },
  oneOpen: { one: '1920x1080', steps: [1, 'A', 0.2], state: /^Collection\|140\|/ },
  oneInsert: { one: '1920x1080', steps: [1, 'A', 1, 'A', 0.9], state: /^Ritual/, log: /Check/ },
  liteFold: { query: 'system=3DS&lite', steps: [1, 'A', 1, 'A', 1.6], state: /^Ritual/, log: /Check/ },
  oneFold: { one: '1080x2400', query: 'system=3DS', steps: [1, 'A', 1, 'A', 1.6], state: /^Ritual/, log: /Check/ },
  oneFilm: { one: '1920x1080', steps: [1, 'A', 1, 'Y', 1, 'Down', 'Down', 'Down', 'Down', 'A', 1, 1], state: /^Inspect/, log: /Film\(Some/ },
  onePaused: { one: '1080x2400', steps: [1, 'A', 1, 'A', 3.6, 30, 'Home', 1], state: /^Paused/ },
  guestPick: {
    query: 'games=12',
    steps: [...guestbook, 'A', 'Right', 'Down', 'Right', 'Down', 'Left', 'Down', 'A', 1],
    state: /^Home\|12\|/, log: /SavePrefs/, pick: {style: 1, note: 4},
  },
  guestFind: {
    one: '1920x1080', query: 'games=12', restore: true,
    prefs: {guestbook: [{name: 'Max', id: 'demo-0', style: 3, note: 2}]},
    steps: [...guestbook, 'A', 1], state: /^Collection\|12\|Lantern Harbor$/,
  },
};

(async () => {
  // Serve only the three built assets, from loopback. No filesystem paths
  // or navigation destinations are supplied by individual test cases.
  const assets = new Map(['index.html', 'pkg/cartigan_web.js', 'pkg/cartigan_web_bg.wasm']
    .map(file => [file === 'index.html' ? '/' : '/' + file, {
      type: types[path.extname(file)], data: fs.readFileSync(path.join(root, file)),
    }]));
  const server = http.createServer((request, response) => {
    const asset = assets.get(request.url);
    if (!asset || request.method !== 'GET') return response.writeHead(404).end();
    response.writeHead(200, { 'content-type': asset.type });
    response.end(asset.data);
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const baseURL = `http://127.0.0.1:${server.address().port}/`;
  const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const problems = [];
  const open = async scene => {
    const page = await browser.newPage({ baseURL, viewport: { width: 1100, height: 1200 } });
    // The first frame waits for the shaders, which takes long without a graphics chip.
    page.setDefaultTimeout(180000);
    page.on('pageerror', error => problems.push(error.message));
    page.on('console', message => {
      if (message.type() === 'error' && !/favicon|404/.test(message.text())) problems.push(message.text());
    });
    if (scene) {
      // Pass only structured fixture data. The real module reads its normal
      // query parameters, but navigation is always to the same local root.
      const params = new URLSearchParams(scene.query);
      params.set('test', '');
      if (scene.one) params.set('one', scene.one);
      params.set('prefs', JSON.stringify({
        lookVersion: 3, face: 'Together', guided: !params.has('guide'), ...scene.prefs,
      }));
      assert.ok(scene.steps.every(step => typeof step === 'string' || Number.isFinite(step)));
      await page.addInitScript(({ query, steps }) => {
        history.replaceState(null, '', '?' + query);
        window.sceneSteps = Object.freeze(steps);
      }, { query: params.toString(), steps: scene.steps });
    }
    await page.goto('/');
    return page;
  };
  try {
    const check = async ([name, scene]) => {
      const page = await open(scene);
      await page.waitForFunction('window.cartigan');
      const { state, log, t } = await drive(page);
      assert.match(state, scene.state, name);
      if (scene.log) assert.match(log, scene.log, name);
      if (scene.pick) {
        const [pick] = await page.evaluate(() => JSON.parse(cartigan.app.prefs()).guestbook);
        assert.deepEqual({style: pick.style, note: pick.note}, scene.pick, name);
      }
      if (scene.wears) {
        const { theme, wallpaper } = await page.evaluate(() => JSON.parse(cartigan.app.prefs()));
        assert.deepEqual({ theme, wallpaper }, scene.wears, name);
      }
      const screens = await look(page);
      assert.equal(screens.length, scene.one ? 1 : 2, name);
      const [upper, lower = upper] = screens;
      assert.ok(upper.colors > (scene.dark ? 4 : 12), `${name}: upper screen is blank`);
      assert.ok(lower.colors > 3, `${name}: lower screen is ${JSON.stringify(lower)}`);
      assert.equal(upper.light < (scene.dark === MOONLIT ? MOONLIT : DARK), Boolean(scene.dark), `${name}: upper screen is ${upper.light}`);
      if (scene.restore) {
        // A shared display owns two renderers. Neither half can submit until
        // the context is back, then both must paint even if the app was idle.
        const recovery = await page.evaluate(async () => {
          const canvas = document.getElementById('upper');
          const gl = canvas.getContext('webgl2');
          const ext = gl.getExtension('WEBGL_lose_context');
          if (!ext) throw Error('Missing WEBGL_lose_context');
          const next = type => new Promise((resolve, reject) => {
            const timer = setTimeout(() => reject(Error('Timed out waiting for ' + type)), 30000);
            canvas.addEventListener(type, event => { clearTimeout(timer); resolve(event); }, {once:true});
          });
          const t = cartigan.now();
          const lost = next('webglcontextlost');
          ext.loseContext();
          if (!(await lost).defaultPrevented) throw Error('Restoration was not requested');
          const skipped = cartigan.at(t).drawn;
          const restored = next('webglcontextrestored');
          await new Promise(resolve => setTimeout(resolve, 50));
          ext.restoreContext();
          await restored;
          const redrawn = cartigan.at(t).drawn;
          return {skipped, redrawn, state: cartigan.app.state()};
        });
        assert.deepEqual(recovery, {skipped: 0, redrawn: 2, state});
        const [repainted] = await look(page);
        assert.ok(repainted.colors > 12 && repainted.light > 90, name + ' failed recovery');
      }
      if (scene.next) {
        // Nobody was there for long, and the first press already counts.
        const [button, wanted] = scene.next;
        const after = await page.evaluate(({ button, t }) => {
          cartigan.app.button(button, true, t);
          cartigan.app.button(button, false, t);
          return cartigan.app.state();
        }, { button, t });
        assert.match(after, wanted, name);
      }
      if (pictures) await page.screenshot({ path: path.join(pictures, `${name}.png`) });
      await page.close();
      console.log("Passed scene", name);
    };
    // A few at a time, because every page draws in software here.
    const waiting = Object.entries(scenes).filter((_, index) => index % parts === part);
    const count = waiting.length;
    await Promise.all([1, 2].map(async () => {
      while (waiting.length) await check(waiting.shift());
    }));

    assert.deepEqual(problems, []);
    if (part > 0) return console.log(`${count} scenes look right`);
    await checkUploads(open);
    // The real page: keyboard, mouse and saved choices, with the clock running.
    const page = await open();
    const state = () => page.evaluate(() => document.title);
    await page.waitForFunction(() => JSON.parse(localStorage.getItem('cartigan'))?.theme === 'Light');
    assert.equal(await state(), 'Cartigan preview');
    await page.keyboard.press('ArrowRight');
    const box = await page.locator('#lower').boundingBox();
    // Two quick taps. The second finishes the Settings button's bounce even on
    // software renderers where a single frame can outlast the stale-tap timeout.
    await page.mouse.click(box.x + box.width * 0.53, box.y + box.height * 0.912);
    // The page that comes in takes its time without a graphics chip.
    await page.waitForTimeout(4000);
    // The theme at night is the third row. Aim at its center, away from the Hue
    // boundary at 292/364 where pointer coordinates round on a scaled canvas.
    const unit = Math.min(box.width / 418, box.height / 364);
    await page.mouse.click(box.x + box.width / 2, box.y + (104 + 2.5 * 47) * unit);
    const saved = await page.evaluate(async () => {
      const read = () => JSON.parse(localStorage.getItem('cartigan'));
      // Startup already wrote Light. Wait for the requested change to reach storage.
      for (let i = 0; i < 100 && read()?.nightfall !== 'Dark'; i++) await new Promise(done => setTimeout(done, 100));
      return read();
    });
    assert.equal(saved.nightfall, 'Dark');
    assert.deepEqual(problems, []);
    console.log(`${count} scenes and the live page look right`);
  } finally {
    await browser.close();
    server.close();
  }
})().catch(error => { console.error(error); process.exit(1); });
