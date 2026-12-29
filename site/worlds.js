// The landscapes of icon tiles behind every section. The pictures in worlds/ show them at rest,
// and the page draws the one in view again so that its tiles can move.
import * as THREE from './three/three.module.min.js';
import { SVGLoader } from './three/SVGLoader.js';
import { RoomEnvironment } from './three/RoomEnvironment.js';
import { GLYPHS } from './folders.js?v=35';

export const SHAPE = .68;
export function block(size, depth, r, bevel, fine = 3) {
  const s = new THREE.Shape(), h = size / 2 - bevel; r -= bevel;
  s.moveTo(-h + r, -h); s.lineTo(h - r, -h); s.absarc(h - r, -h + r, r, -Math.PI / 2, 0);
  s.lineTo(h, h - r); s.absarc(h - r, h - r, r, 0, Math.PI / 2); s.lineTo(-h + r, h); s.absarc(-h + r, h - r, r, Math.PI / 2, Math.PI);
  s.lineTo(-h, -h + r); s.absarc(-h + r, -h + r, r, Math.PI, Math.PI * 1.5);
  const g = new THREE.ExtrudeGeometry(s, { depth, bevelEnabled: true, bevelSize: bevel, bevelThickness: bevel, bevelSegments: fine, curveSegments: fine + 1 });
  return g.translate(0, 0, -depth - bevel);
}
export function glyph(d, size) {
  const [path] = new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path fill-rule="evenodd" d="${d}"/></svg>`).paths;
  const g = new THREE.ExtrudeGeometry(SVGLoader.createShapes(path), { depth: 1.4, bevelEnabled: false, curveSegments: 4 });
  g.translate(-12, -12, 0); g.scale(size / 24, -size / 24, size / 24);
  for (const { itemSize: n, array: v, count } of Object.values(g.attributes)) for (let i = 0; i < count; i += 3) for (let j = 0; j < n; j++) { const p = (i + 1) * n + j, q = (i + 2) * n + j; [v[p], v[q]] = [v[q], v[p]]; }
  return g;
}

const WORLDS = {
  // Low over the hills, under an open sky.
  hills: { ground: true, from: ['#0fa58f', '#35c78f', '#1fb7c4', '#1f8fe0'], sky: ['#1673d6', '#39a9ee', '#bdf0f3'], fog: '#a9e6ef', clouds: 16, eye: [0, 7.6, 15], at: [0, 4.6, -16], high: 3.2 },
  // Walls that swell toward the viewer.
  sea: { from: ['#0f5fd0', '#1f86ec', '#12a6d8', '#0d49ae'], fog: '#0a3f98', turn: [-.34, .38, .1], high: 2.3 },
  berry: { from: ['#d92a66', '#f0508a', '#a13fd6', '#c21d58'], fog: '#7d1250', turn: [-.46, .24, .16], high: 2.3 },
  leaf: { from: ['#0a9a83', '#2fbf7a', '#0fb3a6', '#12876f'], fog: '#075e58', turn: [-.52, .2, .1], high: 2.5 },
  sun: { from: ['#f28a1c', '#f6ab2a', '#ee5a3a', '#e8443f'], fog: '#b9352c', turn: [-.55, .16, .12], high: 2.6 },
  neon: { from: ['#0a1416', '#0c1a1d', '#091113', '#0d2023'], fog: '#000000', turn: [-.46, .3, .06], high: 2.8, glow: ['#22f0c8', '#3b8dff', '#a45cff'] },
  dusk: { from: ['#6a4ad6', '#8a63f0', '#4b3bbd', '#b45ae0'], fog: '#33268f', turn: [-.34, .36, -.08], high: 2.3 },
};


const SPRING = 10;
export function makeWorlds(renderer) {
  renderer.shadowMap.enabled = true; renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  const room = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), .04).texture;
  const near = block(.94, 2.8, .21, .07), far = block(.94, 2.8, .21, .07, 1), marks = Object.values(GLYPHS).map(d => glyph(d, .5));
  const built = {}, ray = new THREE.Raycaster();

  function build(name) {
    let seed = 7; const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
    const k = WORLDS[name], scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(k.ground ? 46 : 34, 1 / SHAPE, .5, 200);
    scene.environment = room; scene.environmentIntensity = k.glow ? .3 : .6;
    scene.fog = new THREE.Fog(k.fog, k.ground ? 22 : 24, k.ground ? 78 : 46);
    if (k.sky) {
      const s = document.createElement('canvas'); s.width = 8; s.height = 512; const p = s.getContext('2d'), g = p.createLinearGradient(0, 0, 0, 400);
      k.sky.forEach((color, i) => g.addColorStop(i / 2, color)); p.fillStyle = g; p.fillRect(0, 0, 8, 512);
      scene.background = new THREE.CanvasTexture(s); scene.background.colorSpace = THREE.SRGBColorSpace;
    } else scene.background = new THREE.Color(k.fog);
    const sun = new THREE.DirectionalLight('#fff', k.ground ? 2.1 : k.glow ? 1 : 1.55), land = new THREE.Group();
    sun.position.set(-14, 22, 16); sun.castShadow = true; sun.shadow.mapSize.set(4096, 4096); sun.shadow.radius = 5; sun.shadow.bias = -.0006; sun.shadow.normalBias = .04;
    Object.assign(sun.shadow.camera, { left: -34, right: 34, top: 34, bottom: -34, far: 90 }); scene.add(sun, land);
    const wide = k.ground ? 92 : 46, deep = k.ground ? 86 : 34, low = k.ground ? 10 : deep / 2;
    const wave = (x, y) => (Math.sin(x * .19 + y * .11) + Math.sin(y * .23 - x * .07 + 1.3) * .8 + Math.sin(x * .09 - y * .16 + 4) * .9) / 2.7 * k.high;
    const paint = new THREE.MeshPhysicalMaterial({ roughness: .3, clearcoat: .7, clearcoatRoughness: .22 });
    const white = new THREE.MeshPhysicalMaterial({ color: '#fff', roughness: .3, clearcoat: .4 });
    // Tiles near the horizon get a simpler shape.
    const split = k.ground ? wide * 34 : wide * deep, sheets = [new THREE.InstancedMesh(near, paint, split)];
    if (k.ground) sheets.push(new THREE.InstancedMesh(far, paint, wide * deep - split));
    const colors = k.from.map(x => new THREE.Color(x)), at = new THREE.Object3D(), signs = marks.map(() => []), rest = new Float32Array(wide * deep);
    for (let i = 0; i < rest.length; i++) {
      const a = i % wide - wide / 2, b = Math.floor(i / wide) - low, sheet = sheets[+(i >= split)], j = i >= split ? i - split : i;
      rest[i] = wave(a, b) + (random() < .14 ? .35 + random() * .5 : random() * .12) + (k.ground && b > 26 ? (b - 26) * .07 : 0);
      at.position.set(a, b, rest[i]); at.updateMatrix(); sheet.setMatrixAt(j, at.matrix);
      const u = (Math.sin(a * .13 + b * .09) + Math.sin(b * .15 - a * .05 + 2)) / 4 + .5, n = Math.min(u * 2.999, 2.999), m = Math.floor(n);
      const color = colors[m].clone().lerp(colors[m + 1], n - m); color.offsetHSL(0, 0, (random() - .5) * .07); sheet.setColorAt(j, color);
      if (random() < .24) signs[Math.floor(random() * signs.length)].push(i);
    }
    for (const sheet of sheets) { sheet.castShadow = sheet.receiveShadow = true; sheet.frustumCulled = false; land.add(sheet); }
    const badges = signs.map((list, i) => {
      const glow = k.glow && new THREE.Color(k.glow[i % 3]);
      const mesh = new THREE.InstancedMesh(marks[i], glow ? new THREE.MeshStandardMaterial({ color: '#000', emissive: glow, emissiveIntensity: 1.5 }) : white, list.length);
      list.forEach((n, j) => { at.position.set(n % wide - wide / 2, Math.floor(n / wide) - low, rest[n]); at.updateMatrix(); mesh.setMatrixAt(j, at.matrix); });
      mesh.receiveShadow = true; mesh.frustumCulled = false; land.add(mesh);
      return mesh;
    });
    if (k.glow) k.glow.forEach((color, i) => { const l = new THREE.PointLight(color, 420, 30, 1.7); l.position.set([-10, 9, 1][i], [-3, 2, 8][i], 5.5); scene.add(l); });
    if (k.ground) {
      land.rotation.x = -Math.PI / 2; land.position.z = 6;
      camera.position.set(...k.eye); camera.lookAt(...k.at);
      const puff = new THREE.SphereGeometry(1, 40, 28), cotton = new THREE.MeshStandardMaterial({ color: '#fff', roughness: 1, emissive: '#bfe6f5', emissiveIntensity: .28, fog: false });
      for (let i = 0; i < k.clouds; i++) {
        const cloud = new THREE.Group(), n = 6 + Math.floor(random() * 5);
        for (let j = 0; j < n; j++) { const m = new THREE.Mesh(puff, cotton), u = j / (n - 1) * 2 - 1, r = (1.25 - u * u * .75) * (1.3 + random() * .6); m.scale.set(r * 1.15, r, r); m.position.set(u * n * .62, r * .55 + random() * .4, random() * 1.6); cloud.add(m); }
        cloud.position.set((i + random() * .8) / k.clouds * 120 - 60, 13 + random() * 22, -58 - random() * 22); cloud.scale.setScalar(1 + random() * 1.1); scene.add(cloud);
      }
    } else { land.rotation.set(...k.turn); land.position.z = -2; camera.position.set(0, 0, 22); }
    scene.updateMatrixWorld(); camera.updateMatrixWorld();
    const back = land.matrixWorld.clone().invert(), lift = new Float32Array(rest.length), rise = new Float32Array(rest.length), speed = new Float32Array(rest.length);

    /** Moves the tiles. With `amount` 0 they are exactly where the picture has them. `spot` is the place under the cursor, or null. */
    function move(passed, time, amount, spot, rings) {
      // Each tile rises towards the cursor and sinks again like on a soft spring. So nothing jumps, however fast the cursor goes.
      const slow = k.ground ? .7 : 1, soft = Math.exp(-SPRING * passed);
      for (let i = 0; i < rest.length; i++) {
        const a = i % wide - wide / 2, b = Math.floor(i / wide) - low;
        let up = Math.sin(a * .34 + b * .2 - time * 1.25 * slow) * .3 + Math.sin(b * .41 - a * .13 - time * .9 * slow) * .26;
        const near = spot ? (a - spot.x) ** 2 + (b - spot.y) ** 2 : 60, goal = near < 60 ? Math.exp(-near / 7) * 1.7 : 0;
        const off = rise[i] - goal, step = (speed[i] + SPRING * off) * passed;
        speed[i] = (speed[i] - SPRING * step) * soft; rise[i] = goal + (off + step) * soft;
        let waves = 0;
        for (const ring of rings) {
          const age = time - ring.time, d = Math.hypot(a - ring.x, b - ring.y) - age * 15;
          if (d < 5 && d > -5) waves += Math.exp(-d * d / 3) * 1.8 * Math.exp(-age * 1.5) * Math.min(1, age * 5);
        }
        lift[i] = rest[i] + (up + rise[i] + 1.8 * Math.tanh(waves / 1.8)) * amount;
      }
      sheets.forEach((sheet, s) => { const v = sheet.instanceMatrix.array; for (let j = 0, i = s ? split : 0; j < sheet.count; j++, i++) v[j * 16 + 14] = lift[i]; sheet.instanceMatrix.needsUpdate = true; });
      badges.forEach((mesh, s) => { const v = mesh.instanceMatrix.array; signs[s].forEach((n, j) => { v[j * 16 + 14] = lift[n]; }); mesh.instanceMatrix.needsUpdate = true; });
    }
    /** The tile under a point of the picture, from -1 to 1 on both sides. */
    function find(x, y) {
      ray.setFromCamera({ x, y }, camera);
      const from = ray.ray.origin.clone().applyMatrix4(back), to = ray.ray.direction.clone().transformDirection(back);
      if (to.z > -.02) return null;
      // Goes along the line of sight to the first tile in its way, also far off, where hills hide what is behind them.
      const top = k.high + 1 + (k.ground ? 4 : 0), high = n => { const y = from.y + to.y * n; return wave(from.x + to.x * n, y) + (k.ground && y > 26 ? (y - 26) * .07 : 0); };
      const under = n => from.z + to.z * n < high(n), last = (-k.high - from.z) / to.z;
      let a = Math.max(0, (top - from.z) / to.z), b = a;
      const step = (last - a) / 48;
      while (b < last && !under(b)) { a = b; b += step; }
      for (let i = 0; i < 8; i++) { const n = (a + b) / 2; if (under(n)) b = n; else a = n; }
      return { x: from.x + to.x * b, y: from.y + to.y * b };
    }
    return { scene, camera, sun, move, find, still() { rise.fill(0); speed.fill(0); } };
  }
  let last;
  return {
    /** Builds a landscape ahead of time, so that it doesn't hold up the page when it comes into view. */
    ready: name => built[name] ??= build(name),
    /** The landscape to draw now. They share one large shadow map. */
    get(name) {
      const world = this.ready(name);
      if (last && last !== world) { world.sun.shadow.map = last.sun.shadow.map; last.sun.shadow.map = null; }
      return last = world;
    },
  };
}
