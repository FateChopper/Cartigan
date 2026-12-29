//! The 3D folders: around the headline, at the end of the page, and on the wall of features.

use crate::dom;
use crate::games::picture;
use crate::gl::{self, Gl, Mesh, Paint, Program};
use crate::math::{M4, V3, add, color, cross, dot, lens, mul, place, point, scale, sub, turn, undo};
use crate::shape::{self, Solid};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, WebGlTexture};

const BACK: &str = "M2 6.4Q2 4.2 4.2 4.2H8.4L11 6.6H19.8Q22 6.6 22 8.8V17.8Q22 20 19.8 20H4.2Q2 20 2 17.8Z";
const FRONT: &str = "M2 11.4Q2 9.4 4 9.4H20Q22 9.4 22 11.4V17.8Q22 20 19.8 20H4.2Q2 20 2 17.8Z";
/// The signs on folders and tiles. The first is Cartigan's own mark.
pub const SIGNS: [(&str, &str); 8] = [
    ("", "M9.8 1.98H30.2a5.44 5.44 0 0 1 5.44 5.44V13.2a5.44 5.44 0 0 1 -5.44 5.44H9.8a5.44 5.44 0 0 1 -5.44 -5.44V7.42a5.44 5.44 0 0 1 5.44 -5.44ZM9.8 5.04H30.2a2.38 2.38 0 0 1 2.38 2.38V13.2a2.38 2.38 0 0 1 -2.38 2.38H9.8a2.38 2.38 0 0 1 -2.38 -2.38V7.42a2.38 2.38 0 0 1 2.38 -2.38ZM9.8 21.36H30.2a5.44 5.44 0 0 1 5.44 5.44V32.58a5.44 5.44 0 0 1 -5.44 5.44H9.8a5.44 5.44 0 0 1 -5.44 -5.44V26.8a5.44 5.44 0 0 1 5.44 -5.44ZM9.8 24.42H30.2a2.38 2.38 0 0 1 2.38 2.38V32.58a2.38 2.38 0 0 1 -2.38 2.38H9.8a2.38 2.38 0 0 1 -2.38 -2.38V26.8a2.38 2.38 0 0 1 2.38 -2.38Z"),
    ("favorite", "M12 21C8.8 18.4 2 13.5 2 8.5 2 2.3 9.4 1.1 12 6c2.6-4.9 10-3.7 10 2.5 0 5-6.8 9.9-10 12Z"),
    ("recent", "M2 3.2 4.2 5.4A10 10 0 1 1 2.6 15l2.6-.9A7.3 7.3 0 1 0 6.1 7.3L8.8 10H2ZM11 7h2.3v4.6l3.3 2.2-1.2 2-4.4-3Z"),
    ("media", "M4 4h16q3 0 3 3v10q0 3-3 3H4q-3 0-3-3V7q0-3 3-3Zm5.5 3.2v9.6l7.2-4.8Z"),
    ("gba", "M3.6 5.5Q12 3 20.4 5.5 24 6.7 23.6 13l-.7 4.1q-.7 3-4.3 1.8L16 18H8l-2.6.9q-3.6 1.2-4.3-1.8L.4 13Q0 6.7 3.6 5.5Zm4 2V16h8.8V7.5ZM3.2 9v1.5H1.8v1.8h1.4v1.5H5v-1.5h1.4v-1.8H5V9Zm15.9 2.1a1.2 1.2 0 1 0 .01 0Zm2.1-2.6a1.2 1.2 0 1 0 .01 0Z"),
    ("ds", "M4 1h16q1 0 1 1v8.9H3V2q0-1 1-1Zm3.5 2v6h9V3ZM3 13h18v9q0 1-1 1H4q-1 0-1-1Zm4.5 1.8V21h9v-6.2Zm-2.4 1.5a1 1 0 1 0 .01 0Zm13.8.3a1 1 0 1 0 .01 0Z"),
    ("ps2", "M1 7 6 3h17l-5 4ZM1 8.5h17v6.7H1Zm1.8 1.9v1.7h8v-1.7Zm11.2 0v1.7h2.1v-1.7ZM3 16.5h15v4.2H3Zm1.3 1.2v1.6h3v-1.6Zm4.5 0v1.6h3v-1.6ZM19.4 8l3.6-2.9v8.3l-3.6 3Zm0 9.8 2.5-2v2.8l-2.5 2Z"),
    ("switch", "M6.5 5H4a3.5 3.5 0 0 0-3.5 3.5v7A3.5 3.5 0 0 0 4 19h2.5Zm-3 3a1.5 1.5 0 1 0 .01 0ZM8 5h8v14H8Zm1.4 2v10h5.2V7Zm8.1-2H20q3.5 0 3.5 3.5v7Q23.5 19 20 19h-2.5Zm3 8a1.5 1.5 0 1 0 .01 0Z"),
];
/// Which two games look out of each folder.
const INSIDE: [[usize; 2]; 8] = [[8, 0], [2, 5], [6, 4], [7, 10], [11, 5], [3, 9], [4, 10], [1, 7]];

/// Color, then place and size on a wide and on a tall screen, then turn. Places are parts of half the screen.
struct Spot {
    color: &'static str,
    wide: [f32; 4],
    tall: [f32; 4],
    turn: V3,
}
const SPOTS: [Spot; 8] = [
    Spot { color: "#1f78e6", wide: [-0.72, 0.56, -1., 1.2], tall: [-0.58, 0.72, -1., 0.92], turn: [0.22, 0.5, 0.09] },
    Spot { color: "#ef3f7c", wide: [0.74, 0.56, 0., 1.3], tall: [0.6, 0.74, 0., 0.98], turn: [0.18, -0.55, -0.1] },
    Spot { color: "#8a5ee8", wide: [-0.25, 0.84, -4., 1.], tall: [0.02, 0.98, -4., 0.85], turn: [0.26, 0.3, -0.08] },
    Spot { color: "#0ea58c", wide: [0.27, 0.86, -4., 1.], tall: [-0.86, 0.4, -5., 0.7], turn: [0.3, -0.28, 0.1] },
    Spot { color: "#e03a55", wide: [-0.76, -0.52, 0., 1.25], tall: [-0.6, -0.7, 0., 0.95], turn: [-0.1, 0.52, -0.08] },
    Spot { color: "#0f8fb4", wide: [0.24, -0.8, -2., 1.05], tall: [0.02, -1., -3., 0.85], turn: [-0.1, -0.28, 0.07] },
    Spot { color: "#7657e0", wide: [0.78, -0.5, -1., 1.2], tall: [0.62, -0.72, 0., 0.92], turn: [-0.14, -0.5, 0.12] },
    Spot { color: "#3f9447", wide: [-0.26, -0.78, -3., 1.08], tall: [0.78, -0.36, -4., 0.8], turn: [-0.12, 0.32, 0.08] },
];
/// The folders on the wall: sign, color and turn.
pub const WALL: [(usize, &str, f32); 6] = [
    (4, "#1f78e6", 0.5), (1, "#ef3f7c", -0.5), (2, "#8a5ee8", 0.45), (3, "#0ea58c", -0.45), (5, "#e03a55", 0.5), (7, "#0f8fb4", -0.5),
];

const SUN: V3 = [-3., 6., 8.];
/// The cards at rest: place and turn, the left one first.
const CARDS: [(V3, f32); 2] = [([-0.42, 0.62, -0.2], 0.13), ([0.45, 0.56, -0.12], -0.1)];

/// How one folder stands at the moment.
struct Pose {
    group: M4,
    pocket: f32,
    /// Height and turn of both cards.
    cards: [(f32, f32); 2],
}

/// Everything that folders are made of, on one canvas.
pub struct Kit {
    canvas: HtmlCanvasElement,
    gl: Gl,
    plain: Program,
    printed: Program,
    back: (Mesh, Solid),
    front: (Mesh, Solid),
    signs: Vec<Mesh>,
    block: Mesh,
    face: Mesh,
    prints: HashMap<usize, WebGlTexture>,
}

fn body(path: &str, size: f32, depth: f64, grid: f32, bevel: f64) -> Solid {
    let by = size / grid;
    shape::solid(shape::outlines(path, 10), depth, bevel, 4).moved([-grid / 2., -grid / 2., -depth as f32 / 2.], [by, -by, by])
}

impl Kit {
    /// `which` are the signs whose games are needed.
    pub async fn new(canvas: HtmlCanvasElement, which: &[usize]) -> Result<Self, String> {
        let gl = gl::open(&canvas, false)?;
        let mut games: Vec<usize> = which.iter().flat_map(|&i| INSIDE[i]).collect();
        games.sort_unstable();
        games.dedup();
        let make = || {
            let (vertex, fragment) = (include_str!("solid.vert"), include_str!("solid.frag"));
            gl::room(&gl)?;
            let (back, front) = (body(BACK, 3., 1., 24., 0.3), body(FRONT, 3., 2.2, 24., 0.4));
            let signs = SIGNS.iter().enumerate().map(|(i, (_, path))| {
                Mesh::new(&gl, &if i == 0 { body(path, 0.86, 1.2, 40., 0.) } else { body(path, 0.94, 0.8, 24., 0.) })
            });
            let card = vec![shape::rounded(1.12, 1.4, 0.09, 16)];
            Some(Self {
                canvas: canvas.clone(),
                plain: Program::new(&gl, vertex, fragment, &[])?,
                printed: Program::new(&gl, vertex, fragment, &["PRINT"])?,
                signs: signs.collect::<Option<_>>()?,
                block: Mesh::new(&gl, &shape::solid(card.clone(), 0.05, 0., 0))?,
                face: Mesh::new(&gl, &shape::solid(card, 0., 0., 0))?,
                back: (Mesh::new(&gl, &back)?, back),
                front: (Mesh::new(&gl, &front)?, front),
                prints: HashMap::new(),
                gl: gl.clone(),
            })
        };
        let mut kit = make().ok_or("WebGL gave nothing")?;
        for i in games {
            let art = picture(&i.to_string()).await.map_err(|_| "A cover is missing")?;
            let sheet: HtmlCanvasElement = dom::make("canvas", "");
            sheet.set_width(448);
            sheet.set_height(560);
            let pen = pen(&sheet).ok_or("No canvas")?;
            pen.set_fill_style_str("#fdfdfb");
            pen.fill_rect(0., 0., 448., 560.);
            // A cover keeps its shape and stands at the top, where it looks out of the folder.
            let (w, h) = (f64::from(art.natural_width()), f64::from(art.natural_height()));
            let size = (412. / w).min(524. / h);
            let (w, h) = (w * size, h * size);
            let _ = js_sys::Reflect::set(&pen, &"imageSmoothingQuality".into(), &"high".into());
            pen.begin_path();
            let (x, y, r) = (224. - w / 2., 18., 12.);
            let _ = pen.move_to(x + r, y);
            for [a, b, c, d] in [[x + w, y, x + w, y + h], [x + w, y + h, x, y + h], [x, y + h, x, y], [x, y, x + w, y]] {
                let _ = pen.arc_to(a, b, c, d, r);
            }
            pen.close_path();
            pen.clip();
            let _ = pen.draw_image_with_html_image_element_and_dw_and_dh(&art, x, y, w, h);
            kit.gl.active_texture(Gl::TEXTURE2);
            kit.prints.insert(i, gl::picture(&kit.gl, &sheet).ok_or("No picture")?);
        }
        for program in [&kit.plain, &kit.printed] {
            if let Some(fault) = program.fault() {
                return Err(fault);
            }
        }
        Ok(kit)
    }

    fn begin(&self, camera: &M4, lens: &M4) {
        self.gl.viewport(0, 0, self.canvas.width() as i32, self.canvas.height() as i32);
        self.gl.clear_color(0., 0., 0., 0.);
        self.gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        for program in [&self.plain, &self.printed] {
            program.begin();
            program.light(SUN, [1.75; 3], 0.62, camera);
            program.sixteen("toScreen", lens);
        }
        self.printed.slot("print", 2);
        self.printed.paint(&Paint::new([1.; 3], 0.55, 0., 0.));
    }

    fn draw(&self, view: &M4, sign: usize, paint: V3, pose: &Pose) {
        let group = mul(view, &pose.group);
        let part = |mesh: &Mesh, at: &M4, color: V3, rough: f32| {
            self.plain.sixteen("toView", at);
            self.plain.paint(&Paint::new(color, rough, 0.3, 0.4));
            mesh.draw();
        };
        self.plain.begin();
        part(&self.back.0, &mul(&group, &place([0., 0.1, -0.42], [0.; 3], 1.)), scale(paint, 0.8), 0.42);
        let pocket = mul(&group, &place([0., -0.02, 0.16], [pose.pocket, 0., 0.], 1.));
        part(&self.front.0, &pocket, paint, 0.28);
        part(&self.signs[sign], &mul(&pocket, &place([0., -0.36, 0.2], [0.; 3], 1.)), [1.; 3], 0.4);
        let cards = [0, 1].map(|j| {
            let ([x, _, z], _) = CARDS[j];
            let (y, turned) = pose.cards[j];
            mul(&group, &place([x, y, z], [-0.03, 0., turned], 1.))
        });
        for card in &cards {
            part(&self.block, &mul(card, &place([0., 0., -0.052], [0.; 3], 1.)), color("#eef1f1"), 0.5);
        }
        self.printed.begin();
        self.gl.active_texture(Gl::TEXTURE2);
        for (card, game) in cards.iter().zip(INSIDE[sign]) {
            self.gl.bind_texture(Gl::TEXTURE_2D, self.prints.get(&game));
            self.printed.sixteen("toView", card);
            self.face.draw();
        }
    }

    /// How far away a ray meets a folder.
    fn meets(&self, pose: &Pose, from: V3, to: V3) -> Option<f32> {
        let pocket = mul(&pose.group, &place([0., -0.02, 0.16], [pose.pocket, 0., 0.], 1.));
        let back = mul(&pose.group, &place([0., 0.1, -0.42], [0.; 3], 1.));
        let mut near: Option<f32> = None;
        for (solid, at) in [(&self.front.1, pocket), (&self.back.1, back)] {
            let undone = undo(&at);
            let (from, to) = (point(&undone, from), turn(&undone, to));
            for [a, b, c] in solid.triangles() {
                let (e, f) = (sub(b, a), sub(c, a));
                let p = cross(to, f);
                let d = dot(e, p);
                if d <= 1e-9 {
                    continue;
                }
                let s = sub(from, a);
                let q = cross(s, e);
                let (u, v, t) = (dot(s, p) / d, dot(to, q) / d, dot(f, q) / d);
                if u >= 0. && v >= 0. && u + v <= 1. && t > 0. {
                    near = Some(near.map_or(t, |n| n.min(t)));
                }
            }
        }
        near
    }
}

pub fn pen(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas.get_context("2d").ok()??.dyn_into().ok()
}

fn out_expo(x: f32) -> f32 {
    if x >= 1. { 1. } else { 1. - 2f32.powf(-10. * x.max(0.)) }
}
fn out_back(x: f32) -> f32 {
    let x = x.clamp(0., 1.) - 1.;
    1. + 2.2 * x.powi(3) + 1.2 * x * x
}

#[derive(Clone, Copy, Default)]
struct Swing {
    lift: f32,
    spin: f32,
    spin_to: f32,
}

/// The eight folders that float around the headline.
pub struct Folders {
    kit: Kit,
    poses: Vec<Pose>,
    swings: [Swing; 8],
    mouse: Option<[f32; 2]>,
    ease: [f32; 2],
    over: Option<usize>,
    aspect: f32,
    lens: M4,
    sharp: f64,
}

/// Half the height of the view at the middle, with the camera 20 away and 30 degrees high.
const HALF: f32 = 5.36;

impl Folders {
    pub async fn new(canvas: HtmlCanvasElement, lite: bool) -> Result<Self, String> {
        let kit = Kit::new(canvas, &[0, 1, 2, 3, 4, 5, 6, 7]).await?;
        Ok(Self {
            kit, poses: Vec::new(), swings: [Swing::default(); 8], mouse: None, ease: [0.; 2], over: None, aspect: 1.,
            lens: lens(30., 1., 1., 100.), sharp: if lite { 1.5 } else { 2. },
        })
    }

    pub fn resize(&mut self, detail: f64) {
        let canvas = &self.kit.canvas;
        let (w, h) = (f64::from(canvas.client_width()), f64::from(canvas.client_height()));
        if w < 1. || h < 1. {
            return;
        }
        let ratio = dom::window().device_pixel_ratio().min(self.sharp) * detail;
        let (width, height) = ((w * ratio) as u32, (h * ratio) as u32);
        if canvas.width() != width || canvas.height() != height {
            canvas.set_width(width);
            canvas.set_height(height);
        }
        self.aspect = (w / h) as f32;
        self.lens = lens(30., self.aspect, 1., 100.);
    }

    /// The pointer, from -1 to 1 on both sides. Returns true over a folder.
    pub fn point(&mut self, at: Option<[f32; 2]>) -> bool {
        self.mouse = at;
        self.over = at.and_then(|[x, y]| {
            let to = [x / self.lens[0], y / self.lens[5], -1.];
            let hits = self.poses.iter().enumerate().filter_map(|(i, p)| Some((i, self.kit.meets(p, [0., 0., 20.], to)?)));
            hits.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
        });
        self.over.is_some()
    }

    pub fn press(&mut self) {
        if let Some(i) = self.over {
            self.swings[i].spin_to += std::f32::consts::TAU;
            self.swings[i].lift = 1.6;
        }
    }

    /// `age` is the time since they burst out, and `leave` goes to 1 as they scroll away.
    pub fn draw(&mut self, age: f32, passed: f32, leave: f32, calm: bool) {
        let (soft, tall) = (1. - (-passed * 9.).exp(), self.aspect < 0.95);
        let to = self.mouse.unwrap_or_default();
        let by = 1. - (-passed * 4.).exp();
        self.ease = [0, 1].map(|k| self.ease[k] + (to[k] - self.ease[k]) * by);
        let [ex, ey] = self.ease;
        let (out, time) = if calm { (1., 0.) } else { (out_expo(age / 1.15), age) };
        self.poses.clear();
        for (n, spot) in SPOTS.iter().enumerate() {
            let i = n as f32;
            let swing = &mut self.swings[n];
            let [x, y, z, size] = if tall { spot.tall } else { spot.wide };
            let (far, spread) = ((20. - z) / 20., out * (1. + leave * 0.55));
            let across = HALF * self.aspect.min(2.) * far;
            let at = [
                x * across * spread + ex * (z + 5.) * -0.05,
                y * HALF * far * spread + (time * 0.9 + i).sin() * 0.1 + leave * i % 3.,
                z * out + leave * 5.,
            ];
            let grown = if calm { 1. } else { out_back((age - i * 0.03) / 0.7).clamp(0., 1.2) };
            let fit = if tall { (self.aspect * 1.25).clamp(0.5, 1.) } else { (self.aspect / 1.6).clamp(0.72, 1.) };
            swing.lift += (if self.over == Some(n) { 1. } else { 0. } - swing.lift) * soft;
            swing.spin += (swing.spin_to - swing.spin) * (1. - (-passed * 5.).exp());
            let turned = [
                spot.turn[0] + (time * 0.8 + i * 1.7).sin() * 0.07 - ey * 0.12,
                spot.turn[1] * (1. - swing.lift * 0.5) + (1. - out) * 3.2 + (time * 0.7 + i).cos() * 0.1 + ex * 0.22 + swing.spin,
                spot.turn[2] + (time * 0.6 + i * 2.1).sin() * 0.05,
            ];
            let cards = [0, 1].map(|j| {
                let (([_, y, _], turned), k) = (CARDS[j], j as f32);
                let up = if calm { 1. } else { out_back((age - 0.35 - i * 0.03 - k * 0.07) / 0.6) };
                (y - (1. - up) + (time * 1.3 + i + k).sin() * 0.02 + swing.lift * (0.34 + k * 0.12), turned)
            });
            self.poses.push(Pose { group: place(at, turned, (size * grown * fit).max(0.001)), pocket: 0.1 + swing.lift * 0.16, cards });
        }
        let camera = place([0., 0., 20.], [0.; 3], 1.);
        let view = undo(&camera);
        self.kit.begin(&camera, &self.lens);
        for (n, pose) in self.poses.iter().enumerate() {
            self.kit.draw(&view, n, color(SPOTS[n].color), pose);
        }
    }
}

/// A folder of the wall, from closed at 0 to open at 1.
fn on_wall(open: f32, turned: f32) -> Pose {
    let x = open - 1.;
    let u = 1. + 2.4 * x.powi(3) + 1.4 * x * x;
    Pose {
        group: place([0., -u * 0.22, 0.], [0.2 - u * 0.02, turned * (1. - u * 0.55), -0.05 + u * 0.05], 1. + u * 0.04),
        pocket: 0.1 + u * 0.2,
        cards: [0, 1].map(|j| {
            let ([_, y, _], turned) = CARDS[j];
            (y - 0.15 + u * (0.62 + j as f32 * 0.14), turned * (1. + u * 0.7))
        }),
    }
}

struct OnWall {
    sheet: HtmlCanvasElement,
    el: HtmlElement,
    open: f32,
    to: f32,
    fresh: bool,
}

/// The folders on the wall of features. One canvas out of sight draws whichever of them moves.
pub struct Wall {
    kit: Kit,
    folders: Vec<OnWall>,
}

/// Seconds that a folder takes to open.
const OPENS: f32 = 0.34;

impl Wall {
    pub async fn new(els: Vec<HtmlElement>) -> Result<Rc<RefCell<Self>>, String> {
        let kit = Kit::new(dom::make("canvas", ""), &WALL.map(|w| w.0)).await?;
        let folders = els.into_iter().map(|el| {
            let sheet: HtmlCanvasElement = dom::make("canvas", "");
            let _ = el.append_child(&sheet);
            OnWall { sheet, el, open: 0., to: 0., fresh: false }
        }).collect();
        Ok(Rc::new(RefCell::new(Self { kit, folders })))
    }

    pub fn open(&mut self, i: usize, open: bool) {
        self.folders[i].to = if open { 1. } else { 0. };
    }
    /// Draws all of them again, as after a change of size.
    pub fn refresh(&mut self) {
        for folder in &mut self.folders {
            folder.fresh = false;
        }
    }
    pub fn openness(&self) -> Vec<f32> {
        self.folders.iter().map(|f| f.open).collect()
    }

    /// Draws the folders that move. A folder that turns back halfway does so from where it is.
    pub fn draw(&mut self, passed: f32, calm: bool) -> bool {
        let mut any = false;
        for (i, folder) in self.folders.iter_mut().enumerate() {
            if folder.fresh && folder.open == folder.to {
                continue;
            }
            let step = if calm { 1. } else { passed / OPENS };
            folder.open += (folder.to - folder.open).clamp(-step, step);
            let size = (f64::from(folder.sheet.client_width()) * dom::window().device_pixel_ratio().min(2.)).round().min(1024.) as u32;
            if size == 0 {
                continue;
            }
            let canvas = &self.kit.canvas;
            if canvas.width() != size {
                canvas.set_width(size);
                canvas.set_height(size);
            }
            let (sign, paint, turned) = WALL[i];
            let camera = place([0., 0.22, 9.], [0.; 3], 1.);
            self.kit.begin(&camera, &lens(24., 1., 0.5, 50.));
            self.kit.draw(&undo(&camera), sign, color(paint), &on_wall(folder.open, turned));
            if folder.sheet.width() != size {
                folder.sheet.set_width(size);
                folder.sheet.set_height(size);
            }
            if self.kit.gl.is_context_lost() {
                // The still picture below takes over.
                folder.sheet.remove();
                continue;
            }
            if let Some(pen) = pen(&folder.sheet) {
                pen.clear_rect(0., 0., size.into(), size.into());
                let _ = pen.draw_image_with_html_canvas_element(canvas, 0., 0.);
            }
            if !folder.fresh {
                dom::class(&folder.el, "live", true);
            }
            folder.fresh = true;
            any = true;
        }
        any
    }
}

/// Draws one folder of the wall closed, for its still picture.
pub async fn still_folder(i: usize, size: u32) -> Result<HtmlCanvasElement, String> {
    let kit = Kit::new(dom::make("canvas", ""), &[WALL[i].0]).await?;
    kit.canvas.set_width(size);
    kit.canvas.set_height(size);
    let camera = place([0., 0.22, 9.], [0.; 3], 1.);
    kit.begin(&camera, &lens(24., 1., 0.5, 50.));
    kit.draw(&undo(&camera), WALL[i].0, color(WALL[i].1), &on_wall(0., WALL[i].2));
    Ok(kit.canvas)
}

/// The blocks that broke loose from the landscape: sign, color and turn.
const LOOSE: [(&str, V3); 7] = [
    ("#ef3f7c", [0.3, 0.5, -0.16]), ("#8a5ee8", [0.34, -0.5, 0.14]), ("#0ea58c", [-0.3, 0.52, 0.16]), ("#e03a55", [0.36, 0.42, 0.2]),
    ("#1f78e6", [-0.26, -0.5, -0.14]), ("#f0921e", [0.3, -0.42, -0.2]), ("#3f9447", [-0.32, 0.46, -0.12]),
];

pub fn still_block(i: usize) -> Result<HtmlCanvasElement, String> {
    let canvas: HtmlCanvasElement = dom::make("canvas", "");
    canvas.set_width(560);
    canvas.set_height(560);
    let gl = gl::open(&canvas, false)?;
    let draw = || {
        gl::room(&gl)?;
        let program = Program::new(&gl, include_str!("solid.vert"), include_str!("solid.frag"), &[])?;
        let block = Mesh::new(&gl, &shape::tile(1.5, 0.3, 0.36, 0.1, 6))?;
        let sign = Mesh::new(&gl, &shape::glyph(SIGNS[i + 1].1, 0.84))?;
        let camera = place([0., 0., 5.6], [0.; 3], 1.);
        gl.viewport(0, 0, 560, 560);
        program.begin();
        program.light(add([-3., 5., 6.], [0.; 3]), [2.1; 3], 0.65, &camera);
        program.sixteen("toScreen", &lens(24., 1., 0.5, 50.));
        program.sixteen("toView", &mul(&undo(&camera), &place([0.; 3], LOOSE[i].1, 1.)));
        program.paint(&Paint::new(color(LOOSE[i].0), 0.26, 0.8, 0.2));
        block.draw();
        program.paint(&Paint::new([1.; 3], 0.3, 0., 0.));
        sign.draw();
        Some(())
    };
    draw().ok_or("WebGL gave nothing")?;
    Ok(canvas)
}
