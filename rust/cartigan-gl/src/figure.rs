//! Draws the characters: their materials, their own light and the shadows that they throw on
//! themselves.

use std::mem::offset_of;
use std::sync::{Arc, Weak};

use cartigan_ui::avatar::grain::{self, LAYERS, SIDE};
use cartigan_ui::avatar::{BONES, Corner, Figure, LAMP, Model};
use cartigan_ui::paint::Frame;
use glow::HasContext;

use crate::{AGAIN, bytes, program};

/// Pixels along each side of the shadows.
const SHADOWS: i32 = 1024;
/// Shadows on a character that shows smaller than this would not be seen.
const LARGE: f32 = 200.0;
/// Texture units that nothing else uses.
const GRAIN_UNIT: u32 = 12;
const SHADOW_UNIT: u32 = 13;

const VERTEX: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec3 a_at;
layout(location=1) in vec4 a_normal;
layout(location=2) in vec4 a_color;
layout(location=3) in vec4 a_info;
layout(location=4) in vec2 a_grain;
uniform mat4 u_bones[BONES];
uniform mat4 u_view;
uniform mat4 u_lamp;
out vec3 v_at;
out vec3 v_normal;
out vec3 v_color;
out vec2 v_grain;
out vec3 v_shadow;
flat out float v_shine;
flat out int v_kind;
void main() {
    mat4 bone = u_bones[int(a_info.x + 0.5)];
    vec4 at = bone * vec4(a_at, 1.0);
    v_at = at.xyz;
    v_normal = mat3(bone) * a_normal.xyz;
    v_color = a_color.rgb;
    v_grain = a_grain;
    v_shine = a_info.y / 255.0;
    v_kind = int(a_info.z + 0.5);
    // From a little outside of the surface, so that it doesn't shade itself.
    vec3 n = v_normal * inversesqrt(max(dot(v_normal, v_normal), 1e-8));
    v_shadow = (u_lamp * vec4(at.xyz + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
    gl_Position = u_view * at;
}";

const FRAGMENT: &str = r"#version 300 es
precision highp float;
precision highp int;
in vec3 v_at;
in vec3 v_normal;
in vec3 v_color;
in vec2 v_grain;
in vec3 v_shadow;
flat in float v_shine;
flat in int v_kind;
// The lower end of the space, and how high it fades. Zero for not at all.
uniform vec2 u_fade;
// Middle and radius of the circle that it is cut to, or a radius of zero.
uniform vec3 u_round;
// 1 if there are shadows for this one.
uniform float u_shaded;
uniform mediump sampler2DArray u_grain;
uniform highp sampler2DShadow u_shadow;
out vec4 color;
const vec3 L = normalize(LAMP);
const vec3 V = vec3(0.0, 0.0, 1.0);
const int PAINT = 0, SKIN = 1, HAIR = 2, KNIT = 3, JERSEY = 4, RIB = 5, TWILL = 6, LEATHER = 7,
    SILK = 8, SMOOTH = 9, METAL = 10, WHITE = 11, IRIS = 12, PUPIL = 13, SPARK = 14;
// By material: its picture, how much it leans, how deep it is, and how much its color varies.
const vec4 GRAIN[15] = vec4[15](
    vec4(0.0, 0.0, 0.0, 0.0), vec4(0.0, 0.07, 0.02, 0.025), vec4(1.0, 0.55, 0.42, 0.55),
    vec4(2.0, 0.95, 0.42, 0.22), vec4(3.0, 0.42, 0.14, 0.05), vec4(3.0, 0.30, 0.14, 0.14),
    vec4(4.0, 0.85, 0.34, 0.11), vec4(5.0, 0.45, 0.22, 0.16), vec4(4.0, 0.12, 0.04, 0.10),
    vec4(0.0, 0.0, 0.0, 0.0), vec4(0.0, 0.03, 0.0, 0.05), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0));
// How rough it is, how much it reflects, and how much it shows the lamp and the window in it.
const vec3 GLOSS[15] = vec3[15](
    vec3(0.5, 0.03, 0.25), vec3(0.46, 0.030, 0.5), vec3(0.5, 0.03, 0.0), vec3(0.9, 0.02, 0.1),
    vec3(0.8, 0.02, 0.15), vec3(0.85, 0.02, 0.1), vec3(0.8, 0.02, 0.15), vec3(0.34, 0.045, 1.0),
    vec3(0.42, 0.06, 1.0), vec3(0.24, 0.045, 1.0), vec3(0.26, 0.75, 1.0), vec3(0.16, 0.035, 0.7),
    vec3(0.12, 0.035, 0.7), vec3(0.10, 0.04, 1.0), vec3(1.0, 0.0, 0.0));

// A wide window above on the left and a narrow one on the right, as a surface mirrors them.
float pane(vec2 p, vec2 size, float soft) {
    vec2 q = abs(p) - size;
    return smoothstep(soft, -soft, length(max(q, 0.0)) + min(max(q.x, q.y), 0.0));
}
float windows(vec3 d, float rough) {
    float soft = 0.05 + 0.9 * rough, seen = 0.0;
    float front = dot(d, L);
    if (front > 0.05) {
        vec3 x = normalize(vec3(L.z, 0.0, -L.x));
        vec2 p = vec2(dot(d, x), dot(d, cross(L, x))) / front;
        seen += pane(p, vec2(0.44, 0.30), soft) / (1.0 + 4.0 * rough);
    }
    front = dot(d, vec3(0.86, 0.18, 0.478));
    if (front > 0.05) {
        vec2 p = vec2(d.x * 0.478 - d.z * 0.86, d.y - 0.18) / front;
        seen += 0.45 * pane(p, vec2(0.05, 0.6), soft) / (1.0 + 3.0 * rough);
    }
    return seen;
}
float lit() {
    if (u_shaded < 0.5) return 1.0;
    // Softer than one step of the shadows.
    const vec2 around[5] =
        vec2[5](vec2(0.0), vec2(1.3, 0.5), vec2(-0.5, 1.3), vec2(-1.3, -0.5), vec2(0.5, -1.3));
    float sum = 0.0;
    for (int i = 0; i < 5; i++) {
        sum += texture(u_shadow, v_shadow + vec3(around[i] * STEP * 1.35, -0.0015));
    }
    vec2 edge = smoothstep(0.5, 0.46, abs(v_shadow.xy - 0.5));
    return mix(1.0, sum / 5.0, edge.x * edge.y);
}

void main() {
    vec3 n = normalize(v_normal);
    // What shows its inside is lit from there. At the very edge the normal can lean a bit too far.
    if (n.z < -0.3) n = -n;
    n = normalize(vec3(n.xy, max(n.z, 0.0)));
    vec4 own = GRAIN[v_kind];
    vec3 gloss = GLOSS[v_kind];
    vec4 grain = texture(u_grain, vec3(v_grain, own.x));
    // Which way the picture runs on the surface.
    vec3 px = dFdx(v_at), py = dFdy(v_at);
    vec2 gx = dFdx(v_grain), gy = dFdy(v_grain);
    vec3 a = cross(py, n), b = cross(n, px);
    vec3 across = a * gx.x + b * gy.x, along = a * gx.y + b * gy.y;
    float size = inversesqrt(max(max(dot(across, across), dot(along, along)), 1e-20));
    vec2 lean = (grain.xy * 2.0 - 1.0) * own.y * smoothstep(0.03, 0.3, n.z);
    vec3 bump = normalize(n + (across * lean.x + along * lean.y) * size);
    bump = normalize(vec3(bump.xy, max(bump.z, 0.02)));

    // From here on in light and not in color values.
    vec3 base = v_color * v_color;
    base *= (1.0 - own.z * (1.0 - grain.z)) * (1.0 + own.w * (grain.w * 2.0 - 1.0));
    float edge = 1.0 - n.z;
    if (v_kind == SPARK) {
        base = vec3(1.0);
    } else if (v_kind == WHITE) {
        // The lid shades the upper part, and it is round.
        float r = length(v_grain);
        base *= (1.0 - 0.24 * smoothstep(0.15, 0.95, v_grain.y)) * (1.0 - 0.14 * smoothstep(0.6, 1.0, r));
    } else if (v_kind == IRIS) {
        float r = length(v_grain), turn = atan(v_grain.y, v_grain.x) / 6.2831853;
        float threads = textureLod(u_grain, vec3(turn * 2.0, 0.13 * r, 1.0), 1.0).w;
        float rim = smoothstep(0.98, 0.78, r);
        // Light falls in from above and gathers below.
        float glow = smoothstep(0.35, -0.9, v_grain.y) * smoothstep(1.0, 0.5, r);
        base = base * (0.5 + 1.1 * threads) + (base * 1.5 + 0.03) * glow * (0.45 + 0.8 * threads);
        base *= mix(0.16, 1.0, rim) * (1.0 - 0.45 * smoothstep(0.1, 0.9, v_grain.y));
    }

    float shadow = lit();
    float facing = dot(bump, L);
    vec3 wrap = v_kind == SKIN ? vec3(0.52, 0.34, 0.27)
        : v_kind == HAIR ? vec3(0.35) : v_kind >= KNIT && v_kind <= TWILL ? vec3(0.26) : vec3(0.2);
    vec3 direct = clamp((facing + wrap) / (1.0 + wrap), 0.0, 1.0);
    // Light goes a little way through skin, so the edge of a shadow on it is red.
    direct *= v_kind == SKIN ? pow(vec3(0.25 + 0.75 * shadow), vec3(0.7, 1.0, 1.08)) : vec3(shadow);
    float up = 0.5 + 0.5 * bump.y;
    vec3 sky = mix(vec3(0.40, 0.36, 0.36), vec3(0.50, 0.53, 0.59), up);
    vec3 light = sky + 0.74 * vec3(1.06, 1.0, 0.93) * direct;
    light += vec3(0.10, 0.11, 0.13) * max(dot(bump, vec3(0.86, 0.12, 0.49)), 0.0);
    vec3 c = v_kind == SPARK ? base : base * light;

    if (v_kind == HAIR) {
        // Light runs along the strands in two bands: a clear one, and a wide one in their color.
        vec3 t = normalize(along * size + n * 1e-4);
        float shift = grain.w - 0.5;
        vec3 h = normalize(L + V);
        float one = dot(normalize(t + n * (0.10 + 0.5 * shift)), h);
        float two = dot(normalize(t - n * (0.16 - 0.6 * shift)), h);
        float front = smoothstep(-0.05, 0.5, dot(n, L)) * mix(0.08, 1.0, shadow) * grain.z;
        c += v_shine * front * (0.42 * pow(max(1.0 - one * one, 0.0), 42.0)
            + 1.5 * (base + 0.02) * pow(max(1.0 - two * two, 0.0), 11.0));
        c += (base * 0.9 + 0.012) * pow(edge, 3.0) * up;
    } else if (v_kind != SPARK) {
        float rough = gloss.x;
        vec3 h = normalize(L + V);
        float wide = rough * rough;
        float nh = max(dot(bump, h), 0.0);
        float d = nh * nh * (wide * wide - 1.0) + 1.0;
        float spot = wide * wide / (12.0 * d * d) * smoothstep(0.0, 0.25, facing) * shadow;
        float fresnel = gloss.y + (1.0 - gloss.y) * 0.65 * pow(1.0 - max(bump.z, 0.0), 5.0);
        vec3 mirror = reflect(-V, bump);
        float seen = windows(mirror, rough) * mix(0.35, 1.0, shadow);
        if (v_kind == METAL) {
            float room = 0.28 + 0.5 * smoothstep(-0.5, 0.9, mirror.y);
            c = base * (room + 2.1 * seen + 1.2 * spot) + 0.25 * seen;
        } else {
            c += gloss.y * 14.0 * spot * min(v_shine * 4.0, 1.4);
            c += gloss.z * fresnel * (0.4 * up + 5.0 * seen) * min(0.4 + v_shine, 1.0);
        }
        if (v_kind >= KNIT && v_kind <= TWILL) {
            // Fuzz catches the light at the edges.
            c += (base * 0.8 + 0.025) * pow(edge, 2.4) * (0.35 + 0.65 * up) * (0.5 + 0.8 * grain.w);
        } else if (v_kind == SKIN) {
            c += vec3(0.20, 0.13, 0.11) * pow(edge, 3.0) * (0.25 + 0.75 * up);
        }
    }
    // Bright places end softly.
    c = min(c, mix(c, 1.0 - 0.18 * exp(-(c - 0.82) / 0.18), step(0.82, c)));
    c = sqrt(clamp(c, 0.0, 1.0));
    float alpha = u_fade.y > 0.0 ? smoothstep(0.0, 1.0, (gl_FragCoord.y - u_fade.x) / u_fade.y) : 1.0;
    if (u_round.z > 0.0) {
        alpha *= clamp(u_round.z - length(gl_FragCoord.xy - u_round.xy) + 0.5, 0.0, 1.0);
    }
    color = vec4(c * alpha, alpha);
}";

const SHADOW_VERTEX: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec3 a_at;
layout(location=3) in vec4 a_info;
uniform mat4 u_bones[BONES];
uniform mat4 u_lamp;
void main() {
    int kind = int(a_info.z + 0.5);
    gl_Position = u_lamp * u_bones[int(a_info.x + 0.5)] * vec4(a_at, 1.0);
    // What is painted on the face throws no shadow on it.
    if (kind == 0 || kind > 10) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
}";

const SHADOW_FRAGMENT: &str = r"#version 300 es
precision mediump float;
void main() {}";

/// A character's mesh, for as long as somebody still shows it.
struct Shape {
    /// Frames that showed it.
    frames: u32,
    of: Weak<Model>,
    vao: glow::VertexArray,
    points: glow::Buffer,
    triangles: glow::Buffer,
    count: i32,
}

struct Shadows {
    program: glow::Program,
    bones: Option<glow::UniformLocation>,
    lamp: Option<glow::UniformLocation>,
    canvas: glow::Framebuffer,
    texture: glow::Texture,
}

pub struct Figures {
    program: glow::Program,
    bones: Option<glow::UniformLocation>,
    view: Option<glow::UniformLocation>,
    lamp: Option<glow::UniformLocation>,
    fade: Option<glow::UniformLocation>,
    round: Option<glow::UniformLocation>,
    shaded: Option<glow::UniformLocation>,
    grain: glow::Texture,
    /// Frames that showed a character, for [`AGAIN`].
    frames: u32,
    /// Without them the characters are only a bit flatter.
    shadows: Option<Shadows>,
    /// Which character of the page the shadows belong to.
    shaded_one: Option<usize>,
    shapes: Vec<Shape>,
    /// The last frame showed one that is still to be sent again.
    pub fresh: bool,
}

/// Sends a character's mesh to the bound buffers.
fn fill(gl: &glow::Context, model: &Model) {
    // SAFETY: the caller bound the buffers of this model.
    unsafe {
        let (points, triangles) = (bytes(&model.points), bytes(&model.triangles));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, points, glow::STATIC_DRAW);
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, triangles, glow::STATIC_DRAW);
    }
}

/// Uploads a character.
///
/// # Safety
/// The context must be current on this thread.
unsafe fn shape(gl: &glow::Context, model: &Arc<Model>) -> Result<Shape, String> {
    unsafe {
        let vao = gl.create_vertex_array()?;
        let (points, triangles) = (gl.create_buffer()?, gl.create_buffer()?);
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(points));
        let fields = [
            (3, glow::FLOAT, false, offset_of!(Corner, at)),
            (4, glow::SHORT, true, offset_of!(Corner, normal)),
            (4, glow::UNSIGNED_BYTE, true, offset_of!(Corner, color)),
            (4, glow::UNSIGNED_BYTE, false, offset_of!(Corner, info)),
            (2, glow::FLOAT, false, offset_of!(Corner, grain)),
        ];
        for (index, (size, kind, share, offset)) in fields.into_iter().enumerate() {
            let (index, stride) = (index as u32, size_of::<Corner>() as i32);
            gl.enable_vertex_attrib_array(index);
            gl.vertex_attrib_pointer_f32(index, size, kind, share, stride, offset as i32);
        }
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(triangles));
        fill(gl, model);
        let count = model.triangles.len() as i32;
        Ok(Shape { frames: 0, of: Arc::downgrade(model), vao, points, triangles, count })
    }
}

impl Shadows {
    /// # Safety
    /// The context must be current on this thread.
    unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            let vertex = SHADOW_VERTEX.replace("BONES", &BONES.to_string());
            let program = program(gl, &vertex, SHADOW_FRAGMENT)?;
            let texture = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + SHADOW_UNIT);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::DEPTH_COMPONENT16, SHADOWS, SHADOWS);
            for (name, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE),
                (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
            }
            gl.active_texture(glow::TEXTURE0);
            let canvas = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(canvas));
            let (at, to) = (glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D);
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, at, to, Some(texture), 0);
            gl.draw_buffers(&[glow::NONE]);
            let whole = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if whole != glow::FRAMEBUFFER_COMPLETE {
                gl.delete_framebuffer(canvas);
                gl.delete_texture(texture);
                return Err(format!("No shadows: {whole:#x}"));
            }
            Ok(Self {
                bones: gl.get_uniform_location(program, "u_bones"),
                lamp: gl.get_uniform_location(program, "u_lamp"),
                program,
                canvas,
                texture,
            })
        }
    }
}

impl Figures {
    /// # Safety
    /// The context must be current on this thread for as long as this is used.
    pub unsafe fn new(gl: &glow::Context, sharp: f32) -> Result<Self, String> {
        unsafe {
            // It takes a while, and this has other things to do until a character shows.
            #[cfg(not(target_arch = "wasm32"))]
            drop(std::thread::Builder::new().spawn(grain::pictures));
            let vertex = VERTEX.replace("BONES", &BONES.to_string());
            let [x, y, z] = LAMP;
            let fragment = FRAGMENT
                .replace("normalize(LAMP)", &format!("normalize(vec3({x:?}, {y:?}, {z:?}))"))
                .replace("STEP", &format!("{:?}", 1.0 / SHADOWS as f32));
            let program = program(gl, &vertex, &fragment)?;
            gl.use_program(Some(program));
            for (name, unit) in [("u_grain", GRAIN_UNIT), ("u_shadow", SHADOW_UNIT)] {
                let place = gl.get_uniform_location(program, name);
                gl.uniform_1_i32(place.as_ref(), unit as i32);
            }
            let grain = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + GRAIN_UNIT);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(grain));
            let (side, layers) = (SIDE as i32, LAYERS as i32);
            let steps = SIDE.ilog2() as i32 + 1;
            gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, steps, glow::RGBA8, side, side, layers);
            for (name, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::REPEAT),
                (glow::TEXTURE_WRAP_T, glow::REPEAT),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, name, value as i32);
            }
            if sharp > 1.0 {
                let most = sharp.min(4.0);
                gl.tex_parameter_f32(glow::TEXTURE_2D_ARRAY, crate::ANISOTROPY, most);
            }
            gl.active_texture(glow::TEXTURE0);
            Ok(Self {
                bones: gl.get_uniform_location(program, "u_bones"),
                view: gl.get_uniform_location(program, "u_view"),
                lamp: gl.get_uniform_location(program, "u_lamp"),
                fade: gl.get_uniform_location(program, "u_fade"),
                round: gl.get_uniform_location(program, "u_round"),
                shaded: gl.get_uniform_location(program, "u_shaded"),
                program,
                grain,
                frames: 0,
                shadows: Shadows::new(gl).ok(),
                shaded_one: None,
                shapes: Vec::new(),
                fresh: false,
            })
        }
    }

    /// Sends the pictures of the materials when a character first shows, and as often again as
    /// everything else.
    fn weave(&mut self, gl: &glow::Context) {
        if self.frames == 0 || AGAIN.contains(&self.frames) {
            // SAFETY: the pictures have the size of the texture.
            unsafe {
                gl.active_texture(glow::TEXTURE0 + GRAIN_UNIT);
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.grain));
                gl.tex_sub_image_3d(
                    glow::TEXTURE_2D_ARRAY,
                    0,
                    0,
                    0,
                    0,
                    SIDE as i32,
                    SIDE as i32,
                    LAYERS as i32,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(Some(grain::pictures())),
                );
                gl.generate_mipmap(glow::TEXTURE_2D_ARRAY);
                gl.active_texture(glow::TEXTURE0);
            }
        }
        self.frames = self.frames.saturating_add(1);
    }

    /// The mesh of a character on the graphics chip.
    fn known(&mut self, gl: &glow::Context, model: &Arc<Model>) -> Result<usize, String> {
        let of = Arc::as_ptr(model);
        if let Some(index) = self.shapes.iter().position(|shape| shape.of.as_ptr() == of) {
            return Ok(index);
        }
        // SAFETY: the caller of `new` keeps the context current.
        self.shapes.push(unsafe { shape(gl, model)? });
        Ok(self.shapes.len() - 1)
    }

    /// Draws the shadows of the largest character. It leaves another framebuffer behind, so it has
    /// to come before the page.
    pub fn shade(&mut self, gl: &glow::Context, frame: &Frame) -> Result<(), String> {
        self.shaded_one = None;
        let size = |figure: &Figure| figure.area.h;
        let all = frame.figures.iter().enumerate().filter(|(_, figure)| size(figure) >= LARGE);
        let Some((index, figure)) = all.max_by(|a, b| size(a.1).total_cmp(&size(b.1))) else {
            return Ok(());
        };
        if self.shadows.is_none() {
            return Ok(());
        }
        let shape = self.known(gl, &figure.model)?;
        let (Some(shadows), shape) = (&self.shadows, &self.shapes[shape]) else { return Ok(()) };
        // SAFETY: every index is within its mesh, and the count is the length of what was uploaded.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(shadows.canvas));
            gl.disable(glow::SCISSOR_TEST);
            gl.viewport(0, 0, SHADOWS, SHADOWS);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(1.5, 2.0);
            gl.use_program(Some(shadows.program));
            let bones: [[f32; 16]; BONES] = figure.bones.map(|bone| bone.0);
            let place = shadows.bones.as_ref();
            gl.uniform_matrix_4_f32_slice(place, false, bones.as_flattened());
            gl.uniform_matrix_4_f32_slice(shadows.lamp.as_ref(), false, &figure.lamp.0);
            gl.bind_vertex_array(Some(shape.vao));
            gl.draw_elements(glow::TRIANGLES, shape.count, glow::UNSIGNED_INT, 0);
            gl.bind_vertex_array(None);
            gl.disable(glow::POLYGON_OFFSET_FILL);
        }
        self.shaded_one = Some(index);
        Ok(())
    }

    /// Draws the characters, each into its own part of the screen.
    pub fn draw(
        &mut self,
        gl: &glow::Context,
        painter: &Frame,
        (x, y): (i32, i32),
    ) -> Result<(), String> {
        // SAFETY: the attributes match the fields of `Corner`, every index is within its mesh, and
        // the counts are the lengths of what was uploaded.
        unsafe {
            // Up to two frames can still need one.
            self.shapes.retain(|shape| {
                let used = shape.of.strong_count() > 0;
                if !used {
                    gl.delete_vertex_array(shape.vao);
                    gl.delete_buffer(shape.points);
                    gl.delete_buffer(shape.triangles);
                }
                used
            });
            if painter.figures.is_empty() {
                return Ok(());
            }
            self.weave(gl);
            gl.active_texture(glow::TEXTURE0 + GRAIN_UNIT);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.grain));
            gl.active_texture(glow::TEXTURE0 + SHADOW_UNIT);
            gl.bind_texture(glow::TEXTURE_2D, self.shadows.as_ref().map(|shadows| shadows.texture));
            gl.active_texture(glow::TEXTURE0);
            gl.use_program(Some(self.program));
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.fresh = self.frames <= AGAIN[1];
            for (index, figure) in painter.figures.iter().enumerate() {
                let known = self.known(gl, &figure.model)?;
                let shape = &mut self.shapes[known];
                if AGAIN.contains(&shape.frames) {
                    gl.bind_vertex_array(Some(shape.vao));
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(shape.points));
                    fill(gl, &figure.model);
                }
                self.fresh |= shape.frames <= AGAIN[1];
                shape.frames = shape.frames.saturating_add(1);
                let area = figure.area;
                let bottom = painter.size.1 - area.y - area.h;
                let place = [x + area.x as i32, y + bottom as i32, area.w as i32, area.h as i32];
                let [left, low, wide, high] = place;
                gl.viewport(left, low, wide, high);
                // Not beyond this half of the framebuffer.
                let (right, top) = (x + painter.size.0 as i32, y + painter.size.1 as i32);
                let (from, floor) = (left.max(x), low.max(y));
                let (w, h) = ((left + wide).min(right) - from, (low + high).min(top) - floor);
                if w <= 0 || h <= 0 {
                    continue;
                }
                gl.scissor(from, floor, w, h);
                gl.clear(glow::DEPTH_BUFFER_BIT);
                let bones: [[f32; 16]; BONES] = figure.bones.map(|bone| bone.0);
                gl.uniform_matrix_4_f32_slice(self.bones.as_ref(), false, bones.as_flattened());
                gl.uniform_matrix_4_f32_slice(self.view.as_ref(), false, &figure.view.0);
                gl.uniform_matrix_4_f32_slice(self.lamp.as_ref(), false, &figure.lamp.0);
                let shaded = self.shaded_one == Some(index);
                gl.uniform_1_f32(self.shaded.as_ref(), f32::from(u8::from(shaded)));
                gl.uniform_2_f32(self.fade.as_ref(), low as f32, figure.fade);
                let half = if figure.round { wide.min(high) as f32 / 2.0 } else { 0.0 };
                let middle = (left as f32 + wide as f32 / 2.0, low as f32 + high as f32 / 2.0);
                gl.uniform_3_f32(self.round.as_ref(), middle.0, middle.1, half);
                gl.bind_vertex_array(Some(shape.vao));
                if figure.fade > 0.0 {
                    // Only the closest surface may fade, or what is inside would show through.
                    gl.color_mask(false, false, false, false);
                    gl.draw_elements(glow::TRIANGLES, shape.count, glow::UNSIGNED_INT, 0);
                    gl.color_mask(true, true, true, true);
                }
                gl.draw_elements(glow::TRIANGLES, shape.count, glow::UNSIGNED_INT, 0);
            }
            gl.bind_vertex_array(None);
            gl.viewport(x, y, painter.size.0 as i32, painter.size.1 as i32);
            gl.scissor(x, y, painter.size.0 as i32, painter.size.1 as i32);
        }
        Ok(())
    }
}
