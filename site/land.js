// Moves the landscape of the section in view. The still pictures stay underneath, so a browser that
// can't keep up simply shows those.
import * as THREE from './three/three.module.min.js';
import { makeWorlds, SHAPE } from './worlds.js?v=11';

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
  let section, world, time = 0, since = 0, detail = 1, gone = false, count = 0, spent = 0, spot = null, press = 0, over = false, rings = [];

  function size() {
    const { clientWidth: w, clientHeight: h } = canvas;
    const width = Math.round(Math.min(Math.max(w, h / SHAPE) * Math.min(devicePixelRatio, 2) * detail, 3840));
    if (width && canvas.width !== width) renderer.setSize(width, Math.round(width * SHAPE), false);
  }
  function stop() { gone = true; canvas.remove(); renderer.dispose(); renderer.forceContextLoss(); }
  canvas.addEventListener('webglcontextlost', () => { gone = true; canvas.remove(); });

  const place = event => {
    const box = canvas.getBoundingClientRect(), scale = Math.max(box.width, box.height / SHAPE);
    return world.find((event.clientX - box.x - box.width / 2) / scale * 2, -(event.clientY - box.y - box.height / 2) / (scale * SHAPE) * 2);
  };
  for (const el of all) {
    el.addEventListener('pointermove', event => { if (el === section && !gone && event.pointerType === 'mouse') { const found = place(event); over = !!found; if (found) spot = found; } });
    el.addEventListener('pointerleave', () => { over = false; });
    el.addEventListener('click', event => {
      if (el !== section || gone || event.target.closest('a, button, label, input')) return;
      const found = place(event);
      if (found) rings = [...rings.slice(-3), { ...found, time }];
    });
  }

  return {
    get state() { return { on: !!section && !gone, world: section?.dataset.world, gone, width: canvas.width }; },
    draw(passed, whole) {
      if (gone) return;
      // The section with the largest part in view, and how much of the view or of itself that is.
      let best, part = 0;
      for (const el of all) {
        const { top, bottom, height } = el.getBoundingClientRect();
        const seen = (Math.min(bottom, innerHeight) - Math.max(top, 0)) / Math.min(height, innerHeight);
        if (seen > part) { part = seen; best = el; }
      }
      if (part < .5) { if (section) { canvas.remove(); section = null; } return; }
      if (best !== section) {
        section = best; world = worlds.get(best.dataset.world);
        since = 0; count = -3; spent = 0; press = 0; over = false; rings = [];
        best.querySelector('.world').append(canvas);
        canvas.classList.remove('shown');
        requestAnimationFrame(() => requestAnimationFrame(() => canvas.classList.add('shown')));
      } else if (++count > 0) {
        spent += Math.min(whole, 250);
        const mean = spent / count;
        if (!forced && (count === 5 && mean > 120 || count === 12 && mean > 60 || count === 60 && mean > 22)) {
          if (detail < .55 || mean > 60) return stop();
          detail *= .72;
        }
        if (count === 60) count = spent = 0;
      }
      time += passed; since += passed;
      press += ((over ? 1 : 0) - press) * (1 - Math.exp(-passed * 7));
      rings = rings.filter(ring => time - ring.time < 3.5);
      size();
      // At rest near an edge of the section, where the still picture takes over.
      world.move(time, smooth((part - .52) / .3) * smooth(since / 1.4), spot ?? { x: 0, y: 0 }, spot ? press : 0, rings);
      renderer.render(world.scene, world.camera);
    },
  };
}
