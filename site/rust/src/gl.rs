//! The little that the page needs from WebGL: programs, shapes and pictures.

use crate::math::{M4, V3, color, part, scale, turn, undo, unit};
use crate::shape::Solid;
use js_sys::{Float32Array, Reflect, Uint32Array};
use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::{JsCast, JsValue};
pub use web_sys::WebGl2RenderingContext as Gl;
use web_sys::{HtmlCanvasElement, WebGlBuffer, WebGlProgram, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject};

/// Reflections of a bright studio, sharper to the left and softer to the right.
const ROOM: &[u8] = include_bytes!("room.bin");

/// Opens WebGL on a canvas, or says why that can't be.
pub fn open(canvas: &HtmlCanvasElement, quick_only: bool) -> Result<Gl, String> {
    let options = js_sys::Object::new();
    let set = |name: &str, value: JsValue| Reflect::set(&options, &name.into(), &value);
    let _ = set("antialias", true.into());
    let _ = set("alpha", true.into());
    let _ = set("powerPreference", "high-performance".into());
    let _ = set("failIfMajorPerformanceCaveat", quick_only.into());
    let context = canvas.get_context_with_context_options("webgl2", &options);
    let gl: Gl = context.ok().flatten().ok_or("No WebGL 2")?.unchecked_into();
    if quick_only && is_software(&gl) {
        close(&gl);
        return Err("No graphics chip".into());
    }
    gl.enable(Gl::DEPTH_TEST);
    gl.enable(Gl::CULL_FACE);
    Ok(gl)
}

fn is_software(gl: &Gl) -> bool {
    // WEBGL_debug_renderer_info, and its UNMASKED_RENDERER_WEBGL.
    if gl.get_extension("WEBGL_debug_renderer_info").ok().flatten().is_none() {
        return false;
    }
    let name = gl.get_parameter(0x9246).ok().and_then(|n| n.as_string()).unwrap_or_default().to_lowercase();
    ["swiftshader", "llvmpipe", "software", "basic render"].iter().any(|n| name.contains(n))
}

/// Gives the memory back at once.
pub fn close(gl: &Gl) {
    if let Ok(Some(end)) = gl.get_extension("WEBGL_lose_context")
        && let Ok(lose) = Reflect::get(&end, &"loseContext".into())
        && let Ok(lose) = lose.dyn_into::<js_sys::Function>()
    {
        let _ = lose.call0(&end);
    }
}

pub struct Program {
    gl: Gl,
    program: WebGlProgram,
    places: RefCell<HashMap<&'static str, Option<WebGlUniformLocation>>>,
}

impl Program {
    /// Begins to build a program. The browser can do that beside the page, so ask `ready` before the first use.
    pub fn new(gl: &Gl, vertex: &str, fragment: &str, with: &[&str]) -> Option<Self> {
        let program = gl.create_program()?;
        let names: String = with.iter().map(|name| format!("#define {name}\n")).collect();
        for (kind, code) in [(Gl::VERTEX_SHADER, vertex), (Gl::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(&shader, &format!("#version 300 es\n{names}{code}"));
            gl.compile_shader(&shader);
            gl.attach_shader(&program, &shader);
        }
        gl.link_program(&program);
        Some(Self { gl: gl.clone(), program, places: RefCell::default() })
    }

    /// Whether it can be used without a wait.
    pub fn ready(&self) -> bool {
        // COMPLETION_STATUS_KHR. Without the extension there is nothing to ask.
        self.gl.get_extension("KHR_parallel_shader_compile").ok().flatten().is_none()
            || self.gl.get_program_parameter(&self.program, 0x91B1).as_bool().unwrap_or(true)
    }

    /// What is wrong with it, if anything.
    pub fn fault(&self) -> Option<String> {
        if self.gl.get_program_parameter(&self.program, Gl::LINK_STATUS).is_truthy() || self.gl.is_context_lost() {
            return None;
        }
        let shaders = self.gl.get_attached_shaders(&self.program)?;
        let notes = shaders.iter().filter_map(|s| self.gl.get_shader_info_log(s.unchecked_ref()));
        Some(notes.chain(self.gl.get_program_info_log(&self.program)).collect())
    }

    pub fn begin(&self) {
        self.gl.use_program(Some(&self.program));
    }

    fn at(&self, name: &'static str) -> Option<WebGlUniformLocation> {
        let mut places = self.places.borrow_mut();
        places.entry(name).or_insert_with(|| self.gl.get_uniform_location(&self.program, name)).clone()
    }

    pub fn one(&self, name: &'static str, x: f32) {
        self.gl.uniform1f(self.at(name).as_ref(), x);
    }
    pub fn two(&self, name: &'static str, [x, y]: [f32; 2]) {
        self.gl.uniform2f(self.at(name).as_ref(), x, y);
    }
    pub fn three(&self, name: &'static str, v: &[f32]) {
        self.gl.uniform3fv_with_f32_array(self.at(name).as_ref(), v);
    }
    pub fn nine(&self, name: &'static str, m: &[f32; 9]) {
        self.gl.uniform_matrix3fv_with_f32_array(self.at(name).as_ref(), false, m);
    }
    pub fn sixteen(&self, name: &'static str, m: &M4) {
        self.gl.uniform_matrix4fv_with_f32_array(self.at(name).as_ref(), false, m);
    }
    /// Says in which slot a picture is.
    pub fn slot(&self, name: &'static str, slot: i32) {
        self.gl.uniform1i(self.at(name).as_ref(), slot);
    }

    pub fn paint(&self, paint: &Paint) {
        self.three("color", &paint.color);
        self.three("glow", &paint.glow);
        self.one("rough", paint.rough);
        self.one("coat", paint.coat);
        self.one("coatRough", paint.coat_rough);
    }

    /// The sun, the room and the camera.
    pub fn light(&self, sun: V3, strength: f32, room: f32, camera: &M4) {
        self.three("sunFrom", &unit(turn(&undo(camera), sun)));
        self.three("sunColor", &[strength; 3]);
        self.one("room", room);
        self.nine("toWorld", &part(camera));
        self.slot("roomLight", 0);
    }
}

#[derive(Clone, Copy)]
pub struct Paint {
    pub color: V3,
    pub glow: V3,
    pub rough: f32,
    pub coat: f32,
    pub coat_rough: f32,
}

impl Paint {
    pub const fn new(color: V3, rough: f32, coat: f32, coat_rough: f32) -> Self {
        Self { color, glow: [0.; 3], rough, coat, coat_rough }
    }
}

pub fn dim(hex: &str, by: f32) -> V3 {
    scale(color(hex), by)
}

fn floats(gl: &Gl, data: &[f32]) -> Option<WebGlBuffer> {
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &Float32Array::from(data), Gl::STATIC_DRAW);
    Some(buffer)
}

/// A shape on the graphics chip, once or many times.
pub struct Mesh {
    gl: Gl,
    parts: WebGlVertexArrayObject,
    corners: i32,
    copies: i32,
}

impl Mesh {
    pub fn new(gl: &Gl, solid: &Solid) -> Option<Self> {
        Self::many(gl, solid, &[])
    }

    /// `copies` has six numbers for each: where it goes, and its color or size.
    pub fn many(gl: &Gl, solid: &Solid, copies: &[f32]) -> Option<Self> {
        let parts = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(&parts));
        let read = |first: u32, each: u32| {
            for i in 0..2 {
                gl.enable_vertex_attrib_array(first + i);
                gl.vertex_attrib_pointer_with_i32(first + i, 3, Gl::FLOAT, false, 24, 12 * i as i32);
                gl.vertex_attrib_divisor(first + i, each);
            }
        };
        floats(gl, &solid.data)?;
        read(0, 0);
        if !copies.is_empty() {
            floats(gl, copies)?;
            read(2, 1);
        }
        gl.bind_vertex_array(None);
        Some(Self { gl: gl.clone(), parts, corners: solid.corners() as i32, copies: (copies.len() / 6) as i32 })
    }

    pub fn draw(&self) {
        self.gl.bind_vertex_array(Some(&self.parts));
        if self.copies > 0 {
            self.gl.draw_arrays_instanced(Gl::TRIANGLES, 0, self.corners, self.copies);
        } else {
            self.gl.draw_arrays(Gl::TRIANGLES, 0, self.corners);
        }
    }
}

/// How a picture is read between its pixels.
pub fn reading(gl: &Gl, small: u32, large: u32) {
    let set = |name, value: u32| gl.tex_parameteri(Gl::TEXTURE_2D, name, value as i32);
    set(Gl::TEXTURE_MIN_FILTER, small);
    set(Gl::TEXTURE_MAG_FILTER, large);
    set(Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE);
    set(Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE);
}

/// The light of the room, in slot 0.
pub fn room(gl: &Gl) -> Option<WebGlTexture> {
    let texture = gl.create_texture()?;
    gl.active_texture(Gl::TEXTURE0);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
    let numbers: Vec<u32> = ROOM.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
        Gl::TEXTURE_2D, 0, Gl::RGB9_E5 as i32, 336, 96, 0, Gl::RGB, Gl::UNSIGNED_INT_5_9_9_9_REV,
        Some(&Uint32Array::from(&numbers[..])),
    ).ok()?;
    reading(gl, Gl::LINEAR, Gl::LINEAR);
    Some(texture)
}

/// A drawn picture, for the front of a card.
pub fn picture(gl: &Gl, from: &HtmlCanvasElement) -> Option<WebGlTexture> {
    let texture = gl.create_texture()?;
    gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
    gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 1);
    gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
        Gl::TEXTURE_2D, 0, Gl::SRGB8_ALPHA8 as i32, Gl::RGBA, Gl::UNSIGNED_BYTE, from,
    ).ok()?;
    gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 0);
    gl.generate_mipmap(Gl::TEXTURE_2D);
    reading(gl, Gl::LINEAR_MIPMAP_LINEAR, Gl::LINEAR);
    // TEXTURE_MAX_ANISOTROPY_EXT keeps a card sharp when it is seen from the side.
    if gl.get_extension("EXT_texture_filter_anisotropic").ok().flatten().is_some() {
        gl.tex_parameterf(Gl::TEXTURE_2D, 0x84FE, 8.);
    }
    Some(texture)
}

