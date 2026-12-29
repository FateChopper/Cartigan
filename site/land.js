// Moves the landscape of the section in view. The still pictures stay underneath, so a browser that
// can't keep up simply shows those.
import * as THREE from './three/three.module.min.js';
import { makeWorlds, SHAPE } from './worlds.js?v=35';

const smooth = x => { x = Math.min(1, Math.max(0, x)); return x * x * (3 - 2 * x); };
// Only for tests: a computer without a graphics chip draws the landscapes too, very slowly.
const forced = new URLSearchParams(location.search).has('land');

/** `skip` names the sections that keep their picture. */
export function makeLand(sections, skip) {
  const canvas = document.createElement('canvas');
  canvas.className = 'land';
  // Without a graphics chip this fails, and the pictures stay.
  const context = canvas.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'high-performance', failIfMajorPerformanceCaveat: !forced });
  if (!context) return null;
  const chip = context.getExtension('WEBGL_debug_renderer_info');
  if (!forced && chip && /swiftshader|llvmpipe|software|basic render/i.test(context.getParameter(chip.UNMASKED_RENDERER_WEBGL))) {
    context.getExtension('WEBGL_lose_context')?.loseContext();
    return null;
  }
  const renderer = new THREE.WebGLRenderer({ canvas, context }), worlds = makeWorlds(renderer);
  const all = sections.filter(s => s.dataset.world && !skip.includes(s.id));
  let section, world, time = 0, awake = 0, detail = 1, gone = false, count = 0, spent = 0, cursor = null, rings = [], ending = false, less = false;

  function size() {
    const { clientWidth: w, clientHeight: h } = canvas;
    // The still pictures are 2560 wide, so more than that would only cost time.
    const width = Math.round(Math.min(Math.max(w, h / SHAPE) * Math.min(devicePixelRatio, 2), 2560) * detail);
    if (width && canvas.width !== width) renderer.setSize(width, Math.round(width * SHAPE), false);
  }
  function stop() { gone = true; canvas.remove(); renderer.dispose(); renderer.forceContextLoss(); }
  canvas.addEventListener('webglcontextlost', () => { gone = true; canvas.remove(); });

  // Each landscape is built and its shaders are made while the browser has time, before it comes into view.
  const ready = new Set(), asked = new Set(), idle = window.requestIdleCallback ?? (run => setTimeout(run, 200));
  function prepare(name) {
    if (asked.has(name)) return;
    asked.add(name);
    const { scene, camera } = worlds.ready(name), done = () => { if (!ready.has(name)) { ready.add(name); idle(more); } };
    renderer.compileAsync(scene, camera).then(done, done);
    setTimeout(done, 3000);
  }
  function more() { const next = all.find(el => !asked.has(el.dataset.world)); if (next && !gone) prepare(next.dataset.world); }

  const place = ({ x, y }) => {
    const box = canvas.getBoundingClientRect(), scale = Math.max(box.width, box.height / SHAPE);
    return world.find((x - box.x - box.width / 2) / scale * 2, -(y - box.y - box.height / 2) / (scale * SHAPE) * 2);
  };
  for (const el of all) {
    el.addEventListener('pointermove', event => { if (event.pointerType === 'mouse') cursor = { el, x: event.clientX, y: event.clientY }; });
    el.addEventListener('pointerleave', () => { if (cursor?.el === el) cursor = null; });
    el.addEventListener('click', event => {
      if (el !== section || gone || event.target.closest('a, button, label, input')) return;
      const found = place({ x: event.clientX, y: event.clientY });
      if (found) rings = [...rings.slice(-7), { ...found, time }];
    });
  }
  /** Fades the moving landscape in over the still picture, which looks the same while the tiles rest. */
  function show() {
    canvas.classList.remove('shown');
    requestAnimationFrame(() => requestAnimationFrame(() => canvas.classList.add('shown')));
  }

  return {
    get state() { return { on: !!section && !gone, world: section?.dataset.world, gone, width: canvas.width }; },
    draw(passed, whole) {
      if (gone) return;
      // The section with the largest part in view, and how much of the view or of itself that is.
      let best, part = 0, own = 0;
      for (const el of all) {
        const { top, bottom, height } = el.getBoundingClientRect();
        const seen = (Math.min(bottom, innerHeight) - Math.max(top, 0)) / Math.min(height, innerHeight);
        if (seen > part) { part = seen; best = el; }
        if (el === section) own = seen;
      }
      if (section && own < .5) { canvas.remove(); section = null; }
      if (!section) {
        if (part < .5) return;
        const name = best.dataset.world;
        if (!ready.has(name)) return prepare(name);
        section = best; own = part; world = worlds.get(name); world.still();
        awake = 0; count = -3; spent = 0; rings = []; less = false;
        section.querySelector('.world').append(canvas);
        show();
      } else if (!less && !ending && ++count > 0) {
        spent += Math.min(whole, 250);
        const mean = spent / count;
        if (!forced && (count === 5 && mean > 120 || count === 12 && mean > 60 || count === 60 && mean > 22)) {
          if (detail < .55 || mean > 60) ending = true; else less = true;
        }
        if (count === 60) count = spent = 0;
      }
      // Before the canvas changes in any way, the tiles go to rest. There it looks like the still picture, so nobody sees the change.
      const leave = best !== section && part > own + .15;
      awake = leave || less || ending ? Math.max(0, awake - passed / .4) : Math.min(1, awake + passed / 1.4);
      if (!awake && ending) return stop();
      if (!awake && less) { less = false; detail *= .72; count = -3; spent = 0; show(); }
      if (!awake && leave) { canvas.remove(); section = null; return; }
      time += passed;
      rings = rings.filter(ring => time - ring.time < 3.5);
      size();
      // At rest near an edge of the section too, where the still picture takes over.
      world.move(passed, time, smooth((own - .52) / .3) * smooth(awake), cursor?.el === section ? place(cursor) : null, rings);
      renderer.render(world.scene, world.camera);
    },
  };
}
