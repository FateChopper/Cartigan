//! OpenGL ES 3 and WebGL 2 renderer. Each screen has its own renderer and context.
//!
//! A frame is at most two instanced draw calls for the interface and one call per model.

use std::collections::HashMap;

use cartigan_ui::Painter;
use cartigan_ui::geometry::Mat4;
use cartigan_ui::mesh::{self, Mesh, Vertex};
use cartigan_ui::paint::{ART_ATLAS, GLYPH_ATLAS, MODEL_TEXTURES, PAGE_SLOT, Sprite, Upload};
use glow::HasContext;

const SPRITE_VS: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec4 a_rect;
layout(location=1) in vec4 a_uv;
layout(location=2) in vec4 a_top;
layout(location=3) in vec4 a_bottom;
layout(location=4) in vec4 a_shape;
layout(location=5) in vec4 a_clip;
uniform vec2 u_size;
out vec2 v_local;
out vec2 v_uv;
out vec4 v_color;
flat out vec2 v_half;
flat out vec3 v_shape;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    // Room for antialiasing, or for the blur of a soft shape.
    float grow = a_shape.w == 0.0 ? a_shape.y + 1.0 : (a_shape.w == 3.0 ? 1.0 : 0.0);
    vec2 local = corner * (a_rect.zw + grow);
    float s = sin(a_shape.z), c = cos(a_shape.z);
    vec2 pixel = a_rect.xy + vec2(c * local.x - s * local.y, s * local.x + c * local.y);
    if (a_shape.z == 0.0) {
        // Cut to the clip rectangle here, so clipping costs nothing per pixel.
        pixel = clamp(pixel, a_clip.xy, a_clip.zw);
        local = pixel - a_rect.xy;
    }
    vec2 t = local / max(a_rect.zw, vec2(0.0001)) * 0.5 + 0.5;
    v_local = local;
    v_uv = mix(a_uv.xy, a_uv.zw, t);
    v_color = mix(a_top, a_bottom, clamp(t.y, 0.0, 1.0));
    v_half = a_rect.zw;
    v_shape = vec3(min(a_shape.x, min(a_rect.z, a_rect.w)), a_shape.y, a_shape.w);
    gl_Position = vec4(pixel / u_size * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
}";

const SPRITE_FS: &str = r"#version 300 es
precision mediump float;
in highp vec2 v_local;
in highp vec2 v_uv;
in vec4 v_color;
flat in highp vec2 v_half;
flat in highp vec3 v_shape;
uniform sampler2D u_glyphs;
uniform sampler2D u_art;
uniform sampler2D u_page;
out vec4 color;
void main() {
    if (v_shape.z == 1.0) {
        color = v_color * texture(u_glyphs, v_uv).r;
        color.rgb = v_color.rgb * color.a;
        return;
    }
    highp vec2 q = abs(v_local) - v_half + v_shape.x;
    highp float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - v_shape.x;
    vec4 c = v_color;
    float cover;
    if (v_shape.z == 3.0) {
        cover = clamp(0.5 - abs(d + v_shape.y * 0.5) + v_shape.y * 0.5, 0.0, 1.0);
    } else if (v_shape.y > 0.0) {
        cover = smoothstep(v_shape.y, -v_shape.y, d);
        cover *= cover;
    } else {
        cover = clamp(0.5 - d, 0.0, 1.0);
    }
    if (v_shape.z == 2.0) c *= texture(u_art, v_uv);
    if (v_shape.z == 4.0) c *= texture(u_page, v_uv);
    float a = c.a * cover;
    // A pinch of noise hides banding in dark gradients.
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4(c.rgb * a + noise / 255.0 * a, a);
}";

const MODEL_VS: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec3 a_position;
layout(location=1) in vec3 a_normal;
layout(location=2) in vec2 a_uv;
layout(location=3) in float a_part;
uniform mat4 u_model;
uniform mat4 u_projection;
out vec3 v_normal;
out vec3 v_view;
out vec2 v_uv;
flat out float v_part;
void main() {
    vec4 world = u_model * vec4(a_position, 1.0);
    v_normal = mat3(u_model) * a_normal;
    v_view = vec3(0.0, 0.0, CAMERA) - world.xyz;
    v_uv = a_uv;
    v_part = a_part;
    gl_Position = u_projection * vec4(world.xy, world.z - CAMERA, 1.0);
}";

const MODEL_FS: &str = r"#version 300 es
precision mediump float;
in highp vec3 v_normal;
in highp vec3 v_view;
in highp vec2 v_uv;
flat in float v_part;
uniform sampler2D u_picture;
uniform vec4 u_color;
uniform vec2 u_finish;
uniform vec2 u_sides;
uniform vec2 u_crop;
out vec4 color;
void main() {
    vec3 base = u_color.rgb;
    bool printed = (v_part == 1.0 && u_sides.x > 0.0) || (v_part == 2.0 && u_sides.y > 0.0);
    if (printed) {
        vec4 picture = texture(u_picture, v_part == 1.0 ? (v_uv - 0.5) * u_crop + 0.5 : v_uv);
        base = mix(base, picture.rgb, picture.a);
    }
    vec3 n = normalize(v_normal);
    vec3 view = normalize(v_view);
    vec3 lamp = normalize(vec3(-0.25, 0.75, 0.75));
    float light = 0.42 + 0.82 * max(dot(n, lamp), 0.0) + 0.12 * max(dot(n, vec3(0.8, 0.0, 0.6)), 0.0);
    float shine = pow(max(dot(n, normalize(lamp + view)), 0.0), 42.0) * u_finish.x * 0.5;
    float rim = pow(1.0 - max(dot(n, view), 0.0), 3.0) * 0.22 * u_finish.x;
    vec3 lit = base * light + vec3(1.0, 0.95, 0.85) * (shine + rim);
    color = vec4(mix(lit, u_color.rgb, u_finish.y), 1.0);
}";

struct Uploaded {
    vao: glow::VertexArray,
    count: i32,
}

pub struct Renderer {
    gl: glow::Context,
    sprite_program: glow::Program,
    sprite_vao: glow::VertexArray,
    sprite_buffer: glow::Buffer,
    sprite_size: Option<glow::UniformLocation>,
    capacity: usize,
    model_program: glow::Program,
    model_uniforms: ModelUniforms,
    meshes: HashMap<Mesh, Uploaded>,
    glyphs: glow::Texture,
    art: glow::Texture,
    pictures: [glow::Texture; MODEL_TEXTURES],
}

struct ModelUniforms {
    model: Option<glow::UniformLocation>,
    projection: Option<glow::UniformLocation>,
    color: Option<glow::UniformLocation>,
    finish: Option<glow::UniformLocation>,
    sides: Option<glow::UniformLocation>,
    crop: Option<glow::UniformLocation>,
}

/// Views plain vertex data as bytes for upload.
fn bytes<T: Copy>(data: &[T]) -> &[u8] {
    // SAFETY: only used with `repr(C)` structs of f32 and with u16, which have no padding.
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), size_of_val(data)) }
}

/// # Safety
/// The context must be current on this thread.
unsafe fn program(
    gl: &glow::Context,
    vertex: &str,
    fragment: &str,
) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [(glow::VERTEX_SHADER, vertex), (glow::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if gl.get_program_link_status(program) {
            Ok(program)
        } else {
            Err(gl.get_program_info_log(program))
        }
    }
}

/// # Safety
/// The context must be current on this thread.
unsafe fn texture(
    gl: &glow::Context,
    size: Option<(u32, i32, u32)>,
) -> Result<glow::Texture, String> {
    unsafe {
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        if let Some((side, internal, format)) = size {
            let empty = glow::PixelUnpackData::Slice(None);
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                internal,
                side as i32,
                side as i32,
                0,
                format,
                glow::UNSIGNED_BYTE,
                empty,
            );
        } else {
            let grey = glow::PixelUnpackData::Slice(Some(&[128, 128, 128, 255]));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                1,
                1,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                grey,
            );
        }
        for (name, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        Ok(texture)
    }
}

impl Renderer {
    /// Prepares shaders, buffers and textures.
    ///
    /// # Safety
    /// The context must be current on this thread for as long as the renderer is used.
    pub unsafe fn new(gl: glow::Context) -> Result<Self, String> {
        unsafe {
            let sprite_program = program(&gl, SPRITE_VS, SPRITE_FS)?;
            let camera = format!("{:?}", cartigan_ui::paint::CAMERA);
            let model_program = program(&gl, &MODEL_VS.replace("CAMERA", &camera), MODEL_FS)?;
            gl.use_program(Some(sprite_program));
            for (unit, name) in ["u_glyphs", "u_art", "u_page"].iter().enumerate() {
                gl.uniform_1_i32(
                    gl.get_uniform_location(sprite_program, name).as_ref(),
                    unit as i32,
                );
            }
            let sprite_vao = gl.create_vertex_array()?;
            let sprite_buffer = gl.create_buffer()?;
            gl.bind_vertex_array(Some(sprite_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(sprite_buffer));
            for index in 0..6 {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_divisor(index, 1);
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let model = |name: &str| gl.get_uniform_location(model_program, name);
            let model_uniforms = ModelUniforms {
                model: model("u_model"),
                projection: model("u_projection"),
                color: model("u_color"),
                finish: model("u_finish"),
                sides: model("u_sides"),
                crop: model("u_crop"),
            };
            let glyphs = texture(&gl, Some((GLYPH_ATLAS, glow::R8 as i32, glow::RED)))?;
            let art = texture(&gl, Some((ART_ATLAS, glow::RGBA8 as i32, glow::RGBA)))?;
            let pictures = [
                texture(&gl, None)?,
                texture(&gl, None)?,
                texture(&gl, None)?,
                texture(&gl, None)?,
            ];
            Ok(Self {
                sprite_size: gl.get_uniform_location(sprite_program, "u_size"),
                sprite_program,
                sprite_vao,
                sprite_buffer,
                capacity: 0,
                model_program,
                model_uniforms,
                meshes: HashMap::new(),
                glyphs,
                art,
                pictures,
                gl,
            })
        }
    }

    pub fn context(&self) -> &glow::Context {
        &self.gl
    }

    fn upload(&self, upload: &Upload) {
        let gl = &self.gl;
        // SAFETY: the caller of `new` keeps the context current. Sizes match the pixel buffers.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            let part = |x: u32, y: u32, w: u32, h: u32, format: u32, pixels: &[u8]| {
                let data = glow::PixelUnpackData::Slice(Some(pixels));
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    x as i32,
                    y as i32,
                    w as i32,
                    h as i32,
                    format,
                    glow::UNSIGNED_BYTE,
                    data,
                );
            };
            match upload {
                Upload::Glyph { x, y, w, h, pixels } => {
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.glyphs));
                    part(*x, *y, *w, *h, glow::RED, pixels);
                }
                Upload::Art { x, y, image } => {
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.art));
                    part(*x, *y, image.width, image.height, glow::RGBA, &image.pixels);
                }
                Upload::Model { slot, image } => {
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.pictures[*slot]));
                    let data = glow::PixelUnpackData::Slice(Some(&image.pixels));
                    gl.tex_image_2d(
                        glow::TEXTURE_2D,
                        0,
                        glow::RGBA8 as i32,
                        image.width as i32,
                        image.height as i32,
                        0,
                        glow::RGBA,
                        glow::UNSIGNED_BYTE,
                        data,
                    );
                    gl.generate_mipmap(glow::TEXTURE_2D);
                    gl.tex_parameter_i32(
                        glow::TEXTURE_2D,
                        glow::TEXTURE_MIN_FILTER,
                        glow::LINEAR_MIPMAP_LINEAR as i32,
                    );
                }
            }
        }
    }

    fn sprites(&self, first: usize, count: usize, size: (f32, f32)) {
        if count == 0 {
            return;
        }
        let gl = &self.gl;
        // SAFETY: the buffer holds `first + count` sprites, uploaded in `draw`.
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(self.sprite_program));
            gl.uniform_2_f32(self.sprite_size.as_ref(), size.0, size.1);
            for (unit, texture) in
                [self.glyphs, self.art, self.pictures[PAGE_SLOT]].into_iter().enumerate()
            {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            }
            gl.bind_vertex_array(Some(self.sprite_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.sprite_buffer));
            // GLES 3.0 has no base instance, so the attributes point at the first sprite instead.
            let stride = size_of::<Sprite>();
            for index in 0..6u32 {
                let offset = first * stride + index as usize * 16;
                gl.vertex_attrib_pointer_f32(
                    index,
                    4,
                    glow::FLOAT,
                    false,
                    stride as i32,
                    offset as i32,
                );
            }
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, count as i32);
        }
    }

    fn mesh(&mut self, mesh: Mesh) -> Result<&Uploaded, String> {
        if !self.meshes.contains_key(&mesh) {
            let gl = &self.gl;
            let data = mesh::build(mesh);
            // SAFETY: offsets below match the fields of `Vertex`.
            let uploaded = unsafe {
                let vao = gl.create_vertex_array()?;
                gl.bind_vertex_array(Some(vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(gl.create_buffer()?));
                gl.buffer_data_u8_slice(
                    glow::ARRAY_BUFFER,
                    bytes(&data.vertices),
                    glow::STATIC_DRAW,
                );
                gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(gl.create_buffer()?));
                gl.buffer_data_u8_slice(
                    glow::ELEMENT_ARRAY_BUFFER,
                    bytes(&data.indices),
                    glow::STATIC_DRAW,
                );
                for (index, (size, offset)) in
                    [(3, 0), (3, 12), (2, 24), (1, 32)].into_iter().enumerate()
                {
                    gl.enable_vertex_attrib_array(index as u32);
                    let stride = size_of::<Vertex>() as i32;
                    gl.vertex_attrib_pointer_f32(
                        index as u32,
                        size,
                        glow::FLOAT,
                        false,
                        stride,
                        offset,
                    );
                }
                Uploaded { vao, count: data.indices.len() as i32 }
            };
            self.meshes.insert(mesh, uploaded);
        }
        Ok(&self.meshes[&mesh])
    }

    fn models(&mut self, painter: &Painter) -> Result<(), String> {
        if painter.models.is_empty() {
            return Ok(());
        }
        let aspect = painter.size.0 / painter.size.1;
        let projection = Mat4::perspective(cartigan_ui::paint::FOV, aspect, 0.5, 20.0);
        for model in &painter.models {
            let Uploaded { vao, count } = *self.mesh(model.mesh)?;
            let gl = &self.gl;
            // SAFETY: the vertex array was built with `count` indices.
            unsafe {
                gl.use_program(Some(self.model_program));
                gl.enable(glow::DEPTH_TEST);
                gl.enable(glow::CULL_FACE);
                gl.disable(glow::BLEND);
                gl.uniform_matrix_4_f32_slice(
                    self.model_uniforms.projection.as_ref(),
                    false,
                    &projection.0,
                );
                gl.uniform_matrix_4_f32_slice(
                    self.model_uniforms.model.as_ref(),
                    false,
                    &model.transform.0,
                );
                let [r, g, b, a] = model.color.0;
                gl.uniform_4_f32(self.model_uniforms.color.as_ref(), r, g, b, a);
                gl.uniform_2_f32(self.model_uniforms.finish.as_ref(), model.gloss, model.glow);
                let side = |slot: Option<usize>| if slot.is_some() { 1.0 } else { 0.0 };
                gl.uniform_2_f32(
                    self.model_uniforms.sides.as_ref(),
                    side(model.front),
                    side(model.back),
                );
                gl.uniform_2_f32(self.model_uniforms.crop.as_ref(), model.crop.0, model.crop.1);
                gl.active_texture(glow::TEXTURE0);
                let slot = model.front.or(model.back).unwrap_or(0);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.pictures[slot]));
                gl.bind_vertex_array(Some(vao));
                gl.draw_elements(glow::TRIANGLES, count, glow::UNSIGNED_SHORT, 0);
            }
        }
        Ok(())
    }

    /// Draws a finished painter into a part of the current framebuffer. `x` and `y` count from
    /// the lower left corner.
    pub fn draw(&mut self, painter: &Painter, x: i32, y: i32) -> Result<(), String> {
        for upload in &painter.uploads {
            self.upload(upload);
        }
        let (w, h) = painter.size;
        let gl = &self.gl;
        // SAFETY: plain state changes, and an upload no larger than the buffer.
        unsafe {
            gl.viewport(x, y, w as i32, h as i32);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(x, y, w as i32, h as i32);
            gl.depth_mask(true);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.sprite_buffer));
            let size = painter.sprites.len();
            self.capacity = self.capacity.max(size.next_power_of_two()).max(256);
            // Orphan the old storage so the driver never waits for the previous frame.
            let total = (self.capacity * size_of::<Sprite>()) as i32;
            gl.buffer_data_size(glow::ARRAY_BUFFER, total, glow::STREAM_DRAW);
            gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(&painter.sprites));
        }
        let split = painter.split.min(painter.sprites.len());
        self.sprites(0, split, painter.size);
        self.models(painter)?;
        self.sprites(split, painter.sprites.len() - split, painter.size);
        Ok(())
    }
}
