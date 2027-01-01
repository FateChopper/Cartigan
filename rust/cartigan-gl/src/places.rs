//! Draws the live wallpapers. Each one is a place: a back that is drawn once for every pixel, from
//! pictures that Blender made, and in front of it small things that are drawn sharp for the screen.
//!
//! Everything goes round a whole number of times in one loop, because a clock that ran for days is
//! too coarse for a GPU.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use cartigan_ui::scene::{Scene, Wallpaper};
use glow::HasContext;

use crate::uploads::Echo;
use crate::{AGAIN, program};

const COMMON: &str = include_str!("../places/common.glsl");
const FULL: &str = include_str!("../places/back.vert");
const BACK: &str = include_str!("../places/back.frag");
const LAST: &str = include_str!("../places/last.frag");
const THING: [&str; 2] =
    [include_str!("../places/thing.vert"), include_str!("../places/thing.frag")];
const MOTE: [&str; 2] = [include_str!("../places/mote.vert"), include_str!("../places/mote.frag")];
const SILK: [&str; 2] =
    [include_str!("../places/ribbon.vert"), include_str!("../places/ribbon.frag")];

/// The corners of one ribbon, as the shader counts them.
const RIBBON: i32 = 160 * 10 * 6;
/// Wider than this, a soft back wouldn't look any better.
const SOFT: f32 = 960.0;
/// A back with fine things in it is drawn no larger than this. A 4K screen shows it larger.
const FINE: f32 = 1920.0;

/// A picture from Blender: the day and where its sky is, and the night.
#[derive(Clone, Copy)]
struct Plate {
    day: &'static [u8],
    sky: Option<&'static [u8]>,
    night: Option<&'static [u8]>,
}

macro_rules! plate {
    ($name:literal) => {
        Plate {
            day: include_bytes!(concat!("../places/", $name, "-day.jpg")),
            sky: Some(include_bytes!(concat!("../places/", $name, "-mask.jpg"))),
            night: Some(include_bytes!(concat!("../places/", $name, "-night.jpg"))),
        }
    };
}

/// What is drawn in front of the back.
#[derive(Clone, Copy)]
enum Draw {
    /// Flat things that make their own corners.
    Motes(i32),
    /// The same shape several times.
    Things(&'static [u8], i32),
    Ribbons(i32),
}

macro_rules! shape {
    ($name:literal) => {
        include_bytes!(concat!("../places/shapes/", $name, ".png"))
    };
}

struct Place {
    /// Its shaders, in parts that begin with `//# NAME`.
    code: &'static str,
    /// What the shader of the motes needs besides.
    kinds: &'static str,
    plate: Option<Plate>,
    /// Out of focus, so that it can be drawn small.
    soft: bool,
    draws: &'static [Draw],
}

const HILLS: Plate = plate!("hills");
const CLOUDS: Plate = plate!("clouds");
const CANDY: Plate = plate!("candy");
const BLOSSOM: Plate = plate!("blossom");
const MOON: Plate = plate!("moon");
/// It only knows how bright each spot is. The color comes from the player.
const PLAZA: Plate =
    Plate { day: include_bytes!("../places/plaza-day.jpg"), sky: None, night: None };
const LEAVES: &[u8] = include_bytes!("../places/leaves.jpg");

fn place(wallpaper: Wallpaper) -> Place {
    use Draw::{Motes, Ribbons, Things};
    const EXTRA: &str = "#define EXTRA\n";
    const PEARL: &str = "#define PEARL\n";
    let (code, kinds, plate, soft, draws): (_, _, _, _, &'static [Draw]) = match wallpaper {
        Wallpaper::Waves | Wallpaper::Picture => {
            (include_str!("../places/waves.glsl"), "", None, true, &[])
        }
        Wallpaper::Bubbles => {
            (include_str!("../places/bubbles.glsl"), EXTRA, Some(BLOSSOM), true, &[Motes(20)])
        }
        Wallpaper::Tiles => {
            (include_str!("../places/tiles.glsl"), "#define TILE\n", None, false, &[Motes(88)])
        }
        Wallpaper::Hills => {
            (include_str!("../places/hills.glsl"), "", Some(HILLS), false, &[Motes(16)])
        }
        Wallpaper::Ribbons => {
            (include_str!("../places/ribbons.glsl"), "", None, true, &[Ribbons(3)])
        }
        Wallpaper::Stars => (
            include_str!("../places/stars.glsl"),
            EXTRA,
            Some(CLOUDS),
            false,
            &[Motes(79), Things(shape!("star"), 5)],
        ),
        Wallpaper::Candy => (
            include_str!("../places/candy.glsl"),
            "",
            Some(CANDY),
            false,
            &[Things(shape!("sweet"), 4), Motes(9)],
        ),
        Wallpaper::Symbols => (
            include_str!("../places/symbols.glsl"),
            "",
            None,
            true,
            &[
                Motes(9),
                Things(shape!("pad"), 1),
                Things(shape!("heart"), 1),
                Things(shape!("cartridge"), 1),
                Things(shape!("coin"), 1),
                Things(shape!("stick"), 1),
                Things(shape!("disc"), 1),
                Things(shape!("handheld"), 1),
                Things(shape!("star"), 1),
                Things(shape!("buttons"), 1),
            ],
        ),
        Wallpaper::Dots => (include_str!("../places/dots.glsl"), PEARL, None, false, &[Motes(858)]),
        Wallpaper::Balloons => (
            include_str!("../places/balloons.glsl"),
            "",
            Some(CLOUDS),
            false,
            &[Things(shape!("balloon"), 5)],
        ),
        Wallpaper::Blossom => (
            include_str!("../places/blossom.glsl"),
            "",
            Some(BLOSSOM),
            false,
            &[Things(shape!("petal"), 24)],
        ),
        Wallpaper::Planets => {
            (include_str!("../places/planets.glsl"), EXTRA, Some(MOON), false, &[Motes(51)])
        }
        Wallpaper::Sunset => (include_str!("../places/sunset.glsl"), "", None, false, &[]),
        Wallpaper::Pixels => (include_str!("../places/pixels.glsl"), "", None, false, &[]),
        Wallpaper::Page => (include_str!("../places/page.glsl"), "", None, false, &[]),
        Wallpaper::Tube => (include_str!("../places/tube.glsl"), "", None, false, &[]),
        Wallpaper::Halftone => (include_str!("../places/halftone.glsl"), "", None, false, &[]),
        Wallpaper::Shapes => (include_str!("../places/shapes.glsl"), "", None, false, &[]),
        Wallpaper::Swirl => (include_str!("../places/swirl.glsl"), "", None, false, &[]),
        Wallpaper::Silk => (include_str!("../places/silk.glsl"), "", None, false, &[]),
        Wallpaper::Core => (include_str!("../places/core.glsl"), "", None, false, &[]),
        Wallpaper::Slate => (include_str!("../places/slate.glsl"), "", None, false, &[]),
        Wallpaper::Stripes => (include_str!("../places/stripes.glsl"), "", None, false, &[]),
        Wallpaper::Ground => (include_str!("../places/ground.glsl"), "", None, false, &[]),
        Wallpaper::Paper => {
            (include_str!("../places/paper.glsl"), EXTRA, None, false, &[Motes(10)])
        }
        Wallpaper::Room => (
            include_str!("../places/avatar.glsl"),
            PEARL,
            Some(PLAZA),
            false,
            &[
                Motes(5),
                Things(shape!("wedge"), 1),
                Things(shape!("plus"), 1),
                Things(shape!("cushion"), 1),
                Things(shape!("star"), 1),
            ],
        ),
    };
    Place { code, kinds, plate, soft, draws }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Pass {
    Back,
    /// A back that was drawn small, over the whole screen.
    Last,
    Motes,
    Things,
    Silk,
}

/// Shader code with LF line ends. Parts are found by the line after their //# name, and spliced
/// in at a marker line, so a CR left before the LF would drop the part and leave the marker, and
/// the graphics chip would refuse the shader: the wallpaper then stays black.
pub(crate) fn unix(code: &str) -> std::borrow::Cow<'_, str> {
    if code.contains('\r') {
        std::borrow::Cow::Owned(code.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        std::borrow::Cow::Borrowed(code)
    }
}

/// The parts of a place's code with these names, one after the other.
fn parts(code: &str, names: &[&str]) -> String {
    let code = unix(code);
    let part = |name: &&str| {
        let mut all = code.split("//# ");
        all.find_map(|part| part.strip_prefix(name)?.strip_prefix('\n')).unwrap_or_default()
    };
    names.iter().map(part).collect()
}

/// Both shaders of a pass.
fn sources(place: &Place, pass: Pass) -> [String; 2] {
    let own = |names: &[&str]| parts(place.code, names);
    let [vertex, fragment] = match pass {
        Pass::Back => {
            let names = ["AIR", "SKY", "FIELD", "GARDEN", "PLACE"];
            [FULL.to_owned(), unix(BACK).replacen("PLACE\n", &own(&names), 1)]
        }
        Pass::Last => [FULL.to_owned(), LAST.to_owned()],
        Pass::Things => [
            unix(THING[0]).replacen("THINGS\n", &own(&["CAST", "THINGS"]), 1),
            unix(THING[1]).replacen("AIR\n", &own(&["AIR"]), 1),
        ],
        Pass::Motes => {
            let kinds = unix(place.kinds).into_owned() + &own(&["AIR", "SKY", "GARDEN", "EXTRA"]);
            [
                unix(MOTE[0]).replacen("MOTES\n", &own(&["CAST", "FIELD", "MOTES"]), 1),
                unix(MOTE[1]).replacen("KINDS\n", &kinds, 1),
            ]
        }
        Pass::Silk => [
            unix(SILK[0]).replacen("RIBBON\n", &own(&["RIBBON"]), 1),
            unix(SILK[1]).replacen("AIR\n", &own(&["AIR"]), 1),
        ],
    };
    [vertex, fragment].map(|code| unix(&code).replacen("COMMON\n", &unix(COMMON), 1))
}

/// Pixels that come from a file.
#[derive(Debug)]
struct Pixels {
    size: (usize, usize),
    rgba: Vec<u8>,
}

/// What a screen needs of a plate: from the left, from above, how wide and how high, in shares of the
/// whole. The upper screen ends where the lower one begins, or a little below that. `back.frag` has
/// the same.
const PARTS: [[f32; 4]; 2] = [[0.0, 0.0, 1.0, 0.56], [0.08, 0.5, 0.84, 0.5]];
/// A room isn't on both screens.
const ALL: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// A part of a JPEG, with the brightness of another one of the same shape as how much of it can be seen.
fn read(file: &[u8], sky: Option<&[u8]>, part: [f32; 4]) -> Option<Pixels> {
    let read = |file: &[u8]| {
        let mut decoder = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(file.to_vec()));
        let pixels = decoder.decode().ok()?;
        let size = decoder.dimensions()?;
        let many = pixels.len() / (size.0 * size.1).max(1);
        (many == 1 || many == 3).then_some((size, many, pixels))
    };
    let (size, many, pixels) = read(file)?;
    let mask = match sky {
        Some(file) => Some(read(file)?),
        None => None,
    };
    let [left, wide] = [part[0], part[2]].map(|share| (share * size.0 as f32).round() as usize);
    let [top, high] = [part[1], part[3]].map(|share| (share * size.1 as f32).round() as usize);
    let mut rgba = Vec::with_capacity(wide * high * 4);
    for y in top..top + high {
        for x in left..left + wide {
            // The night is a smaller picture than the day, but both have the same sky.
            let alpha = mask.as_ref().map_or(255, |(from, many, mask)| {
                mask[(y * from.1 / size.1 * from.0 + x * from.0 / size.0) * many]
            });
            let pixel = &pixels[(y * size.0 + x) * many..][..many];
            rgba.extend([pixel[0], pixel[many / 2], pixel[many - 1], alpha]);
        }
    }
    Some(Pixels { size: (wide, high), rgba })
}

/// The bytes of a grey or colored PNG.
fn png(file: &[u8]) -> Option<(png::OutputInfo, Vec<u8>)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(file)).read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut bytes).ok()?;
    bytes.truncate(info.buffer_size());
    Some((info, bytes))
}

/// What [`read`] needs. A page reads it when it is due, because it has no other threads.
#[cfg(target_arch = "wasm32")]
type Unread = (&'static [u8], Option<&'static [u8]>, [f32; 4]);

/// A picture on its way to the graphics chip, and there.
struct Picture {
    texture: glow::Texture,
    /// Which part of the file it is.
    part: [f32; 4],
    #[cfg(not(target_arch = "wasm32"))]
    comes: Option<Receiver<Option<Pixels>>>,
    #[cfg(target_arch = "wasm32")]
    comes: Option<Unread>,
    /// Until it was sent often enough. See [`AGAIN`].
    pixels: Option<Pixels>,
    /// Frames since it was sent first.
    frames: u32,
}

/// A shape from Blender.
struct Shape {
    vao: glow::VertexArray,
    buffers: [glow::Buffer; 2],
    corners: i32,
    echo: Option<Echo>,
}

struct Shader {
    program: glow::Program,
    view: Option<glow::UniformLocation>,
    mood: Option<glow::UniformLocation>,
    shade: Option<glow::UniformLocation>,
    dye: Option<glow::UniformLocation>,
    phase: Option<glow::UniformLocation>,
    shown: Option<glow::UniformLocation>,
    walk: Option<glow::UniformLocation>,
    beside: Option<glow::UniformLocation>,
    rings: Option<glow::UniformLocation>,
    ring_count: Option<glow::UniformLocation>,
    tint: Option<glow::UniformLocation>,
}

/// A small picture that is drawn anew for every frame.
struct Canvas {
    size: (i32, i32),
    texture: glow::Texture,
    frame: glow::Framebuffer,
}

/// What one wallpaper needs while it can be seen.
#[derive(Default)]
struct Set {
    day: Option<Picture>,
    night: Option<Picture>,
    small: Option<Canvas>,
    shapes: HashMap<usize, Shape>,
    /// It was in the last frame.
    used: bool,
}

/// Every wallpaper takes from these.
struct Shared {
    sea: glow::Texture,
    clouds: glow::Texture,
    caps: glow::Texture,
    leaves: Option<glow::Texture>,
    empty: glow::VertexArray,
    /// Until they were sent often enough, and frames since then. See [`AGAIN`].
    pixels: Vec<(glow::Texture, Pixels)>,
    frames: u32,
}

pub struct Places {
    shared: Option<Shared>,
    /// `None` for one that this graphics chip doesn't take, so it isn't tried on every frame.
    shaders: HashMap<(Wallpaper, Pass), Option<Shader>>,
    sets: HashMap<Wallpaper, Set>,
    /// A picture is still on its way, or due to be sent again.
    pub settling: bool,
    /// The tint of the hour on the backgrounds, set before they are drawn.
    pub tint: [f32; 3],
}

impl Default for Places {
    fn default() -> Self {
        Self {
            shared: None,
            shaders: HashMap::new(),
            sets: HashMap::new(),
            settling: false,
            tint: [1.0; 3],
        }
    }
}

const UNITS: [&str; 6] = ["u_sea", "u_sky", "u_day", "u_night", "u_caps", "u_half"];

/// # Safety
/// For all of these, the context must be current on this thread.
impl Places {
    /// Draws what a wallpaper needs small, before the screen itself is begun.
    pub unsafe fn before(
        &mut self,
        gl: &glow::Context,
        scene: &Scene,
        size: (f32, f32),
    ) -> Result<(), String> {
        unsafe {
            if self.shared.is_none() {
                self.shared = Some(Shared::new(gl)?);
            }
            let place = place(scene.wallpaper);
            self.gather(gl, scene, &place)?;
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);
            // Below, everything but the dots is out of focus, to be calm behind the games.
            // Paper is nothing but edges, so it is always as sharp as the screen.
            let cut = scene.wallpaper == Wallpaper::Paper;
            let soft = place.soft || scene.lower && !cut && scene.wallpaper != Wallpaper::Dots;
            let most = if cut {
                f32::MAX
            } else if soft {
                SOFT
            } else {
                FINE
            };
            let set = self.sets.entry(scene.wallpaper).or_default();
            if size.0 > most || soft && size.0 > most / 2.0 {
                let part = (most / size.0).min(if soft { 0.5 } else { 1.0 });
                let small = ((size.0 * part).round() as i32, (size.1 * part).round() as i32);
                Canvas::fit(&mut set.small, gl, small)?;
                if let Some(small) = &set.small {
                    small.begin(gl);
                }
                self.fill(gl, scene, &place, Pass::Back, size)?;
            } else if let Some(old) = set.small.take() {
                old.delete(gl);
            }
        }
        Ok(())
    }

    /// Draws a wallpaper over the whole viewport.
    pub unsafe fn draw(
        &mut self,
        gl: &glow::Context,
        scene: &Scene,
        size: (f32, f32),
    ) -> Result<(), String> {
        let place = place(scene.wallpaper);
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            // On its way in or out it lies over the one before or after it.
            if scene.shown < 1.0 {
                gl.enable(glow::BLEND);
            } else {
                gl.disable(glow::BLEND);
            }
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            let small = self.sets.get(&scene.wallpaper).is_some_and(|set| set.small.is_some());
            self.fill(gl, scene, &place, if small { Pass::Last } else { Pass::Back }, size)?;
            gl.enable(glow::BLEND);
            gl.depth_func(glow::LEQUAL);
            let mut deep = false;
            let (mut motes, mut things) = (0, 0);
            for draw in place.draws {
                let (pass, first) = match draw {
                    Draw::Motes(_) => (Pass::Motes, motes),
                    Draw::Things(..) => (Pass::Things, things),
                    Draw::Ribbons(_) => (Pass::Silk, 0),
                };
                if !self.begin(gl, scene, &place, pass, size, first)? {
                    continue;
                }
                let Some(shared) = &self.shared else { continue };
                if pass == Pass::Motes {
                    gl.disable(glow::DEPTH_TEST);
                } else {
                    gl.enable(glow::DEPTH_TEST);
                    deep = true;
                }
                match *draw {
                    Draw::Motes(many) => {
                        motes += many;
                        gl.bind_vertex_array(Some(shared.empty));
                        gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, many);
                    }
                    Draw::Ribbons(many) => {
                        gl.bind_vertex_array(Some(shared.empty));
                        gl.draw_arrays_instanced(glow::TRIANGLES, 0, RIBBON, many);
                    }
                    Draw::Things(file, many) => {
                        things += many;
                        let set = self.sets.entry(scene.wallpaper).or_default();
                        let key = file.as_ptr() as usize;
                        let shape = match set.shapes.entry(key) {
                            Entry::Occupied(known) => known.into_mut(),
                            Entry::Vacant(place) => place.insert(Shape::new(gl, file)?),
                        };
                        gl.bind_vertex_array(Some(shape.vao));
                        let (kind, count) = (glow::UNSIGNED_SHORT, shape.corners);
                        gl.draw_elements_instanced(glow::TRIANGLES, count, kind, 0, many);
                    }
                }
            }
            gl.bind_vertex_array(None);
            if deep {
                // The page has a depth of its own.
                gl.clear(glow::DEPTH_BUFFER_BIT);
            }
        }
        Ok(())
    }

    /// Draws the back of a wallpaper into a small target, for what mirrors it.
    pub unsafe fn glimpse(
        &mut self,
        gl: &glow::Context,
        scene: &Scene,
        size: (f32, f32),
    ) -> Result<(), String> {
        let place = place(scene.wallpaper);
        let whole = Scene { shown: 1.0, ..*scene };
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            let small = self.sets.get(&scene.wallpaper).is_some_and(|set| set.small.is_some());
            self.fill(gl, &whole, &place, if small { Pass::Last } else { Pass::Back }, size)
        }
    }

    /// Lets go of the wallpapers that this frame didn't show. Called once for every frame.
    pub unsafe fn after(&mut self, gl: &glow::Context) {
        let mut more = false;
        self.sets.retain(|_, set| {
            let keep = std::mem::take(&mut set.used);
            if keep {
                for shape in set.shapes.values_mut() {
                    more |= unsafe { Echo::again(&mut shape.echo, gl) };
                }
            } else {
                unsafe { std::mem::take(set).delete(gl) };
            }
            keep
        });
        self.settling |= more;
        if let Some(shared) = &mut self.shared {
            self.settling |= unsafe { shared.again(gl) };
        }
    }

    /// Gets the pictures of a place, as soon as they are read.
    unsafe fn gather(
        &mut self,
        gl: &glow::Context,
        scene: &Scene,
        place: &Place,
    ) -> Result<(), String> {
        let set = self.sets.entry(scene.wallpaper).or_default();
        set.used = true;
        let (day, night) = (scene.air.mood[0] > 0.0, scene.air.mood[0] < 1.0);
        unsafe {
            if let Some(plate) = place.plate {
                let only = plate.night.is_none();
                let wanted = [
                    (&mut set.day, (day || only).then_some(plate.day)),
                    (&mut set.night, plate.night.filter(|_| night)),
                ];
                for (picture, file) in wanted {
                    let Some(file) = file else {
                        // The other half of the day needs its memory more.
                        if let Some(old) = picture.take() {
                            gl.delete_texture(old.texture);
                        }
                        continue;
                    };
                    let part =
                        if plate.sky.is_some() { PARTS[usize::from(scene.lower)] } else { ALL };
                    // The screens can change places.
                    if picture.as_ref().is_none_or(|picture| picture.part != part) {
                        if let Some(old) = picture.take() {
                            gl.delete_texture(old.texture);
                        }
                        *picture = Some(Picture::new(gl, file, plate.sky, part)?);
                    }
                    if let Some(picture) = picture {
                        self.settling |= picture.arrive(gl);
                    }
                }
            }
            if scene.wallpaper == Wallpaper::Symbols
                && let Some(shared) = &mut self.shared
                && shared.leaves.is_none()
            {
                let leaves = read(LEAVES, None, ALL).ok_or("The leaves can't be read.")?;
                let texture = still(gl, &leaves, [false; 2])?;
                shared.leaves = Some(texture);
                shared.pixels.push((texture, leaves));
                shared.frames = 0;
            }
        }
        Ok(())
    }

    /// Draws one pass over the whole of the target.
    unsafe fn fill(
        &mut self,
        gl: &glow::Context,
        scene: &Scene,
        place: &Place,
        pass: Pass,
        size: (f32, f32),
    ) -> Result<(), String> {
        unsafe {
            if self.begin(gl, scene, place, pass, size, 0)? {
                gl.bind_vertex_array(self.shared.as_ref().map(|shared| shared.empty));
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
        }
        Ok(())
    }

    /// Puts a shader and all that it reads in place. Returns whether there is one.
    unsafe fn begin(
        &mut self,
        gl: &glow::Context,
        scene: &Scene,
        place: &Place,
        pass: Pass,
        (w, h): (f32, f32),
        first: i32,
    ) -> Result<bool, String> {
        unsafe {
            let key = (scene.wallpaper, pass);
            let shader = match self.shaders.entry(key) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(room) => {
                    let made = Shader::new(gl, &sources(place, pass));
                    let problem = made.as_ref().err().cloned();
                    let shader = room.insert(made.ok());
                    if let Some(problem) = problem {
                        return Err(format!("{:?} {pass:?}: {problem}", scene.wallpaper));
                    }
                    shader
                }
            };
            let (Some(shader), Some(shared)) = (shader, &self.shared) else { return Ok(false) };
            gl.use_program(Some(shader.program));
            let lower = f32::from(u8::from(scene.lower));
            gl.uniform_4_f32(shader.view.as_ref(), w / h, lower, first as f32, 1.0 / h);
            gl.uniform_3_f32_slice(shader.mood.as_ref(), &scene.air.mood);
            gl.uniform_3_f32_slice(shader.shade.as_ref(), &scene.air.shade);
            gl.uniform_matrix_3_f32_slice(shader.dye.as_ref(), false, &scene.air.dye);
            gl.uniform_1_f32(shader.phase.as_ref(), scene.phase);
            gl.uniform_2_f32_slice(shader.walk.as_ref(), &scene.walk);
            gl.uniform_1_f32(shader.beside.as_ref(), f32::from(u8::from(scene.beside)));
            if let Some(rings) = &shader.rings {
                gl.uniform_4_f32_slice(Some(rings), scene.rings.as_flattened());
            }
            if let Some(count) = &shader.ring_count {
                // Every frame, so that it goes back to zero when the last wave is over.
                send_ring_count(&scene.rings, |n| gl.uniform_1_f32(Some(count), n));
            }
            // What is drawn small is whole. It fades on its way to the screen.
            let whole =
                pass == Pass::Back && self.sets.get(&key.0).is_some_and(|set| set.small.is_some());
            gl.uniform_1_f32(shader.shown.as_ref(), if whole { 1.0 } else { scene.shown });
            gl.uniform_3_f32_slice(shader.tint.as_ref(), &self.tint);
            let set = self.sets.get(&scene.wallpaper);
            let sky = shared.leaves.filter(|_| scene.wallpaper == Wallpaper::Symbols);
            let day = set.and_then(|set| set.day.as_ref()).map(|day| day.texture);
            let night = set.and_then(|set| set.night.as_ref()).map(|night| night.texture);
            let small = set.and_then(|set| set.small.as_ref()).filter(|_| pass == Pass::Last);
            let textures = [
                Some(shared.sea),
                sky.or(Some(shared.clouds)),
                day,
                night,
                Some(shared.caps),
                small.map(|small| small.texture),
            ];
            for (unit, texture) in textures.into_iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, texture);
            }
        }
        Ok(true)
    }
}

fn send_ring_count(rings: &[[f32; 4]], send: impl FnOnce(f32)) {
    let count = rings.iter().filter(|ring| ring[3] > 0.0).count();
    send(count as f32);
}

impl Shader {
    unsafe fn new(gl: &glow::Context, [vertex, fragment]: &[String; 2]) -> Result<Self, String> {
        unsafe {
            let program = program(gl, vertex, fragment)?;
            gl.use_program(Some(program));
            for (unit, name) in UNITS.iter().enumerate() {
                let name = gl.get_uniform_location(program, name);
                gl.uniform_1_i32(name.as_ref(), unit as i32);
            }
            let at = |name| gl.get_uniform_location(program, name);
            Ok(Self {
                program,
                view: at("u_view"),
                mood: at("u_mood"),
                shade: at("u_shade"),
                dye: at("u_dye"),
                phase: at("u_phase"),
                shown: at("u_shown"),
                walk: at("u_walk"),
                beside: at("u_beside"),
                rings: at("u_rings"),
                ring_count: at("u_ring_count"),
                tint: at("u_tint"),
            })
        }
    }
}

impl Shared {
    unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let read = |file: &[u8]| {
            let (info, bytes) = png(file)?;
            let many = bytes.len() / (info.width * info.height).max(1) as usize;
            let rgba = bytes.chunks_exact(many.max(1)).flat_map(|pixel| {
                std::array::from_fn::<_, 4, _>(|i| pixel.get(i).copied().unwrap_or(255))
            });
            Some(Pixels { size: (info.width as usize, info.height as usize), rgba: rgba.collect() })
        };
        let all = [
            read(include_bytes!("../places/sea.png")),
            read(include_bytes!("../places/clouds.png")),
            read(include_bytes!("../places/caps.png")),
        ];
        let [Some(sea), Some(clouds), Some(caps)] = all else {
            return Err("A picture of the wallpapers can't be read.".into());
        };
        unsafe {
            let textures = [
                still(gl, &sea, [true; 2])?,
                still(gl, &clouds, [true, false])?,
                still(gl, &caps, [false; 2])?,
            ];
            let empty = gl.create_vertex_array()?;
            let pixels = textures.into_iter().zip([sea, clouds, caps]).collect();
            let [sea, clouds, caps] = textures;
            Ok(Self { sea, clouds, caps, leaves: None, empty, pixels, frames: 0 })
        }
    }

    /// Sends them once more when that is due. They stay until the app ends, so one that a driver
    /// lost would be missing for as long. Returns whether there is still something to do.
    unsafe fn again(&mut self, gl: &glow::Context) -> bool {
        if self.pixels.is_empty() {
            return false;
        }
        self.frames += 1;
        if AGAIN.contains(&self.frames) {
            for (texture, pixels) in &self.pixels {
                unsafe {
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(*texture));
                    send(gl, pixels);
                }
            }
        }
        if self.frames >= AGAIN[1] {
            self.pixels = Vec::new();
        }
        true
    }
}

/// A texture of these pixels with its smaller copies, that goes on beyond its sides where it should.
unsafe fn still(
    gl: &glow::Context,
    pixels: &Pixels,
    on: [bool; 2],
) -> Result<glow::Texture, String> {
    unsafe {
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        send(gl, pixels);
        let wrap = on.map(|on| if on { glow::REPEAT } else { glow::CLAMP_TO_EDGE });
        for (name, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, wrap[0]),
            (glow::TEXTURE_WRAP_T, wrap[1]),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        Ok(texture)
    }
}

/// Fills the bound texture.
unsafe fn send(gl: &glow::Context, pixels: &Pixels) {
    let (wide, high) = (pixels.size.0 as i32, pixels.size.1 as i32);
    let data = glow::PixelUnpackData::Slice(Some(&pixels.rgba));
    let (form, kind) = (glow::RGBA, glow::UNSIGNED_BYTE);
    unsafe {
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, wide, high, 0, form, kind, data);
        gl.generate_mipmap(glow::TEXTURE_2D);
    }
}

impl Picture {
    /// Begins to read a file. Until it is there, the place only has its sky.
    unsafe fn new(
        gl: &glow::Context,
        file: &'static [u8],
        sky: Option<&'static [u8]>,
        part: [f32; 4],
    ) -> Result<Self, String> {
        // Halfway between dark and bright, for a picture that has no sky to show instead.
        let nothing = [128, 128, 128, if sky.is_some() { 0 } else { 255 }];
        let nothing = Pixels { size: (1, 1), rgba: nothing.to_vec() };
        let texture = unsafe { still(gl, &nothing, [false; 2])? };
        #[cfg(not(target_arch = "wasm32"))]
        let comes = {
            // Reading it takes longer than a frame.
            let (to, comes) = channel();
            let read = move || _ = to.send(read(file, sky, part));
            let thread = std::thread::Builder::new().name("wallpaper".into()).spawn(read);
            thread.map_err(|error| error.to_string())?;
            comes
        };
        #[cfg(target_arch = "wasm32")]
        let comes = (file, sky, part);
        Ok(Self { texture, part, comes: Some(comes), pixels: None, frames: 0 })
    }

    /// Sends the pixels once they are read. Returns whether there is still something to do.
    unsafe fn arrive(&mut self, gl: &glow::Context) -> bool {
        let mut new = false;
        if let Some(comes) = &self.comes {
            #[cfg(not(target_arch = "wasm32"))]
            let read = match comes.try_recv() {
                Ok(pixels) => pixels,
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => None,
            };
            #[cfg(target_arch = "wasm32")]
            let read = read(comes.0, comes.1, comes.2);
            (self.pixels, self.comes, new) = (read, None, true);
        }
        let Some(pixels) = &self.pixels else { return false };
        if new || AGAIN.contains(&self.frames) {
            unsafe {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
                send(gl, pixels);
            }
        }
        self.frames += 1;
        if self.frames > AGAIN[1] {
            self.pixels = None;
        }
        true
    }
}

impl Shape {
    unsafe fn new(gl: &glow::Context, file: &[u8]) -> Result<Self, String> {
        let (corners, triangles) = shape(file).ok_or("A shape can't be read.")?;
        unsafe {
            let many = triangles.len() as i32 / 2;
            let echo = Echo::new(gl, corners, triangles)?;
            for (index, (kind, at)) in [(glow::SHORT, 0), (glow::BYTE, 8)].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(index as u32);
                gl.vertex_attrib_pointer_f32(index as u32, 4, kind, true, 12, at);
            }
            gl.bind_vertex_array(None);
            Ok(Self { vao: echo.vao, buffers: echo.buffers, corners: many, echo: Some(echo) })
        }
    }
}

/// The corners and the triangles of a shape. In the file, bytes of the same kind stand beside each
/// other and each triangle only says how far it goes on, because that packs well.
fn shape(file: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    const CORNER: usize = 12;
    let (_, bytes) = png(file)?;
    let number = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let (many, count) = (number(0)? as usize, number(4)? as usize);
    let from = bytes.get(8..8 + many * CORNER)?;
    let to = bytes.get(8 + many * CORNER..8 + many * CORNER + count * 2)?;
    let corners = (0..many * CORNER).map(|i| from[i % CORNER * many + i / CORNER]).collect();
    let mut last = 0_u16;
    let triangles = (0..count).flat_map(|i| {
        last = last.wrapping_add(u16::from_le_bytes([to[i], to[count + i]]));
        last.to_ne_bytes()
    });
    Some((corners, triangles.collect()))
}

impl Canvas {
    /// Makes one of this size, if the one that is there has another.
    unsafe fn fit(
        canvas: &mut Option<Self>,
        gl: &glow::Context,
        size: (i32, i32),
    ) -> Result<(), String> {
        if canvas.as_ref().is_some_and(|canvas| canvas.size == size) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = canvas.take() {
                old.delete(gl);
            }
            let texture = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            // Ten bits for each color, so that a soft sky shows no steps.
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGB10_A2, size.0, size.1);
            for (name, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
            }
            let frame = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
            let (to, kind) = (glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D);
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, to, kind, Some(texture), 0);
            *canvas = Some(Self { size, texture, frame });
        }
        Ok(())
    }

    unsafe fn begin(&self, gl: &glow::Context) {
        unsafe {
            // It isn't read while it is drawn.
            for unit in 0..UNITS.len() as u32 {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.frame));
            gl.viewport(0, 0, self.size.0, self.size.1);
            gl.invalidate_framebuffer(glow::FRAMEBUFFER, &[glow::COLOR_ATTACHMENT0]);
        }
    }

    unsafe fn delete(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.frame);
            gl.delete_texture(self.texture);
        }
    }
}

impl Set {
    unsafe fn delete(self, gl: &glow::Context) {
        unsafe {
            for picture in self.day.into_iter().chain(self.night) {
                gl.delete_texture(picture.texture);
            }
            if let Some(canvas) = self.small {
                canvas.delete(gl);
            }
            for (_, shape) in self.shapes {
                gl.delete_vertex_array(shape.vao);
                for buffer in shape.buffers {
                    gl.delete_buffer(buffer);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> impl Iterator<Item = Wallpaper> {
        Wallpaper::ALL
            .into_iter()
            .chain(Wallpaper::WORN)
            .chain([Wallpaper::Room, Wallpaper::Picture])
    }

    #[test]
    fn every_place_has_the_parts_that_its_shaders_need() {
        for wallpaper in all() {
            let place = place(wallpaper);
            assert!(!parts(place.code, &["PLACE"]).is_empty(), "{wallpaper:?}");
            for draw in place.draws {
                let (pass, name) = match draw {
                    Draw::Motes(_) => (Pass::Motes, "MOTES"),
                    Draw::Things(..) => (Pass::Things, "THINGS"),
                    Draw::Ribbons(_) => (Pass::Silk, "RIBBON"),
                };
                assert!(!parts(place.code, &[name]).is_empty(), "{wallpaper:?} {name}");
                for code in sources(&place, pass) {
                    let left = ["COMMON\n", "KINDS\n", "AIR\n", "MOTES\n", "THINGS\n", "RIBBON\n"];
                    let line = |name: &&str| code.lines().any(|line| line == name.trim());
                    assert_eq!(left.iter().find(|name| line(name)), None, "{wallpaper:?}");
                }
            }
        }
    }

    /// The names that a shader makes for all of its code: functions with what they take, structs and
    /// constants.
    fn names(code: &str) -> Vec<String> {
        let line = |line: &str| line.split("//").next().unwrap_or_default().trim().to_owned();
        let lines = code.lines().map(line).filter(|line| !line.starts_with('#'));
        let (mut all, mut depth, mut head) = (Vec::new(), 0, String::new());
        for sign in lines.collect::<Vec<_>>().join(" ").chars() {
            match sign {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ if depth == 0 => head.push(sign),
                _ => continue,
            }
            if depth > 1 || (depth == 0 && !matches!(sign, ';' | '}')) || sign == '}' && depth > 0 {
                continue;
            }
            let own = std::mem::take(&mut head);
            let own = own.trim_matches([' ', ';']);
            let last = |text: &str| text.split_whitespace().last().unwrap_or_default().to_owned();
            if sign == '{'
                && let Some((name, takes)) = own.split_once('(')
            {
                let kind = |one: &str| {
                    let mut words = one.trim_matches([' ', ')']).split(' ');
                    words.find(|word| !matches!(*word, "in" | "out" | "inout")).map(str::to_owned)
                };
                let takes: Vec<_> = takes.split(',').filter_map(kind).collect();
                all.push(format!("{}({})", last(name), takes.join(", ")));
            } else if own.starts_with("struct") {
                all.push(last(own));
            } else if own.starts_with("const") {
                let mut inside = 0;
                let ends = |sign: char| {
                    inside += i32::from(sign == '(') - i32::from(sign == ')');
                    sign == ',' && inside == 0
                };
                all.extend(own.split(ends).map(|one| last(one.split('=').next().unwrap())));
            }
        }
        all
    }

    /// Shader sources checked out with CRLF once lost their parts, and the upper screen stayed black
    /// behind the Blades core. Whatever the line ends, every marker is filled and no CR is left.
    #[test]
    fn shaders_keep_their_parts_with_crlf_line_ends() {
        let crlf = |code: &str| -> &'static str {
            Box::leak(code.replace("\r\n", "\n").replace('\n', "\r\n").into_boxed_str())
        };
        let core = place(Wallpaper::Core);
        let want = sources(&core, Pass::Back);
        assert!(want[1].contains("Ribs like on the lid"), "the core is spliced in");
        let windows = Place { code: crlf(core.code), kinds: core.kinds, ..core };
        let got = sources(&windows, Pass::Back);
        assert_eq!(got, want);
        for code in &got {
            assert!(!code.contains('\r'));
            assert!(!code.lines().any(|line| line.trim() == "PLACE" || line.trim() == "COMMON"));
        }
        for wallpaper in all() {
            let made = place(wallpaper);
            let windows = Place { code: crlf(made.code), kinds: made.kinds, ..made };
            for pass in [Pass::Back, Pass::Last, Pass::Motes, Pass::Things, Pass::Silk] {
                assert_eq!(sources(&windows, pass), sources(&made, pass), "{wallpaper:?} {pass:?}");
            }
        }
    }

    /// The fold and replica shaders take their lights at a LIGHT marker line, the same way.
    #[test]
    fn fold_and_replica_shaders_get_their_lights_with_crlf_line_ends() {
        let crlf = |code: &str| code.replace("\r\n", "\n").replace('\n', "\r\n");
        let fold = include_str!("../replicas/fold.frag");
        let replica = include_str!("../replicas/replica.frag");
        let splice = |source: &str| {
            crate::places::unix(source).replacen("LIGHT\n", &unix(crate::solid::LIGHT), 1)
        };
        for source in [fold, replica] {
            let want = splice(source);
            assert_ne!(want, unix(source), "the lights are spliced in");
            assert!(!want.lines().any(|line| line.trim() == "LIGHT"));
            let got = splice(&crlf(source));
            assert_eq!(got, want);
            assert!(!got.contains('\r'));
        }
    }

    /// A graphics chip refuses a name that is there twice, and then the page has no wallpaper. Nothing
    /// here compiles shaders, so only this notices.
    #[test]
    fn no_shader_has_a_name_twice() {
        assert_eq!(
            names(
                "const float A = by(1.0, 2.0), B = 1.0;\nfloat f(in vec2 at, float k) { if (k > 0.0) { return k; } return A; } // { \nstruct Mote { vec2 at; };"
            ),
            ["A", "B", "f(vec2, float)", "Mote"]
        );
        let mut functions = 0;
        for wallpaper in all() {
            let place = place(wallpaper);
            for pass in [Pass::Back, Pass::Last, Pass::Motes, Pass::Things, Pass::Silk] {
                for code in sources(&place, pass) {
                    let mut names = names(&code);
                    functions += names.len();
                    names.sort();
                    let twice = names.windows(2).find(|pair| pair[0] == pair[1]);
                    assert_eq!(twice, None, "{wallpaper:?} {pass:?}");
                }
            }
        }
        assert!(functions > 1000, "{functions}");
    }

    #[test]
    fn every_ripple_loop_stops_before_it_begins_without_ripples() {
        let mut loops = 0;
        for wallpaper in all() {
            let place = place(wallpaper);
            for pass in [Pass::Back, Pass::Last, Pass::Motes, Pass::Things, Pass::Silk] {
                for code in sources(&place, pass) {
                    assert!(!code.contains("\r\n"), "{wallpaper:?}");
                    let (mut start, mut depth) = (0, 0);
                    for (at, letter) in code.char_indices() {
                        match letter {
                            '{' => {
                                if depth == 0 {
                                    start = at;
                                }
                                depth += 1;
                            }
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    let body = &code[start..=at];
                                    if let Some(first) = body.find("vec4 r = u_rings[i];") {
                                        loops += 1;
                                        let guard = body
                                            .find("if (u_ring_count < 0.5) return")
                                            .unwrap_or_else(|| {
                                                panic!("{wallpaper:?} {pass:?}: {body}")
                                            });
                                        assert!(guard < first, "{wallpaper:?} {pass:?}");
                                        assert!(code.contains("uniform float u_ring_count;"));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if code.contains("float dice(int i, float k)") {
                        let dice = code.split("float dice(int i, float k)").nth(1).unwrap();
                        let dice = &dice[..dice.find('}').unwrap()];
                        assert!(dice.contains("mediump uint"), "{wallpaper:?}");
                        assert!(!dice.contains("sin(") && !dice.contains("43758"), "{wallpaper:?}");
                    }
                }
            }
        }
        assert!(loops > 0);
    }

    #[test]
    fn the_ripple_count_uniform_is_zero_when_no_ripple_is_active() {
        let uploaded = |rings: [[f32; 4]; 6]| {
            let mut sent = Vec::new();
            send_ring_count(&rings, |count| sent.push(count));
            assert_eq!(sent.len(), 1);
            sent[0]
        };
        let mut rings = [[0.0; 4]; 6];
        assert_eq!(uploaded(rings), 0.0);
        rings[5] = [0.2, -0.4, 0.5, 0.8];
        assert_eq!(uploaded(rings), 1.0);
        rings[0] = [-0.1, 0.1, 0.2, 0.3];
        assert_eq!(uploaded(rings), 2.0);
        rings[0][3] = 0.0;
        rings[5][3] = -0.1;
        assert_eq!(uploaded(rings), 0.0);
    }

    #[test]
    fn every_picture_and_shape_can_be_read() {
        for wallpaper in all() {
            let place = place(wallpaper);
            if let Some(plate) = place.plate {
                for file in [Some(plate.day), plate.night].into_iter().flatten() {
                    let pixels = read(file, plate.sky, ALL).unwrap();
                    assert_eq!(pixels.rgba.len(), pixels.size.0 * pixels.size.1 * 4);
                    // Twice as wide as high for the widest screens, or nearly as high as
                    // wide when the picture goes on through the lower screen.
                    let high = if Wallpaper::ALL.contains(&wallpaper) { 1.9 } else { 1.0 };
                    let ratio = pixels.size.0 as f32 / pixels.size.1 as f32;
                    assert!((ratio - 2.0 / high).abs() < 0.01, "{wallpaper:?}: {ratio}");
                    let sky = pixels.rgba[3];
                    assert_eq!(sky < 8, plate.sky.is_some(), "{wallpaper:?}: {sky}");
                }
            }
            for draw in place.draws {
                let Draw::Things(file, _) = draw else { continue };
                let (corners, triangles) = shape(file).unwrap();
                let most = triangles.chunks_exact(2).map(|i| u16::from_ne_bytes([i[0], i[1]]));
                assert_eq!(usize::from(most.max().unwrap()) + 1, corners.len() / 12);
                assert_eq!(triangles.len() % 6, 0);
            }
        }
    }

    #[test]
    fn each_screen_gets_its_part_of_a_plate() {
        let whole = read(HILLS.day, HILLS.sky, ALL).unwrap();
        let upper = read(HILLS.day, HILLS.sky, PARTS[0]).unwrap();
        assert_eq!(upper.rgba, whole.rgba[..upper.rgba.len()]);
        // `back.frag` shows this much of it at most, and a wave can push it a little further.
        const { assert!(PARTS[0][3] > 1.0 / 1.9 + 0.03) };
        let part = read(HILLS.day, HILLS.sky, PARTS[1]).unwrap();
        // It begins right where the upper screen ends, or a little above that.
        let (w, h) = whole.size;
        assert_eq!(part.size, ((0.84 * w as f32).round() as usize, h - h / 2));
        assert_eq!(part.rgba.len(), part.size.0 * part.size.1 * 4);
        let at = (h / 2 * w + (0.08 * w as f32).round() as usize) * 4;
        assert_eq!(part.rgba[..4], whole.rgba[at..at + 4]);
        // There is no sky in it.
        assert!(part.rgba.iter().skip(3).step_by(4).all(|open| *open > 250));
    }

    /// See [`cartigan_ui::scene::LOOP`]: a part of a turn would jump when the loop starts over.
    #[test]
    fn everything_goes_round_a_whole_number_of_times() {
        for wallpaper in all() {
            let code = place(wallpaper).code;
            for call in ["go(", "sw("] {
                for part in code.split(call).skip(1) {
                    let end = part.find([',', ')']).unwrap();
                    let Ok(rounds) = part[..end].trim().parse::<f32>() else { continue };
                    assert_eq!(rounds.fract(), 0.0, "{wallpaper:?}: {call}{rounds}");
                }
            }
        }
    }
}
