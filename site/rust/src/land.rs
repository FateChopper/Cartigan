//! The landscapes of tiles behind the sections. Every section has a still picture of its landscape,
//! and what is in view is drawn over it so that its tiles can move. The graphics chip does all of
//! the movement, so a frame costs the processor next to nothing.

use crate::dom::{self, on};
use crate::folders::SIGNS;
use crate::gl::{self, Gl, Mesh, Paint, Program};
use crate::math::{M4, V3, add, color, flat, lens, lighter, look, mul, place, point, raw, scale, smooth, turn, undo};
use crate::shape;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlCanvasElement, HtmlElement, PointerEvent, WebGlFramebuffer, WebGlTexture};

/// Height of a picture for a width of 1.
pub const SHAPE: f32 = 0.68;
const SUN: V3 = [-14., 22., 16.];
const SHADOW: i32 = 4096;
/// Seconds until the tiles of a landscape move in full.
const REST: f32 = 1.4;

struct Look {
    name: &'static str,
    ground: bool,
    from: [&'static str; 4],
    fog: &'static str,
    turn: V3,
    high: f64,
    lamps: bool,
}
const fn wall(name: &'static str, from: [&'static str; 4], fog: &'static str, turn: V3, high: f64) -> Look {
    Look { name, ground: false, from, fog, turn, high, lamps: false }
}
const LOOKS: [Look; 7] = [
    // Low over the hills, under an open sky.
    Look { ground: true, ..wall("hills", ["#0fa58f", "#35c78f", "#1fb7c4", "#1f8fe0"], "#a9e6ef", [-std::f32::consts::FRAC_PI_2, 0., 0.], 3.2) },
    // Walls that swell toward the viewer.
    wall("sea", ["#0f5fd0", "#1f86ec", "#12a6d8", "#0d49ae"], "#0a3f98", [-0.34, 0.38, 0.1], 2.3),
    wall("berry", ["#d92a66", "#f0508a", "#a13fd6", "#c21d58"], "#7d1250", [-0.46, 0.24, 0.16], 2.3),
    wall("leaf", ["#0a9a83", "#2fbf7a", "#0fb3a6", "#12876f"], "#075e58", [-0.52, 0.2, 0.1], 2.5),
    wall("sun", ["#f28a1c", "#f6ab2a", "#ee5a3a", "#e8443f"], "#b9352c", [-0.55, 0.16, 0.12], 2.6),
    Look { lamps: true, ..wall("neon", ["#0a1416", "#0c1a1d", "#091113", "#0d2023"], "#000000", [-0.46, 0.3, 0.06], 2.8) },
    wall("dusk", ["#6a4ad6", "#8a63f0", "#4b3bbd", "#b45ae0"], "#33268f", [-0.34, 0.36, -0.08], 2.3),
];
const GLOW: [&str; 3] = ["#22f0c8", "#3b8dff", "#a45cff"];
const LAMPS: [V3; 3] = [[-10., -3., 5.5], [9., 2., 5.5], [1., 8., 5.5]];
const SKY: [&str; 3] = ["#1673d6", "#39a9ee", "#bdf0f3"];
/// Where the moon stands over the hills: its place in the picture from 0 to 1, and the way its light comes from.
const MOON: [f32; 2] = [0.5, 0.785];
const MOONLIGHT: V3 = [-3., 17., -21.];
/// Seconds that dusk and dawn take when the theme changes.
const DUSK: f32 = 0.9;

/// The light in a landscape. The three themes only differ in these numbers, so night costs no more to draw than day.
#[derive(Clone, Copy)]
struct Air {
    /// Goes over the color of every tile.
    tiles: V3,
    from: V3,
    sun: V3,
    room: f32,
    fog: V3,
    signs: V3,
    /// What the signs that are lit at night send out, and what the others do.
    lit: V3,
    unlit: V3,
    puffs: V3,
    haze: V3,
    sky: [V3; 3],
    stars: f32,
}

impl Air {
    /// The light of a theme: 0 is Light, 1 is Dark and 2 is AMOLED.
    fn new(look: &Look, theme: usize) -> Self {
        let day = Self {
            tiles: [1.; 3],
            from: SUN,
            sun: [if look.ground { 2.1 } else if look.lamps { 1. } else { 1.55 }; 3],
            room: if look.lamps { 0.3 } else { 0.6 },
            fog: raw(look.fog),
            signs: [1.; 3],
            lit: [0.; 3],
            unlit: [0.; 3],
            puffs: [1.; 3],
            haze: gl::dim("#bfe6f5", 0.28),
            sky: SKY.map(raw),
            stars: 0.,
        };
        // The neon tiles are a night of their own.
        let Some((_, glow, fogs)) = NIGHTS.iter().find(|n| n.0 == look.name).filter(|_| theme > 0) else { return day };
        let black = theme > 1;
        let by = if black { 0.4 } else { 1. };
        Self {
            tiles: scale(if look.ground { [0.3, 0.42, 0.8] } else { [0.42, 0.42, 0.55] }, if black { 0.3 } else { 1. }),
            from: if look.ground { MOONLIGHT } else { SUN },
            sun: scale([0.62, 0.78, 1.], if look.ground { 1.7 } else { 0.85 } * if black { 0.7 } else { 1. }),
            room: if black { 0.05 } else { 0.11 },
            fog: raw(fogs[theme - 1]),
            signs: scale([0.55, 0.62, 0.8], by),
            lit: gl::dim(glow, if black { 0.8 } else { 1. }),
            unlit: gl::dim(glow, if black { 0.02 } else { 0.05 }),
            puffs: scale([0.13, 0.22, 0.6], by),
            haze: gl::dim("#33508f", if black { 0.07 } else { 0.28 }),
            sky: if black { ["#000000", "#02040c", "#0a1630"] } else { ["#070f33", "#132a68", "#3a5fa8"] }.map(raw),
            stars: 1.,
        }
    }

    fn mix(&self, to: &Self, by: f32) -> Self {
        let one = |a: f32, b: f32| a + (b - a) * by;
        let three = |a: V3, b: V3| [0, 1, 2].map(|i| one(a[i], b[i]));
        Self {
            tiles: three(self.tiles, to.tiles),
            from: three(self.from, to.from),
            sun: three(self.sun, to.sun),
            room: one(self.room, to.room),
            fog: three(self.fog, to.fog),
            signs: three(self.signs, to.signs),
            lit: three(self.lit, to.lit),
            unlit: three(self.unlit, to.unlit),
            puffs: three(self.puffs, to.puffs),
            haze: three(self.haze, to.haze),
            sky: [0, 1, 2].map(|i| three(self.sky[i], to.sky[i])),
            stars: one(self.stars, to.stars),
        }
    }
}

/// How signs shine at night, and the dark behind the tiles in the themes Dark and AMOLED.
const NIGHTS: [(&str, &str, [&str; 2]); 6] = [
    ("hills", "#ffc766", ["#27457f", "#060d1e"]),
    ("sea", "#74dcff", ["#04132f", "#000000"]),
    ("berry", "#ff8cc4", ["#260620", "#000000"]),
    ("leaf", "#8dffc4", ["#02211f", "#000000"]),
    ("sun", "#ffb35c", ["#300d0c", "#000000"]),
    ("dusk", "#c5a6ff", ["#0f0a34", "#000000"]),
];

struct World {
    look: &'static Look,
    camera: M4,
    view: M4,
    lens: M4,
    land: M4,
    tiles: Vec<Mesh>,
    signs: Vec<(Mesh, Paint)>,
    clouds: Option<Mesh>,
}

fn wave(high: f64, x: f64, y: f64) -> f64 {
    let sum = (x * 0.19 + y * 0.11).sin() + (y * 0.23 - x * 0.07 + 1.3).sin() * 0.8 + (x * 0.09 - y * 0.16 + 4.).sin() * 0.9;
    sum / 2.7 * high
}

impl World {
    fn new(gl: &Gl, look: &'static Look) -> Option<Self> {
        // The same numbers every time, so that the still picture shows the same tiles.
        let mut seed: u64 = 7;
        let mut random = || {
            seed = seed * 16807 % 2147483647;
            seed as f64 / 2147483647.
        };
        let (wide, deep, low) = if look.ground { (92, 86, 10) } else { (46, 34, 17) };
        // Tiles near the horizon get a simpler shape.
        let split = if look.ground { wide * 34 } else { wide * deep };
        let colors = look.from.map(color);
        let mut tiles = [Vec::new(), Vec::new()];
        let mut signs = vec![Vec::new(); 7];
        for i in 0..wide * deep {
            let (a, b) = (i as f64 % wide as f64 - (wide / 2) as f64, (i / wide) as f64 - low as f64);
            let more = if random() < 0.14 { 0.35 + random() * 0.5 } else { random() * 0.12 };
            let rest = wave(look.high, a, b) + more + if look.ground && b > 26. { (b - 26.) * 0.07 } else { 0. };
            let u = ((a * 0.13 + b * 0.09).sin() + (b * 0.15 - a * 0.05 + 2.).sin()) / 4. + 0.5;
            let n = (u * 2.999).min(2.999);
            let m = (n.floor() as usize).min(2);
            let mixed = add(colors[m], scale(crate::math::sub(colors[m + 1], colors[m]), (n - n.floor()) as f32));
            let paint = lighter(mixed, ((random() - 0.5) * 0.07) as f32);
            let at = [a as f32, b as f32, rest as f32];
            tiles[usize::from(i >= split)].extend(at.into_iter().chain(paint));
            if random() < 0.24 {
                signs[(random() * 7.) as usize].extend(at.into_iter().chain([1.; 3]));
            }
        }
        let clouds = look.ground.then(|| {
            let mut puffs: Vec<f32> = Vec::new();
            for i in 0..16 {
                let n = 6 + (random() * 5.) as usize;
                let one: Vec<[f64; 4]> = (0..n).map(|j| {
                    let u = j as f64 / (n - 1) as f64 * 2. - 1.;
                    let r = (1.25 - u * u * 0.75) * (1.3 + random() * 0.6);
                    [r, u * n as f64 * 0.62, r * 0.55 + random() * 0.4, random() * 1.6]
                }).collect();
                let at = [(i as f64 + random() * 0.8) / 16. * 120. - 60., 13. + random() * 22., -58. - random() * 22.];
                let size = 1. + random() * 1.1;
                for [r, x, y, z] in one {
                    puffs.extend([at[0] + x * size, at[1] + y * size, at[2] + z * size].map(|x| x as f32));
                    puffs.extend([r * 1.15 * size, r * size, r * size].map(|x| x as f32));
                }
            }
            Mesh::many(gl, &shape::ball(40, 28), &puffs)
        }).flatten();
        // The underside of a tile is never in view.
        let near = shape::tile(0.94, 2.8, 0.21, 0.07, 3).above(-2.86);
        let far = shape::tile(0.94, 2.8, 0.21, 0.07, 1).above(-2.86);
        let [front, back] = tiles;
        let mut meshes = vec![Mesh::many(gl, &near, &front)?];
        if !back.is_empty() {
            meshes.push(Mesh::many(gl, &far, &back)?);
        }
        let mut marks = Vec::new();
        for (i, places) in signs.iter().enumerate() {
            let paint = if look.lamps {
                Paint { glow: gl::dim(GLOW[i % 3], 1.5), ..Paint::new([0.; 3], 1., 0., 0.) }
            } else {
                Paint::new([1.; 3], 0.3, 0.4, 0.)
            };
            marks.push((Mesh::many(gl, &shape::glyph(SIGNS[i + 1].1, 0.5), places)?, paint));
        }
        let camera = if look.ground { self::look([0., 7.6, 15.], [0., 4.6, -16.]) } else { self::look([0., 0., 22.], [0.; 3]) };
        Some(Self {
            look,
            camera,
            view: undo(&camera),
            lens: lens(if look.ground { 46. } else { 34. }, 1. / SHAPE, 0.5, 200.),
            land: place([0., 0., if look.ground { 6. } else { -2. }], look.turn, 1.),
            tiles: meshes,
            signs: marks,
            clouds,
        })
    }

    /// The tile under a point of the picture, from -1 to 1 on both sides.
    fn find(&self, x: f32, y: f32) -> Option<[f32; 2]> {
        let back = undo(&self.land);
        let ray = [x / self.lens[0], y / self.lens[5], -1.];
        let from = point(&back, [self.camera[12], self.camera[13], self.camera[14]]);
        let to = crate::math::unit(turn(&back, turn(&self.camera, ray)));
        if to[2] > -0.02 {
            return None;
        }
        // Goes along the line of sight to the first tile in its way, also far off, where hills hide what is behind them.
        let (tall, ground) = (self.look.high as f32, self.look.ground);
        let spot = |n: f32| [from[0] + to[0] * n, from[1] + to[1] * n];
        let under = |n: f32| {
            let [x, y] = spot(n);
            let rise = if ground && y > 26. { (y - 26.) * 0.07 } else { 0. };
            from[2] + to[2] * n < wave(self.look.high, x.into(), y.into()) as f32 + rise
        };
        let last = (-tall - from[2]) / to[2];
        let mut a = ((tall + 1. + if ground { 4. } else { 0. } - from[2]) / to[2]).max(0.);
        let mut b = a;
        let step = (last - a) / 48.;
        while b < last && !under(b) {
            a = b;
            b += step.max(0.01);
        }
        for _ in 0..8 {
            let n = (a + b) / 2.;
            if under(n) { b = n } else { a = n }
        }
        Some(spot(b))
    }
}

/// What a frame needs to know about the movement.
#[derive(Clone, Copy, Default)]
struct Motion {
    time: f32,
    amount: f32,
    finger: V3,
    rings: [f32; 24],
}

struct Programs {
    tiles: Program,
    lamps: Program,
    puffs: Program,
    depth: Program,
    sky: Program,
}

const SKY_VERTEX: &str = "out vec2 at; void main() { at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.; gl_Position = vec4(at * 2. - 1., 1, 1); }";
const SKY_FRAGMENT: &str = "precision highp float; in vec2 at; uniform vec3 top, middle, bottom; uniform float stars; uniform vec2 moon; out vec4 result;
float noise(vec2 p) { p = fract(p * vec2(.1031, .1030)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.y); }
void main() {
  float h = clamp((1. - at.y) * 1.28, 0., 1.) * 2.;
  vec3 c = h < 1. ? mix(top, middle, h) : mix(middle, bottom, h - 1.);
  if (stars > 0.) {
    vec2 p = vec2(at.x, at.y * .68), g = p * 62., cell = floor(g);
    float kind = noise(cell), size = .05 + .11 * pow(noise(cell + 7.), 5.);
    vec2 spot = .25 + .5 * vec2(noise(cell + 3.), noise(cell + 5.));
    c += step(.56, kind) * (.35 + .65 * noise(cell + 11.)) * smoothstep(size, size * .35, distance(g - cell, spot)) * stars * smoothstep(1.75, .7, h) * vec3(.85, .93, 1);
    float far = distance(p, moon * vec2(1, .68));
    c += stars * (vec3(.32, .45, .75) * exp(-far * 13.) + vec3(.1, .16, .34) * exp(-far * 4.));
    c = mix(c, vec3(1, .97, .86) - .16 * smoothstep(.012, .0, distance(p, moon * vec2(1, .68) + vec2(.012, .008))) - .1 * smoothstep(.009, .0, distance(p, moon * vec2(1, .68) - vec2(.013, .006))), stars * smoothstep(.0365, .035, far));
    c += (noise(gl_FragCoord.xy) - .5) / 255.;
  }
  result = vec4(c, 1);
}";
const DEPTH_FRAGMENT: &str = "precision mediump float; void main() {}";

/// One canvas with everything it needs to draw any landscape.
struct Stage {
    canvas: HtmlCanvasElement,
    gl: Gl,
    programs: Programs,
    ready: bool,
    shadow: (WebGlFramebuffer, WebGlTexture),
    worlds: HashMap<&'static str, World>,
}

impl Stage {
    fn new(quick_only: bool) -> Result<Self, String> {
        let canvas: HtmlCanvasElement = dom::make("canvas", "land");
        let gl = gl::open(&canvas, quick_only)?;
        let make = || -> Option<Self> {
            let (vertex, fragment) = (include_str!("solid.vert"), include_str!("solid.frag"));
            let programs = Programs {
                tiles: Program::new(&gl, vertex, fragment, &["TILES"])?,
                lamps: Program::new(&gl, vertex, fragment, &["TILES", "LAMPS"])?,
                puffs: Program::new(&gl, vertex, fragment, &["PUFFS"])?,
                depth: Program::new(&gl, vertex, DEPTH_FRAGMENT, &["TILES", "DEPTH"])?,
                sky: Program::new(&gl, SKY_VERTEX, SKY_FRAGMENT, &[])?,
            };
            gl::room(&gl)?;
            let shadow = gl.create_texture()?;
            gl.active_texture(Gl::TEXTURE1);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&shadow));
            gl.tex_storage_2d(Gl::TEXTURE_2D, 1, Gl::DEPTH_COMPONENT24, SHADOW, SHADOW);
            gl::reading(&gl, Gl::LINEAR, Gl::LINEAR);
            gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_COMPARE_MODE, Gl::COMPARE_REF_TO_TEXTURE as i32);
            let frame = gl.create_framebuffer()?;
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
            gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::DEPTH_ATTACHMENT, Gl::TEXTURE_2D, Some(&shadow), 0);
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            Some(Self { canvas, gl: gl.clone(), programs, ready: false, shadow: (frame, shadow), worlds: HashMap::new() })
        };
        make().ok_or_else(|| "WebGL gave nothing".into())
    }

    /// Whether the programs are built. Until then the still picture shows, so nothing waits for them.
    fn ready(&mut self) -> Result<bool, String> {
        let all = [&self.programs.tiles, &self.programs.lamps, &self.programs.puffs, &self.programs.depth, &self.programs.sky];
        if !self.ready && all.iter().all(|p| p.ready()) {
            if let Some(fault) = all.iter().find_map(|p| p.fault()) {
                return Err(fault);
            }
            self.ready = true;
        }
        Ok(self.ready)
    }

    fn world(&mut self, name: &str) -> Option<&World> {
        let look = LOOKS.iter().find(|look| look.name == name)?;
        if !self.worlds.contains_key(look.name) {
            self.worlds.insert(look.name, World::new(&self.gl, look)?);
        }
        self.worlds.get(look.name)
    }

    /// Draws a landscape. `frame` is where the whole picture lies on the canvas in pixels, which may
    /// reach over its edges, and `strip` is the part of the canvas that is in view, from bottom to top.
    fn draw(&mut self, name: &str, motion: &Motion, frame: [i32; 4], strip: [i32; 2], (was, now, change): (usize, usize, f32)) {
        if self.world(name).is_none() {
            return;
        }
        let (gl, world, programs) = (&self.gl, &self.worlds[name], &self.programs);
        let look = world.look;
        let air = Air::new(look, now);
        let air = if change < 1. { Air::new(look, was).mix(&air, smooth(change)) } else { air };
        let sun = undo(&self::look(air.from, [0.; 3]));
        let light = mul(&flat(34., 0.5, 90.), &sun);
        let move_with = |program: &Program| {
            program.begin();
            program.one("time", motion.time * if look.ground { 0.7 } else { 1. });
            program.one("amount", motion.amount);
            program.three("finger", &motion.finger);
            program.three("rings", &motion.rings);
        };

        // First the tiles as the sun sees them, for their shadows.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.shadow.0));
        gl.disable(Gl::SCISSOR_TEST);
        gl.viewport(0, 0, SHADOW, SHADOW);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.cull_face(Gl::FRONT);
        move_with(&programs.depth);
        programs.depth.sixteen("toView", &world.land);
        programs.depth.sixteen("toScreen", &light);
        for tiles in &world.tiles {
            tiles.draw();
        }
        gl.cull_face(Gl::BACK);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);

        gl.enable(Gl::SCISSOR_TEST);
        gl.scissor(0, strip[0], self.canvas.width() as i32, strip[1] - strip[0]);
        gl.viewport(frame[0], frame[1], frame[2], frame[3]);
        let fog = air.fog;
        gl.clear_color(fog[0], fog[1], fog[2], 1.);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        let program = if look.lamps { &programs.lamps } else { &programs.tiles };
        move_with(program);
        program.light(air.from, air.sun, air.room, &world.camera);
        program.sixteen("toView", &mul(&world.view, &world.land));
        program.sixteen("toScreen", &world.lens);
        // From a tile to its place in the shadow picture, from 0 to 1.
        let half = [0.5, 0., 0., 0., 0., 0.5, 0., 0., 0., 0., 0.5, 0., 0.5, 0.5, 0.5, 1.];
        program.sixteen("toLight", &mul(&half, &mul(&light, &world.land)));
        program.slot("shadows", 1);
        program.three("fog", &fog);
        program.two("fogFrom", if look.ground { [22., 78.] } else { [24., 46.] });
        if look.lamps {
            let at: Vec<f32> = LAMPS.iter().flat_map(|at| point(&world.view, *at)).collect();
            let colors: Vec<f32> = GLOW.iter().flat_map(|c| gl::dim(c, 420.)).collect();
            program.three("lampAt", &at);
            program.three("lampColor", &colors);
        }
        program.paint(&Paint::new(air.tiles, 0.3, 0.7, 0.22));
        for tiles in &world.tiles {
            tiles.draw();
        }
        for (i, (sign, paint)) in world.signs.iter().enumerate() {
            let glow = if i % 3 == 0 { air.lit } else { air.unlit };
            program.paint(&if look.lamps { *paint } else { Paint { color: air.signs, glow, ..*paint } });
            sign.draw();
        }
        if let Some(clouds) = &world.clouds {
            let program = &programs.puffs;
            program.begin();
            program.light(air.from, air.sun, air.room, &world.camera);
            program.sixteen("toView", &world.view);
            program.sixteen("toScreen", &world.lens);
            program.paint(&Paint { glow: air.haze, ..Paint::new(air.puffs, 1., 0., 0.) });
            clouds.draw();
            // The sky fills what is still empty.
            programs.sky.begin();
            for (name, color) in ["top", "middle", "bottom"].into_iter().zip(air.sky) {
                programs.sky.three(name, &color);
            }
            programs.sky.one("stars", air.stars);
            programs.sky.two("moon", MOON);
            gl.depth_func(Gl::LEQUAL);
            gl.draw_arrays(Gl::TRIANGLES, 0, 3);
            gl.depth_func(Gl::LESS);
        }
    }
}

/// A section with a landscape of its own.
struct Place {
    el: HtmlElement,
    world: String,
    /// Which canvas draws it.
    stage: Option<usize>,
    since: f32,
    spot: [f32; 2],
    to: Option<[f32; 2]>,
    /// Where the mouse is in the window. The tile under it changes while the page scrolls.
    mouse: Option<[f64; 2]>,
    press: f32,
    rings: Vec<[f32; 3]>,
}

pub struct Land {
    places: Vec<Place>,
    stages: Vec<Stage>,
    quick_only: bool,
    gone: bool,
    ending: bool,
    time: f32,
    scroll: f64,
    /// Sections in view, as their number and how much of them or of the view that is.
    seen: Vec<(usize, f64)>,
    drew: usize,
    /// The theme before, the theme now, and how far the change is.
    air: (usize, usize, f32),
}

impl Land {
    /// `still` names the section that keeps its picture. With `forced` it also draws without a graphics chip.
    pub fn new(sections: &[HtmlElement], still: &str, forced: bool, theme: usize) -> Option<Rc<RefCell<Self>>> {
        let first = match Stage::new(!forced) {
            Ok(stage) => stage,
            // The pictures stay.
            Err(_) => return None,
        };
        let places = sections.iter().filter(|s| s.id() != still).filter_map(|el| {
            let world = el.get_attribute("data-world")?;
            Some(Place {
                el: el.clone(), world, stage: None, since: 0., spot: [0.; 2], to: None, mouse: None, press: 0., rings: Vec::new(),
            })
        }).collect();
        let land = Rc::new(RefCell::new(Self {
            places, stages: vec![first], quick_only: !forced, gone: false, ending: false, time: 0., scroll: 0., seen: Vec::new(), drew: 0, air: (theme, theme, 1.),
        }));
        for i in 0..land.borrow().places.len() {
            let el = land.borrow().places[i].el.clone();
            let own = land.clone();
            on(&el, "pointermove", move |e: PointerEvent| {
                if e.pointer_type() == "mouse" {
                    own.borrow_mut().places[i].mouse = Some([e.client_x().into(), e.client_y().into()]);
                }
            });
            let own = land.clone();
            on(&el, "pointerleave", move |_: PointerEvent| own.borrow_mut().places[i].mouse = None);
            let own = land.clone();
            on(&el, "click", move |e: PointerEvent| {
                let target = e.target().and_then(|t| t.dyn_into::<Element>().ok());
                if target.is_some_and(|t| t.closest("a, button, label, input").ok().flatten().is_some()) {
                    return;
                }
                let mut own = own.borrow_mut();
                if let Some([x, y]) = own.find(i, [e.client_x().into(), e.client_y().into()]) {
                    let rings = &mut own.places[i].rings;
                    rings.push([x, y, 0.]);
                    if rings.len() > 8 {
                        rings.remove(0);
                    }
                }
            });
        }
        Some(land)
    }

    /// Lets it become day or night. With `now` it does not take its time.
    pub fn theme(&mut self, theme: usize, now: bool) {
        if theme != self.air.1 {
            self.air = (self.air.1, theme, 0.);
        }
        if now {
            self.air.2 = 1.;
        }
    }

    fn find(&self, i: usize, at: [f64; 2]) -> Option<[f32; 2]> {
        let stage = &self.stages[self.places[i].stage?];
        let world = stage.worlds.get(self.places[i].world.as_str())?;
        let area = stage.canvas.get_bounding_client_rect();
        let wide = area.width().max(area.height() / f64::from(SHAPE));
        let x = (at[0] - area.x() - area.width() / 2.) / wide * 2.;
        let y = (at[1] - area.y() - area.height() / 2.) / (wide * f64::from(SHAPE)) * -2.;
        world.find(x as f32, y as f32)
    }

    fn stop(&mut self) {
        self.gone = true;
        for stage in self.stages.drain(..) {
            stage.canvas.remove();
            gl::close(&stage.gl);
        }
    }

    /// The section that shows the most, if a landscape moves there.
    pub fn shows(&self) -> Option<&str> {
        let (i, _) = self.seen.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
        let place = &self.places[*i];
        (!self.gone && place.stage.is_some()).then_some(place.world.as_str())
    }
    /// Whether the last frame drew a landscape.
    pub fn active(&self) -> bool {
        self.drew > 0
    }
    pub fn is_gone(&self) -> bool {
        self.gone
    }
    /// Leaves the still pictures, for a graphics chip that is far too slow.
    pub fn give_up(&mut self) {
        self.ending = true;
    }

    /// Draws what is in view. `whole` also draws what is just outside, for when the page stands still after it.
    pub fn draw(&mut self, passed: f32, detail: f64, whole: bool) {
        self.drew = 0;
        if self.gone {
            return;
        }
        if self.stages.iter().any(|s| s.gl.is_context_lost()) {
            return self.stop();
        }
        if self.ending && self.places.iter().all(|p| p.stage.is_none() || p.since <= 0.) {
            return self.stop();
        }
        let view = dom::inner_height();
        let tops: Vec<(f64, f64)> = self.places.iter().map(|p| {
            let area = p.el.get_bounding_client_rect();
            (area.top(), area.bottom())
        }).collect();
        let share = |i: usize| {
            let (top, bottom) = tops[i];
            (bottom.min(view) - top.max(0.)) / (bottom - top).min(view).max(1.)
        };
        self.seen = (0..self.places.len()).map(|i| (i, share(i))).filter(|(_, part)| *part > 0.).collect();
        for (i, place) in self.places.iter_mut().enumerate() {
            // A canvas only leaves a section that nobody sees.
            if share(i) <= 0. && let Some(stage) = place.stage.take() {
                self.stages[stage].canvas.remove();
            }
        }
        let mut free = self.seen.clone();
        free.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (i, _) in free {
            if self.places[i].stage.is_none() && !self.ending {
                self.settle(i);
            }
        }
        // What the page scrolls by until the next frame must be there already.
        let top = tops.first().map_or(0., |t| t.0);
        let spare = 48. + (top - self.scroll).abs() * 2.;
        self.scroll = top;
        self.time += passed;
        self.air.2 = (self.air.2 + passed / DUSK).min(1.);
        let ratio = dom::window().device_pixel_ratio().min(2.) * detail;
        for (i, _) in self.seen.clone() {
            let Some(stage) = self.places[i].stage else { continue };
            let under = self.places[i].mouse.and_then(|at| self.find(i, at));
            let (place, stage) = (&mut self.places[i], &mut self.stages[stage]);
            // Before the picture takes over, the tiles go to rest. There both look the same, so nobody sees the change.
            place.since = if self.ending { place.since.min(REST) - passed * 3.5 } else { place.since + passed };
            place.to = under.or(place.to);
            for ring in &mut place.rings {
                ring[2] += passed;
            }
            place.rings.retain(|ring| ring[2] < 3.5);
            place.press += (f32::from(u8::from(under.is_some())) - place.press) * (1. - (-passed * 7.).exp());
            if let Some(to) = place.to {
                // It follows the pointer, but starts right under it.
                let by = if place.press < 0.02 { 1. } else { 1. - (-passed * 16.).exp() };
                place.spot = [0, 1].map(|k| place.spot[k] + (to[k] - place.spot[k]) * by);
            }
            let mut rings = [-1.; 24];
            for (slot, ring) in rings.chunks_exact_mut(3).zip(&place.rings) {
                slot.copy_from_slice(ring);
            }
            let motion = Motion {
                time: self.time,
                amount: smooth(place.since / REST),
                finger: [place.spot[0], place.spot[1], place.press],
                rings,
            };
            let (w, h) = (f64::from(stage.canvas.client_width()), f64::from(stage.canvas.client_height()));
            if w < 1. || h < 1. {
                continue;
            }
            // Large windows get no more than about four and a half million pixels, a little more than the still pictures have.
            let ratio = ratio.min((4.5e6 / (w * h)).sqrt());
            let (width, height) = ((w * ratio).round(), (h * ratio).round());
            if stage.canvas.width() != width as u32 || stage.canvas.height() != height as u32 {
                stage.canvas.set_width(width as u32);
                stage.canvas.set_height(height as u32);
            }
            // The picture covers the canvas and keeps its shape, like the still one below it.
            let wide = width.max(height / f64::from(SHAPE));
            let high = wide * f64::from(SHAPE);
            let frame = [(width - wide) / 2., (height - high) / 2., wide, high].map(|x| x.round() as i32);
            let area = stage.canvas.get_bounding_client_rect();
            let row = |y: f64| ((area.bottom() - y) * ratio).round().clamp(0., height) as i32;
            let strip = if whole { [0, height as i32] } else { [row(view + spare), row(-spare)] };
            if strip[1] > strip[0] {
                stage.draw(&place.world, &motion, frame, strip, self.air);
                self.drew += 1;
            }
        }
    }

    /// Gives a section one of the two canvases, if there is one.
    fn settle(&mut self, i: usize) {
        let taken = |n: usize| self.places.iter().any(|p| p.stage == Some(n));
        let free = (0..self.stages.len()).find(|&n| !taken(n));
        let n = match free {
            Some(n) => n,
            None if self.stages.len() < 2 => match Stage::new(self.quick_only) {
                Ok(stage) => {
                    self.stages.push(stage);
                    1
                }
                Err(_) => return,
            },
            None => return,
        };
        match self.stages[n].ready() {
            Ok(true) => {}
            Ok(false) => return,
            Err(fault) => {
                dom::warn(&fault.into());
                return self.stop();
            }
        }
        let Ok(Some(world)) = self.places[i].el.query_selector(".world") else { return };
        let canvas = self.stages[n].canvas.clone();
        canvas.set_class_name("land");
        let _ = world.append_child(&canvas);
        dom::next_frame(move |_| dom::next_frame(move |_| dom::class(&canvas, "shown", true)));
        let place = &mut self.places[i];
        (place.stage, place.since, place.press) = (Some(n), 0., 0.);
        place.rings.clear();
    }

    /// Builds one landscape that isn't there yet, so that scrolling to it never has to wait. True when all are done.
    pub fn prepare(&mut self) -> bool {
        for stage in &mut self.stages {
            for look in &LOOKS {
                if !stage.worlds.contains_key(look.name) {
                    stage.world(look.name);
                    return false;
                }
            }
        }
        if self.stages.len() < 2 && !self.gone {
            match Stage::new(self.quick_only) {
                Ok(stage) => self.stages.push(stage),
                Err(_) => return true,
            }
            return false;
        }
        true
    }
}

/// Draws the still picture of a landscape, for the files in worlds/.
pub fn still(name: &str, width: u32, theme: usize) -> Result<HtmlCanvasElement, String> {
    let mut stage = Stage::new(false)?;
    if let Some(fault) = [&stage.programs.tiles, &stage.programs.lamps, &stage.programs.puffs].iter().find_map(|p| p.fault()) {
        return Err(fault);
    }
    let height = (width as f32 * SHAPE).round() as u32;
    stage.canvas.set_width(width);
    stage.canvas.set_height(height);
    let motion = Motion { rings: [-1.; 24], ..Motion::default() };
    stage.draw(name, &motion, [0, 0, width as i32, height as i32], [0, height as i32], (theme, theme, 1.));
    Ok(stage.canvas)
}

