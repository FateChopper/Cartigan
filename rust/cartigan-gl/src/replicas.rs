//! Draws the machines that were modeled in every detail, what they mirror, and their own mirror
//! image on the ground.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use cartigan_ui::paint::{Ground, LAYER_PICTURE};
use cartigan_ui::replica::{Make, PARTS, Replica};
use cartigan_ui::theme::Color;
use glow::HasContext;

use crate::uploads::Echo;
use crate::{program, solid};

const VERTEX: &str = include_str!("../replicas/replica.vert");
const FRAGMENT: &str = include_str!("../replicas/replica.frag");
const MIRROR: [&str; 2] =
    [include_str!("../replicas/mirror.vert"), include_str!("../replicas/mirror.frag")];

/// What the surroundings look like, small, because a shell only mirrors them softly.
const WORLD: (i32, i32) = (128, 72);
/// The mirror image is this much smaller than a large screen, or half of a small one. The water
/// blurs it anyway.
const MIRRORED: i32 = 3;
/// How many units the numbers of a mesh reach.
const REACH: f32 = 160.0;

/// The most materials that a machine has, as in `replica.frag`.
const MATTERS: usize = 24;

fn file(make: Make) -> &'static [u8] {
    match make {
        Make::ThreeDs => include_bytes!("../replicas/three-ds.png"),
        Make::Snes => include_bytes!("../replicas/snes.png"),
        Make::N64 => include_bytes!("../replicas/n64.png"),
        Make::Genesis => include_bytes!("../replicas/genesis.png"),
        Make::ThirtyTwo => include_bytes!("../replicas/sega-32x.png"),
        Make::Master => include_bytes!("../replicas/master-system.png"),
        Make::Vcs => include_bytes!("../replicas/atari-2600.png"),
        Make::ProSystem => include_bytes!("../replicas/atari-7800.png"),
        Make::SuperSystem => include_bytes!("../replicas/atari-5200.png"),
        Make::Jaguar => include_bytes!("../replicas/atari-jaguar.png"),
        Make::Sg => include_bytes!("../replicas/sg-1000.png"),
        Make::Coleco => include_bytes!("../replicas/colecovision.png"),
        Make::Intv => include_bytes!("../replicas/intellivision.png"),
        Make::Odyssey => include_bytes!("../replicas/odyssey-2.png"),
        Make::Atari800 => include_bytes!("../replicas/atari-800.png"),
        Make::C64 => include_bytes!("../replicas/c64.png"),
        Make::Msx => include_bytes!("../replicas/msx.png"),
        Make::Spectrum => include_bytes!("../replicas/zx-spectrum.png"),
        Make::Other => include_bytes!("../replicas/fairchild-channel-f.png"),
        Make::Nes => include_bytes!("../replicas/nes.png"),
        Make::PcEngine => include_bytes!("../replicas/pc-engine.png"),
        Make::SuperGrafx => include_bytes!("../replicas/supergrafx.png"),
        Make::WiiU => include_bytes!("../replicas/wii-u.png"),
        Make::Ps3 => include_bytes!("../replicas/ps3.png"),
        Make::Naomi => include_bytes!("../replicas/naomi.png"),
        Make::St => include_bytes!("../replicas/atari-st.png"),
        Make::Amiga => include_bytes!("../replicas/amiga.png"),
        Make::Cpc => include_bytes!("../replicas/amstrad-cpc.png"),
        Make::Dos => include_bytes!("../replicas/dos.png"),
        Make::Scumm => include_bytes!("../replicas/scummvm.png"),
        Make::Doom => include_bytes!("../replicas/doom.png"),
        Make::X68000 => include_bytes!("../replicas/sharp-x68000.png"),
        Make::Pc88 => include_bytes!("../replicas/pc-88.png"),
        Make::Ps1 => include_bytes!("../replicas/ps1.png"),
        Make::Saturn => include_bytes!("../replicas/saturn.png"),
        Make::Dreamcast => include_bytes!("../replicas/dreamcast.png"),
        Make::GameCube => include_bytes!("../replicas/gamecube.png"),
        Make::PcEngineCd => include_bytes!("../replicas/pc-engine-cd.png"),
        Make::PcFx => include_bytes!("../replicas/pc-fx.png"),
        Make::Ps2 => include_bytes!("../replicas/ps2.png"),
        Make::Xbox => include_bytes!("../replicas/xbox.png"),
        Make::X360 => include_bytes!("../replicas/xbox-360.png"),
        Make::SegaCd => include_bytes!("../replicas/sega-cd.png"),
        Make::ThreeDo => include_bytes!("../replicas/3do.png"),
        Make::Cdi => include_bytes!("../replicas/cd-i.png"),
        Make::Pc => include_bytes!("../replicas/pc.png"),
        Make::Steam => include_bytes!("../replicas/steam.png"),
        Make::Gb => include_bytes!("../replicas/gb.png"),
        Make::Gbc => include_bytes!("../replicas/gbc.png"),
        Make::Gba => include_bytes!("../replicas/gba.png"),
        Make::GameGear => include_bytes!("../replicas/game-gear.png"),
        Make::Lynx => include_bytes!("../replicas/lynx.png"),
        Make::WonderSwan => include_bytes!("../replicas/wonderswan.png"),
        Make::Ngp => include_bytes!("../replicas/neo-geo-pocket.png"),
        Make::PokeMini => include_bytes!("../replicas/pokemon-mini.png"),
        Make::Psp => include_bytes!("../replicas/psp.png"),
        Make::Switch => include_bytes!("../replicas/switch.png"),
        Make::Vita => include_bytes!("../replicas/ps-vita.png"),
        Make::Peanuts => include_bytes!("../replicas/peanuts-native.png"),
        Make::Arcade => include_bytes!("../replicas/arcade.png"),
        Make::Virtual => include_bytes!("../replicas/virtual-boy.png"),
        Make::Watch => include_bytes!("../replicas/game-watch.png"),
        Make::Wii => include_bytes!("../replicas/wii.png"),
        Make::Vectrex => include_bytes!("../replicas/vectrex.png"),
        Make::Ds => include_bytes!("../replicas/nds.png"),
    }
}

/// A mesh as it goes to the graphics chip.
pub(crate) struct Shape {
    /// Twelve bytes each: place, direction, material, and how open it lies.
    pub corners: Vec<u8>,
    pub triangles: Vec<u16>,
    pub look: Look,
}

/// What a mesh is put together from.
#[derive(Default)]
pub(crate) struct Look {
    /// Where the triangles of each part begin and end.
    pub parts: Vec<(i32, i32)>,
    /// What each surface is made of: its color, how rough it is, how much of a metal, how thick its
    /// varnish, and how much of the mold's grain, or of flakes under the varnish, it shows.
    paints: Vec<[f32; 3]>,
    feels: Vec<[f32; 4]>,
}

/// Reads what `kit.py` wrote: steps from one corner to the next, with bytes of one kind side by
/// side.
pub(crate) fn read(file: &[u8]) -> Option<Shape> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(file)).read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()?];
    reader.next_frame(&mut bytes).ok()?;
    let mut rest = bytes.as_slice();
    let mut take = |many: usize| {
        let (now, later) = rest.split_at_checked(many)?;
        rest = later;
        Some(now)
    };
    let pair = |bytes: &[u8], at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let head = take(4)?;
    let (parts, matters) = (usize::from(pair(head, 0)), usize::from(pair(head, 2)));
    if parts > PARTS || matters > MATTERS {
        return None;
    }
    let mut look = Look::default();
    for matter in take(7 * matters)?.chunks_exact(7) {
        look.paints.push([0, 1, 2].map(|i| (f32::from(matter[i]) / 255.0).powi(2)));
        look.feels.push([3, 4, 5, 6].map(|i| f32::from(matter[i] as i8) / 40.0));
    }
    let counts = take(4 * parts)?;
    let mut shape = Shape { corners: Vec::new(), triangles: Vec::new(), look };
    for part in 0..parts {
        let corners = usize::from(pair(counts, 4 * part));
        let numbers = 3 * usize::from(pair(counts, 4 * part + 2));
        let first = shape.corners.len() / 12;
        let columns = take(12 * corners)?;
        let start = shape.corners.len();
        shape.corners.resize(start + 12 * corners, 0);
        for number in 0..5 {
            let (low, high) = (2 * number * corners, (2 * number + 1) * corners);
            let mut sum = 0_u16;
            for corner in 0..corners {
                let step = u16::from_le_bytes([columns[low + corner], columns[high + corner]]);
                sum = sum.wrapping_add(step);
                shape.corners[start + 12 * corner + 2 * number..][..2]
                    .copy_from_slice(&sum.to_le_bytes());
            }
        }
        for byte in 10..12 {
            let mut sum = 0_u8;
            for corner in 0..corners {
                sum = sum.wrapping_add(columns[byte * corners + corner]);
                shape.corners[start + 12 * corner + byte] = sum;
            }
        }
        let steps = take(2 * numbers)?;
        let from = shape.triangles.len() as i32;
        let (mut sum, first) = (0_u16, u16::try_from(first).ok()?);
        for number in 0..numbers {
            sum = sum.wrapping_add(u16::from_le_bytes([steps[number], steps[numbers + number]]));
            shape.triangles.push(first.checked_add(sum)?);
        }
        shape.look.parts.push((from, shape.triangles.len() as i32));
    }
    Some(shape)
}

struct Mesh {
    make: Make,
    vao: glow::VertexArray,
    buffers: [glow::Buffer; 2],
    look: Look,
    echo: Option<Echo>,
}

/// A picture to draw in, with everything that goes with it.
struct Canvas {
    size: (i32, i32),
    texture: glow::Texture,
    frame: glow::Framebuffer,
    depth: Option<glow::Renderbuffer>,
}

/// The names of what a shader is told, in the order of [`Shader::places`].
const NAMES: [&str; 20] = [
    "u_size", "u_studio", "u_part", "u_eye", "u_order", "u_paint", "u_feel", "u_lid", "u_panes",
    "u_uv", "u_lit", "u_plain", "u_world_", "u_flip", "u_which", "u_reach", "u_page", "u_hides",
    "u_lamp", "u_glow",
];

struct Shader {
    program: glow::Program,
    places: [Option<glow::UniformLocation>; NAMES.len()],
}

struct Tools {
    /// The full one, and the one for a handheld that can't keep up with it.
    shaders: [Shader; 2],
    mirror: glow::Program,
    mirror_places: [Option<glow::UniformLocation>; 4],
    empty: glow::VertexArray,
}

#[derive(Default)]
pub(crate) struct Replicas {
    /// `Some(None)` where the graphics chip doesn't take them.
    tools: Option<Option<Tools>>,
    #[cfg(not(target_arch = "wasm32"))]
    comes: Option<(Make, Receiver<Option<Shape>>)>,
    mesh: Option<Mesh>,
    world: Option<Canvas>,
    mirror: Option<Canvas>,
    /// Whether [`Replicas::world`] has the surroundings of this frame.
    pub around: bool,
    /// It was in the last frame.
    used: bool,
    /// A machine was needed since the last frame. Folders take the rest without one.
    gathered: bool,
}

/// Where the mirrored part of the ground begins and ends, as a share of the width.
fn spanned(ground: &Ground, wide: f32) -> [f32; 2] {
    ground.span.map(|at| (at * ground.scale / wide).clamp(0.0, 1.0))
}

/// How a machine is drawn.
#[derive(Clone, Copy)]
pub(crate) struct Draw<'a> {
    pub size: (f32, f32),
    pub studio: &'a [[f32; 3]; 4],
    /// The first texture unit that nothing else uses. The one before it has the grain.
    pub unit: u32,
    pub upside_down: bool,
}

/// # Safety
/// For all of these, the context must be current on this thread.
impl Replicas {
    /// Makes the shaders, which takes longer than a frame.
    pub unsafe fn prepare(&mut self, gl: &glow::Context) -> Result<(), String> {
        if self.tools.is_some() {
            return Ok(());
        }
        let made = unsafe { Tools::new(gl) };
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(tools) = &made {
            // Drivers finish a shader only when it draws. All these corners are in one place, so
            // nothing shows.
            unsafe {
                gl.bind_vertex_array(Some(tools.empty));
                for shader in &tools.shaders {
                    gl.use_program(Some(shader.program));
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                }
                gl.bind_vertex_array(None);
            }
        }
        let problem = made.as_ref().err().cloned();
        self.tools = Some(made.ok());
        problem.map_or(Ok(()), Err)
    }

    /// Gets the mesh of a machine. The app doesn't wait for it, because reading it takes longer than
    /// a frame.
    pub unsafe fn gather(&mut self, gl: &glow::Context, make: Make) -> Result<(), String> {
        self.gathered = true;
        if self.mesh.as_ref().is_some_and(|mesh| mesh.make == make) {
            return Ok(());
        }
        #[cfg(not(target_arch = "wasm32"))]
        let shape = {
            if self.comes.as_ref().is_none_or(|(coming, _)| *coming != make) {
                let (to, comes) = channel();
                let work = move || _ = to.send(read(file(make)));
                let thread = std::thread::Builder::new().name("machine".into()).spawn(work);
                thread.map_err(|error| error.to_string())?;
                self.comes = Some((make, comes));
            }
            match self.comes.as_ref().map(|(_, comes)| comes.try_recv()) {
                Some(Ok(shape)) => shape,
                Some(Err(TryRecvError::Empty)) => return Ok(()),
                _ => None,
            }
        };
        #[cfg(target_arch = "wasm32")]
        let shape = read(file(make));
        let shape = shape.ok_or("A machine can't be read.")?;
        unsafe {
            if let Some(old) = self.mesh.take() {
                old.delete(gl);
            }
            self.mesh = Some(Mesh::new(gl, make, shape)?);
        }
        Ok(())
    }

    /// Lets go of what the last frame didn't need. The shaders stay.
    pub unsafe fn after(&mut self, gl: &glow::Context) {
        if std::mem::take(&mut self.gathered) {
            // An insert draws every frame anyway.
            if let Some(mesh) = &mut self.mesh {
                unsafe { Echo::again(&mut mesh.echo, gl) };
            }
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.comes = None;
            }
            if let Some(mesh) = self.mesh.take() {
                unsafe { mesh.delete(gl) };
            }
        }
        if std::mem::take(&mut self.used) {
            return;
        }
        unsafe {
            for canvas in [self.world.take(), self.mirror.take()].into_iter().flatten() {
                canvas.delete(gl);
            }
        }
    }

    /// Prepares the small picture of the surroundings for drawing, and returns its size.
    pub unsafe fn begin_world(&mut self, gl: &glow::Context) -> Result<(f32, f32), String> {
        self.used = true;
        unsafe {
            if self.world.is_none() {
                self.world = Some(Canvas::new(gl, WORLD, true)?);
            }
            if let Some(world) = &self.world {
                world.begin(gl);
            }
        }
        Ok((WORLD.0 as f32, WORLD.1 as f32))
    }

    /// The surroundings of this frame.
    pub fn world(&self) -> Option<glow::Texture> {
        self.world.as_ref().filter(|_| self.around).map(|world| world.texture)
    }

    /// Whether the shaders are there already.
    pub fn is_ready(&self) -> bool {
        matches!(self.tools, Some(Some(_)))
    }

    /// Makes the smaller copies, for rough surfaces.
    pub unsafe fn end_world(&mut self, gl: &glow::Context) {
        if let Some(world) = &self.world {
            unsafe {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(world.texture));
                gl.generate_mipmap(glow::TEXTURE_2D);
            }
            self.around = true;
        }
    }

    /// Draws the mirror images into a small picture. The caller binds the textures.
    pub unsafe fn reflect(
        &mut self,
        gl: &glow::Context,
        replica: &Replica,
        how: Draw<'_>,
    ) -> Result<(), String> {
        unsafe {
            self.begin_mirror(gl, how.size)?;
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.enable(glow::CULL_FACE);
            self.draw(gl, replica, Draw { upside_down: true, ..how });
        }
        Ok(())
    }

    /// Prepares the picture of the mirror images for drawing.
    pub unsafe fn begin_mirror(
        &mut self,
        gl: &glow::Context,
        (w, h): (f32, f32),
    ) -> Result<(), String> {
        let part = if h < 800.0 { 2 } else { MIRRORED };
        let size = (w as i32 / part, h as i32 / part);
        unsafe {
            if self.mirror.as_ref().is_none_or(|mirror| mirror.size != size) {
                if let Some(old) = self.mirror.take() {
                    old.delete(gl);
                }
                self.mirror = Some(Canvas::new(gl, size, false)?);
            }
            if let Some(mirror) = &self.mirror {
                mirror.begin(gl);
            }
        }
        Ok(())
    }

    /// Leaves out what [`Self::lay`] won't show: the ground beside the folder, and everything above
    /// the ground.
    pub unsafe fn only(&self, gl: &glow::Context, ground: Ground, size: (f32, f32)) {
        let Some(mirror) = &self.mirror else { return };
        let (w, h) = (mirror.size.0 as f32, mirror.size.1 as f32);
        let [from, to] = spanned(&ground, size.0).map(|at| at * w);
        // The waves also reach a little higher than its edge.
        let top = (1.0 - (ground.floor - 12.0) * ground.scale / size.1).clamp(0.0, 1.0) * h;
        unsafe {
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(from.floor() as i32, 0, (to - from).ceil() as i32 + 1, top.ceil() as i32);
        }
    }

    /// Puts the mirror image on the ground.
    pub unsafe fn lay(&self, gl: &glow::Context, ground: Ground, (w, h): (f32, f32), time: f32) {
        let Some(Some(tools)) = &self.tools else { return };
        let scale = ground.scale;
        let floor = 1.0 - ground.floor * scale / h;
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(tools.mirror));
            let [place, look, picture, span] = &tools.mirror_places;
            let [from, to] = spanned(&ground, w);
            gl.uniform_2_f32(span.as_ref(), from, to);
            gl.uniform_4_f32(place.as_ref(), floor, w / h, scale / h, time);
            let [shade, middle, half] = ground.shade;
            gl.uniform_4_f32(look.as_ref(), ground.mirror, shade, middle, half);
            gl.uniform_1_i32(picture.as_ref(), 0);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, self.mirror.as_ref().map(|mirror| mirror.texture));
            gl.bind_vertex_array(Some(tools.empty));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.bind_vertex_array(None);
        }
    }

    /// Draws one machine.
    pub unsafe fn draw(&self, gl: &glow::Context, replica: &Replica, how: Draw<'_>) {
        let (Some(Some(tools)), Some(mesh)) = (&self.tools, &self.mesh) else { return };
        if mesh.make != replica.make {
            return;
        }
        let shader = &tools.shaders[usize::from(replica.lite)];
        let [
            size,
            studio,
            part,
            eye,
            order,
            paint,
            feel,
            lid,
            panes,
            uv,
            lit,
            plain,
            world,
            flip,
            which,
            reach,
            page,
            hides,
            lamp,
            glow,
        ] = shader.places.each_ref().map(Option::as_ref);
        let linear = |color: [f32; 3]| color.map(|v| v * v);
        let Look { parts, paints, feels } = &mesh.look;
        let plates = replica.panes.map(|pane| [pane.at, pane.right, pane.down]);
        let uvs = replica.panes.map(|pane| pane.uv);
        let bare = |color: Color| {
            let [r, g, b, _] = color.0;
            linear([r, g, b])
        };
        let colors = replica.plain.map(bare);
        unsafe {
            gl.use_program(Some(shader.program));
            gl.uniform_2_f32(size, how.size.0, how.size.1);
            gl.uniform_3_f32_slice(studio, how.studio.as_flattened());
            gl.uniform_4_f32_slice(eye, &replica.eye);
            gl.uniform_4_f32_slice(order, &replica.order);
            gl.uniform_3_f32_slice(paint, paints.as_flattened());
            gl.uniform_4_f32_slice(feel, feels.as_flattened());
            gl.uniform_3_f32_slice(lid, replica.lid.as_flattened());
            gl.uniform_3_f32_slice(panes, plates.as_flattened().as_flattened());
            gl.uniform_4_f32_slice(uv, uvs.as_flattened());
            let [upper, lower] = replica.panes.map(|pane| pane.lit);
            let shown = f32::from(u8::from(replica.picture.is_some()))
                * if replica.fills { 2.0 } else { 1.0 };
            gl.uniform_4_f32(lit, upper, lower, replica.lamp[3], shown);
            gl.uniform_3_f32_slice(hides, &bare(replica.hides));
            gl.uniform_4_f32_slice(lamp, &replica.lamp);
            gl.uniform_3_f32_slice(glow, &bare(replica.glow));
            gl.uniform_3_f32_slice(plain, colors.as_flattened());
            gl.uniform_1_f32(reach, REACH);
            let layer = LAYER_PICTURE + replica.picture.unwrap_or(0);
            gl.uniform_1_i32(page, layer as i32);
            gl.active_texture(glow::TEXTURE0 + how.unit);
            let seen = self.world.as_ref().filter(|_| self.around);
            gl.bind_texture(glow::TEXTURE_2D, seen.map(|world| world.texture));
            gl.uniform_1_f32(world, f32::from(u8::from(seen.is_some())));
            let turned = f32::from(u8::from(how.upside_down));
            gl.uniform_2_f32(flip, turned, replica.floor);
            // Upside down, what was the front of a triangle runs the other way.
            gl.cull_face(if how.upside_down { glow::FRONT } else { glow::BACK });
            gl.bind_vertex_array(Some(mesh.vao));
            // What moves hides more of the body than the other way round.
            for (index, (from, to)) in parts.iter().enumerate().rev() {
                let lid = replica.folds && index == 1;
                gl.uniform_1_f32(which, f32::from(u8::from(lid)));
                gl.uniform_4_f32_slice(part, replica.parts[index].as_flattened());
                gl.draw_elements(glow::TRIANGLES, to - from, glow::UNSIGNED_SHORT, 2 * from);
            }
            gl.cull_face(glow::BACK);
        }
    }
}

impl Tools {
    unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            let shaders = [Shader::new(gl, false)?, Shader::new(gl, true)?];
            let mirror = program(gl, MIRROR[0], MIRROR[1])?;
            let mirror_places = ["u_place", "u_much", "u_image", "u_span"]
                .map(|name| gl.get_uniform_location(mirror, name));
            let empty = gl.create_vertex_array()?;
            Ok(Self { shaders, mirror, mirror_places, empty })
        }
    }
}

impl Shader {
    /// The `lite` one leaves out what costs the most and shows the least.
    unsafe fn new(gl: &glow::Context, lite: bool) -> Result<Self, String> {
        let fragment = crate::places::unix(FRAGMENT).replacen(
            "LIGHT\n",
            &crate::places::unix(solid::LIGHT),
            1,
        );
        let [vertex, fragment] = [VERTEX, &fragment]
            .map(|text| text.replacen("LITE\n", &format!("const bool LITE = {lite};\n"), 1));
        unsafe {
            let program = program(gl, &vertex, &fragment)?;
            let places = NAMES.map(|name| gl.get_uniform_location(program, name));
            gl.use_program(Some(program));
            for (unit, name) in ["u_grain", "u_world"].iter().enumerate() {
                let unit = cartigan_ui::paint::LAYER_FILL + unit;
                gl.uniform_1_i32(gl.get_uniform_location(program, name).as_ref(), unit as i32);
            }
            Ok(Self { program, places })
        }
    }
}

/// Says how the bound buffer holds the corners of a mesh.
///
/// # Safety
/// The context must be current, with the buffer and an array of vertices bound.
pub(crate) unsafe fn corners(gl: &glow::Context) {
    unsafe {
        for (index, (size, kind, whole, offset)) in [
            (3, glow::SHORT, true, 0),
            (2, glow::SHORT, true, 6),
            (2, glow::UNSIGNED_BYTE, false, 10),
        ]
        .into_iter()
        .enumerate()
        {
            gl.enable_vertex_attrib_array(index as u32);
            gl.vertex_attrib_pointer_f32(index as u32, size, kind, whole, 12, offset);
        }
    }
}

impl Mesh {
    unsafe fn new(gl: &glow::Context, make: Make, shape: Shape) -> Result<Self, String> {
        unsafe {
            let triangles = crate::bytes(&shape.triangles).to_vec();
            let echo = Echo::new(gl, shape.corners, triangles)?;
            corners(gl);
            gl.bind_vertex_array(None);
            Ok(Self {
                make,
                vao: echo.vao,
                buffers: echo.buffers,
                look: shape.look,
                echo: Some(echo),
            })
        }
    }

    unsafe fn delete(self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            self.buffers.into_iter().for_each(|buffer| gl.delete_buffer(buffer));
        }
    }
}

impl Canvas {
    /// `copies` for one with smaller copies, and otherwise it has depth.
    unsafe fn new(gl: &glow::Context, size: (i32, i32), copies: bool) -> Result<Self, String> {
        unsafe {
            let texture = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            let steps = if copies { 1 + size.0.max(size.1).ilog2() as i32 } else { 1 };
            gl.tex_storage_2d(glow::TEXTURE_2D, steps, glow::RGBA8, size.0, size.1);
            let small = if copies { glow::LINEAR_MIPMAP_LINEAR } else { glow::LINEAR };
            for (name, value) in [
                (glow::TEXTURE_MIN_FILTER, small),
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
            let depth = if copies {
                None
            } else {
                let depth = gl.create_renderbuffer()?;
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth));
                let form = glow::DEPTH_COMPONENT24;
                gl.renderbuffer_storage(glow::RENDERBUFFER, form, size.0, size.1);
                let (to, kind) = (glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER);
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, to, kind, Some(depth));
                Some(depth)
            };
            Ok(Self { size, texture, frame, depth })
        }
    }

    unsafe fn begin(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.frame));
            gl.viewport(0, 0, self.size.0, self.size.1);
            gl.disable(glow::SCISSOR_TEST);
            gl.depth_mask(true);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            let depth = if self.depth.is_some() { glow::DEPTH_BUFFER_BIT } else { 0 };
            gl.clear(glow::COLOR_BUFFER_BIT | depth);
        }
    }

    unsafe fn delete(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.frame);
            gl.delete_texture(self.texture);
            if let Some(depth) = self.depth {
                gl.delete_renderbuffer(depth);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_machine_can_be_read() {
        for make in Make::ALL {
            let shape = read(file(make)).expect("a mesh");
            let corners = shape.corners.len() / 12;
            assert!(shape.triangles.iter().all(|corner| usize::from(*corner) < corners));
            let parts = &shape.look.parts;
            assert_eq!(parts.last().map(|part| part.1 as usize), Some(shape.triangles.len()));
            // A handheld draws it 120 times a second.
            assert!(shape.triangles.len() / 3 < 70_000, "{}", shape.triangles.len() / 3);
            let matters = shape.look.feels.len();
            assert!(shape.corners.chunks_exact(12).all(|c| usize::from(c[10]) < matters));
        }
    }
}
