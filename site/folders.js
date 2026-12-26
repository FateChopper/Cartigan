// The 3D folders at both ends of the page, in the style of the Cartigan film.
import * as THREE from './three/three.module.min.js';
import { SVGLoader } from './three/SVGLoader.js';
import { RoomEnvironment } from './three/RoomEnvironment.js';

const MARK = 'M9.8 1.98H30.2a5.44 5.44 0 0 1 5.44 5.44V13.2a5.44 5.44 0 0 1 -5.44 5.44H9.8a5.44 5.44 0 0 1 -5.44 -5.44V7.42a5.44 5.44 0 0 1 5.44 -5.44ZM9.8 5.04H30.2a2.38 2.38 0 0 1 2.38 2.38V13.2a2.38 2.38 0 0 1 -2.38 2.38H9.8a2.38 2.38 0 0 1 -2.38 -2.38V7.42a2.38 2.38 0 0 1 2.38 -2.38ZM9.8 21.36H30.2a5.44 5.44 0 0 1 5.44 5.44V32.58a5.44 5.44 0 0 1 -5.44 5.44H9.8a5.44 5.44 0 0 1 -5.44 -5.44V26.8a5.44 5.44 0 0 1 5.44 -5.44ZM9.8 24.42H30.2a2.38 2.38 0 0 1 2.38 2.38V32.58a2.38 2.38 0 0 1 -2.38 2.38H9.8a2.38 2.38 0 0 1 -2.38 -2.38V26.8a2.38 2.38 0 0 1 2.38 -2.38Z';
const BACK = 'M2 6.4Q2 4.2 4.2 4.2H8.4L11 6.6H19.8Q22 6.6 22 8.8V17.8Q22 20 19.8 20H4.2Q2 20 2 17.8Z';
const FRONT = 'M2 11.4Q2 9.4 4 9.4H20Q22 9.4 22 11.4V17.8Q22 20 19.8 20H4.2Q2 20 2 17.8Z';
export const GLYPHS = {
  favorite: 'M12 21C8.8 18.4 2 13.5 2 8.5 2 2.3 9.4 1.1 12 6c2.6-4.9 10-3.7 10 2.5 0 5-6.8 9.9-10 12Z',
  recent: 'M2 3.2 4.2 5.4A10 10 0 1 1 2.6 15l2.6-.9A7.3 7.3 0 1 0 6.1 7.3L8.8 10H2ZM11 7h2.3v4.6l3.3 2.2-1.2 2-4.4-3Z',
  media: 'M4 4h16q3 0 3 3v10q0 3-3 3H4q-3 0-3-3V7q0-3 3-3Zm5.5 3.2v9.6l7.2-4.8Z',
  gba: 'M3.6 5.5Q12 3 20.4 5.5 24 6.7 23.6 13l-.7 4.1q-.7 3-4.3 1.8L16 18H8l-2.6.9q-3.6 1.2-4.3-1.8L.4 13Q0 6.7 3.6 5.5Zm4 2V16h8.8V7.5ZM3.2 9v1.5H1.8v1.8h1.4v1.5H5v-1.5h1.4v-1.8H5V9Zm15.9 2.1a1.2 1.2 0 1 0 .01 0Zm2.1-2.6a1.2 1.2 0 1 0 .01 0Z',
  ds: 'M4 1h16q1 0 1 1v8.9H3V2q0-1 1-1Zm3.5 2v6h9V3ZM3 13h18v9q0 1-1 1H4q-1 0-1-1Zm4.5 1.8V21h9v-6.2Zm-2.4 1.5a1 1 0 1 0 .01 0Zm13.8.3a1 1 0 1 0 .01 0Z',
  ps2: 'M1 7 6 3h17l-5 4ZM1 8.5h17v6.7H1Zm1.8 1.9v1.7h8v-1.7Zm11.2 0v1.7h2.1v-1.7ZM3 16.5h15v4.2H3Zm1.3 1.2v1.6h3v-1.6Zm4.5 0v1.6h3v-1.6ZM19.4 8l3.6-2.9v8.3l-3.6 3Zm0 9.8 2.5-2v2.8l-2.5 2Z',
  switch: 'M6.5 5H4a3.5 3.5 0 0 0-3.5 3.5v7A3.5 3.5 0 0 0 4 19h2.5Zm-3 3a1.5 1.5 0 1 0 .01 0ZM8 5h8v14H8Zm1.4 2v10h5.2V7Zm8.1-2H20q3.5 0 3.5 3.5v7Q23.5 19 20 19h-2.5Zm3 8a1.5 1.5 0 1 0 .01 0Z',
};
// Glyph, color, then place and size on a wide and on a tall screen, then turn. Places are parts of half the screen.
// Which games look out of each folder, by their place in games.js.
const INSIDE = { '': [8, 0], favorite: [2, 5], recent: [6, 4], media: [7, 10], gba: [11, 5], ds: [3, 9], ps2: [4, 10], switch: [1, 7] };
const FOLDERS = [
  ['', '#1f78e6', [-.72, .56, -1, 1.2], [-.58, .72, -1, .92], [.22, .5, .09]],
  ['favorite', '#ef3f7c', [.74, .56, 0, 1.3], [.6, .74, 0, .98], [.18, -.55, -.1]],
  ['recent', '#8a5ee8', [-.25, .84, -4, 1], [.02, .98, -4, .85], [.26, .3, -.08]],
  ['media', '#0ea58c', [.27, .86, -4, 1], [-.86, .4, -5, .7], [.3, -.28, .1]],
  ['gba', '#e03a55', [-.76, -.52, 0, 1.25], [-.6, -.7, 0, .95], [-.1, .52, -.08]],
  ['ds', '#0f8fb4', [.24, -.8, -2, 1.05], [.02, -1, -3, .85], [-.1, -.28, .07]],
  ['ps2', '#7657e0', [.78, -.5, -1, 1.2], [.62, -.72, 0, .92], [-.14, -.5, .12]],
  ['switch', '#3f9447', [-.26, -.78, -3, 1.08], [.78, -.36, -4, .8], [-.12, .32, .08]],
];

const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const outExpo = x => x >= 1 ? 1 : 1 - 2 ** (-10 * clamp(x));
const outBack = x => { x = clamp(x) - 1; return 1 + 2.2 * x ** 3 + 1.2 * x ** 2; };

function rounded(w, h, r) {
  const s = new THREE.Shape(), x = -w / 2, y = -h / 2;
  s.moveTo(x + r, y); s.lineTo(x + w - r, y); s.absarc(x + w - r, y + r, r, -Math.PI / 2, 0);
  s.lineTo(x + w, y + h - r); s.absarc(x + w - r, y + h - r, r, 0, Math.PI / 2);
  s.lineTo(x + r, y + h); s.absarc(x + r, y + h - r, r, Math.PI / 2, Math.PI);
  s.lineTo(x, y + r); s.absarc(x + r, y + r, r, Math.PI, Math.PI * 1.5);
  return s;
}

/** Makes folders with two games in each. `cover` gives the picture for a game. */
export async function folderKit(cover) {
  const paint = (color, roughness = .5) => new THREE.MeshPhysicalMaterial({ color, roughness, clearcoat: .3, clearcoatRoughness: .4 });
  const loader = new SVGLoader();
  function solid(d, size, depth, color, box, bevel, roughness) {
    const [path] = loader.parse(`<svg xmlns="http://www.w3.org/2000/svg"><path fill-rule="evenodd" d="${d}"/></svg>`).paths;
    const shape = new THREE.ExtrudeGeometry(SVGLoader.createShapes(path), { depth, bevelEnabled: bevel > 0, bevelSize: bevel, bevelThickness: bevel, bevelSegments: 4, curveSegments: 10 });
    shape.translate(-box / 2, -box / 2, -depth / 2);
    shape.scale(size / box, -size / box, size / box);
    // The flip turns the faces inside out, so two corners of each triangle change places.
    for (const { itemSize: n, array: v, count } of Object.values(shape.attributes)) {
      for (let i = 0; i < count; i += 3) for (let j = 0; j < n; j++) {
        const p = (i + 1) * n + j, q = (i + 2) * n + j;
        [v[p], v[q]] = [v[q], v[p]];
      }
    }
    return new THREE.Mesh(shape, paint(color, roughness));
  }

  const face = new THREE.ShapeGeometry(rounded(1.12, 1.4, .09), 8);
  const { uv, position } = face.attributes;
  for (let i = 0; i < uv.count; i++) uv.setXY(i, position.getX(i) / 1.12 + .5, position.getY(i) / 1.4 + .5);
  const block = new THREE.ExtrudeGeometry(rounded(1.12, 1.4, .09), { depth: .05, bevelEnabled: false, curveSegments: 8 });
  const prints = {};
  await Promise.all([...new Set(Object.values(INSIDE).flat())].map(async i => {
    const sheet = document.createElement('canvas'); sheet.width = 448; sheet.height = 560;
    const pen = sheet.getContext('2d'), art = await cover(i);
    pen.fillStyle = '#fdfdfb'; pen.fillRect(0, 0, 448, 560);
    // A cover keeps its shape and stands at the top, where it looks out of the folder.
    const size = Math.min(412 / art.width, 524 / art.height), w = art.width * size, h = art.height * size;
    pen.imageSmoothingQuality = 'high';
    pen.beginPath(); pen.roundRect(224 - w / 2, 18, w, h, 12); pen.clip();
    pen.drawImage(art, 224 - w / 2, 18, w, h);
    const print = new THREE.CanvasTexture(sheet);
    print.colorSpace = THREE.SRGBColorSpace; print.anisotropy = 8;
    prints[i] = print;
  }));
  function card(i, x, y, z, turn) {
    const group = new THREE.Group(), body = new THREE.Mesh(block, paint('#eef1f1'));
    body.position.z = -.052;
    group.add(body, new THREE.Mesh(face, new THREE.MeshStandardMaterial({ map: prints[i], roughness: .55 })));
    group.position.set(x, y, z); group.rotation.set(-.03, 0, turn);
    group.userData.y = y;
    return group;
  }

  return (glyph, hex) => {
    const group = new THREE.Group(), color = new THREE.Color(hex);
    const back = solid(BACK, 3, 1, color.clone().multiplyScalar(.8), 24, .3, .42);
    back.position.set(0, .1, -.42);
    const [left, right] = INSIDE[glyph], cards = [card(left, -.42, .62, -.2, .13), card(right, .45, .56, -.12, -.1)];
    const pocket = new THREE.Group();
    pocket.position.set(0, -.02, .16); pocket.rotation.x = .1;
    const sign = solid(glyph ? GLYPHS[glyph] : MARK, glyph ? .94 : .86, glyph ? .8 : 1.2, '#ffffff', glyph ? 24 : 40, 0, .4);
    sign.position.set(0, -.36, .2);
    pocket.add(solid(FRONT, 3, 2.2, color, 24, .4, .28), sign);
    group.add(back, ...cards, pocket);
    Object.assign(group.userData, { cards, pocket });
    return group;
  };
}

export async function makeFolders(canvas, lite, cover) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(30, 1, 1, 100);
  scene.environment = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), .04).texture;
  scene.environmentIntensity = .62;
  const sun = new THREE.DirectionalLight(0xffffff, 1.75);
  sun.position.set(-3, 6, 8); scene.add(sun);
  camera.position.z = 20;

  const make = await folderKit(cover);
  const folders = FOLDERS.map(([glyph, hex, wide, tall, turn], i) => {
    const group = make(glyph, hex);
    Object.assign(group.userData, { wide, tall, turn, i, lift: 0, spin: 0, spinTo: 0 });
    scene.add(group);
    return group;
  });

  const ray = new THREE.Raycaster(), mouse = new THREE.Vector2(9, 9), ease = new THREE.Vector2();
  let half = 5.36, aspect = 1, over = null, sharp = lite ? 1.5 : 2, count = -10, spent = 0;
  return {
    /** Draws fewer pixels when frames take too long. `whole` is the time since the last frame in milliseconds. */
    pace(whole) {
      if (whole > 250 || ++count <= 0) return;
      spent += whole;
      if (count < 30) return;
      if (spent / count > 20 && sharp > .8) { sharp *= .75; this.resize(); }
      count = -5; spent = 0;
    },
    resize() {
      const { clientWidth: w, clientHeight: h } = canvas;
      if (!w || !h) return;
      renderer.setPixelRatio(Math.min(devicePixelRatio, sharp));
      renderer.setSize(w, h, false);
      camera.aspect = aspect = w / h; camera.updateProjectionMatrix();
    },
    /** The pointer, from -1 to 1 on both sides. Returns true over a folder. */
    point(x, y) {
      mouse.set(x, y); ray.setFromCamera(mouse, camera);
      const hit = Math.abs(x) <= 1 && ray.intersectObjects(folders, true)[0];
      over = hit ? folders.find(f => { let o = hit.object; while (o && o !== f) o = o.parent; return o; }) : null;
      return !!over;
    },
    press() { if (over) { over.userData.spinTo += Math.PI * 2; over.userData.lift = 1.6; } return !!over; },
    /** `age` is the time since the burst, `leave` goes to 1 as the scene scrolls away. */
    draw(age, passed, leave, calm) {
      const soft = 1 - Math.exp(-passed * 9), tall = aspect < .95;
      ease.lerp(Math.abs(mouse.x) <= 1 ? mouse : new THREE.Vector2(), 1 - Math.exp(-passed * 4));
      const out = calm ? 1 : outExpo(age / 1.15), time = calm ? 0 : age;
      for (const f of folders) {
        const u = f.userData, [x, y, z, size] = tall ? u.tall : u.wide;
        const far = (20 - z) / 20, spread = out * (1 + leave * .55);
        const across = half * Math.min(aspect, 2) * far;
        f.position.set(x * across * spread + ease.x * (z + 5) * -.05, y * half * far * spread + Math.sin(time * .9 + u.i) * .1 + leave * u.i % 3, z * out + leave * 5);
        const grown = calm ? 1 : clamp(outBack((age - u.i * .03) / .7), 0, 1.2);
        f.scale.setScalar(Math.max(.001, size * grown * (tall ? clamp(aspect * 1.25, .5, 1) : clamp(aspect / 1.6, .72, 1))));
        u.lift += ((f === over ? 1 : 0) - u.lift) * soft;
        u.spin += (u.spinTo - u.spin) * (1 - Math.exp(-passed * 5));
        f.rotation.set(u.turn[0] + Math.sin(time * .8 + u.i * 1.7) * .07 - ease.y * .12, u.turn[1] * (1 - u.lift * .5) + (1 - out) * 3.2 + Math.cos(time * .7 + u.i) * .1 + ease.x * .22 + u.spin, u.turn[2] + Math.sin(time * .6 + u.i * 2.1) * .05);
        u.pocket.rotation.x = .1 + u.lift * .16;
        u.cards.forEach((c, j) => {
          const up = calm ? 1 : outBack((age - .35 - u.i * .03 - j * .07) / .6);
          c.position.y = c.userData.y - (1 - up) + Math.sin(time * 1.3 + u.i + j) * .02 + u.lift * (.34 + j * .12);
        });
      }
      renderer.render(scene, camera);
    },
  };
}
