//! OpenGL ES 3 and WebGL 2 renderer. Each screen has its own renderer and context.
//!
//! A frame is a few draw calls: the wallpaper, what is behind the objects, every plane of
//! every object, what is in front of them, and one more for every character.

mod passage;
mod scene;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Weak};

use cartigan_ui::Painter;
use cartigan_ui::avatar::{BONES, Model, Point};
use cartigan_ui::paint::{
    ART_ATLAS, CORE, FACE, Frame, GLYPH_ATLAS, LAYER_ART, LAYER_FILL, LAYER_GLYPHS, LAYER_PICTURE,
    PAGE_SLOT, PICTURES, PUFF, Quad, Sprite, Upload, WALL,
};
use cartigan_ui::passage::Passage;
use cartigan_ui::scene::{Scene, Wallpaper as Live};
use cartigan_ui::skin::{self, PAGE_WIDTH, Page};
use cartigan_ui::theme::ThemeName;
use cartigan_ui::wave::{self, GROUPS, Vertex};
use glow::HasContext;

use crate::passage::Pages;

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
    v_shape = vec3(a_shape.w == 6.0 ? a_shape.x : min(a_shape.x, min(a_rect.z, a_rect.w)), a_shape.yw);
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
uniform sampler2D u_skin;
out vec4 color;
void main() {
    if (v_shape.z >= 5.0) {
        highp vec2 size = vec2(textureSize(u_skin, 0));
        vec4 c = texture(u_skin, v_uv / size);
        if (v_shape.z == 6.0) {
            // The light of the part, and as much of its color as shows.
            float outline = texture(u_skin, (v_uv + vec2(0.0, v_shape.x)) / size).a;
            c = vec4(c.rgb + v_color.rgb * c.a, outline);
        } else {
            c = v_shape.z == 7.0 ? vec4(v_color.rgb * c.a, c.a) : vec4(c.rgb * v_color.rgb, c.a);
        }
        color = c * v_color.a;
        return;
    }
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

const PLANE_VS: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec4 a_corner0;
layout(location=1) in vec4 a_corner1;
layout(location=2) in vec4 a_corner2;
layout(location=3) in vec4 a_corner3;
layout(location=4) in vec4 a_uv;
layout(location=5) in vec4 a_tint;
layout(location=6) in vec4 a_to;
layout(location=7) in vec4 a_info;
layout(location=8) in vec4 a_size;
// Edges cross pixels whose middle is outside of the plane, so stay inside for the picture.
centroid out vec2 v_uv;
centroid out float v_across;
out vec2 v_smooth;
out vec2 v_local;
flat out vec4 v_tint;
flat out vec4 v_to;
flat out vec4 v_info;
flat out vec2 v_half;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_uv = mix(a_uv.xy, a_uv.zw, corner);
    // A round face gets narrower toward its corners.
    if (a_info.z == FACE) v_uv.x += (1.0 - 2.0 * corner.x) * mix(a_size.z, a_size.w, corner.y);
    v_smooth = v_uv;
    v_across = a_info.z == WALL ? mix(a_size.z, a_size.w, corner.x) : corner.x;
    v_half = a_size.xy * 0.5;
    v_local = (corner * 2.0 - 1.0) * v_half;
    if (a_info.z == PUFF) {
        // Which way it faces here, and how far down that is.
        vec2 above = corner.x == 0.0 ? a_uv.xy : a_uv.zw;
        vec2 below = corner.x == 0.0 ? a_size.xy : a_size.zw;
        v_local = corner.y == 0.0 ? above : below;
        v_across = corner.y == 0.0 ? (corner.x == 0.0 ? a_to.x : a_to.y)
                                   : (corner.x == 0.0 ? a_to.z : a_to.w);
    }
    v_tint = a_tint;
    v_to = a_to;
    v_info = a_info;
    vec4 top = corner.x == 0.0 ? a_corner0 : a_corner1;
    vec4 bottom = corner.x == 0.0 ? a_corner2 : a_corner3;
    gl_Position = corner.y == 0.0 ? top : bottom;
}";

/// `SAMPLERS` and `SAMPLE` are filled in with one case per texture.
const PLANE_FS: &str = r"#version 300 es
precision mediump float;
centroid in highp vec2 v_uv;
centroid in highp float v_across;
in highp vec2 v_smooth;
in highp vec2 v_local;
flat in highp vec4 v_tint;
flat in highp vec4 v_to;
flat in highp vec4 v_info;
flat in highp vec2 v_half;
SAMPLERS
out vec4 color;
highp vec2 dx, dy;
vec4 look(int layer, highp vec2 uv) {
    SAMPLE
    return vec4(0.0);
}
void main() {
    int layer = int(v_info.x + 0.5);
    dx = dFdx(v_smooth);
    dy = dFdy(v_smooth);
    highp float soft = max(fwidth(v_local.x) + fwidth(v_local.y), 0.0001) * 0.5;
    vec4 c;
    float outline = 1.0;
    if (v_info.z == PUFF) {
        // Soft plastic: light from above and left, a little more on top, and a clear gleam.
        highp vec3 n = vec3(v_local, sqrt(max(0.0, 1.0 - dot(v_local, v_local))));
        const highp vec3 LIGHT = vec3(-0.36, -0.66, 0.66);
        const highp vec3 HALF = vec3(-0.198, -0.362, 0.911);
        highp float lit = dot(n, LIGHT);
        vec3 base = v_tint.rgb * mix(0.52, 1.08, smoothstep(-0.55, 0.95, lit));
        base = mix(base * mix(1.0, 0.9, v_across), vec3(1.0), 0.2 * (1.0 - v_across) * n.z);
        highp float gleam = pow(max(dot(n, HALF), 0.0), 46.0);
        highp float rim = pow(1.0 - n.z, 3.0) * smoothstep(-0.2, 0.7, lit);
        c = vec4(mix(base, vec3(1.0), v_info.y * clamp(0.5 * gleam + 0.3 * rim, 0.0, 0.8)), 1.0);
    } else if (layer == FILL) {
        c = mix(v_tint, v_to, v_across);
        c.rgb *= c.a;
    } else if (layer == GLYPHS) {
        c = vec4(v_tint.rgb, 1.0) * look(layer, v_uv).r;
    } else {
        highp vec2 uv = v_uv;
        highp float down = v_info.y > 0.0 ? v_info.y : 0.0;
        if (v_info.z < 0.0) {
            // Seen from the side, many pixels of the picture fall together in one on the screen.
            // Their average keeps thin lines from breaking up.
            highp vec2 along = dot(dx, dx) > dot(dy, dy) ? dx : dy;
            uv = clamp(uv, v_to.xy, v_to.zw);
            c = look(layer, uv);
            outline = down > 0.0 ? look(layer, uv + vec2(0.0, down)).a : 1.0;
            highp float far = dot(along, along);
            if (far > 2.0 && far < 1.0e6) {
                for (int i = 0; i < 8; i++) {
                    highp vec2 at = clamp(uv + along * (float(i) - 3.5) / 8.0, v_to.xy, v_to.zw);
                    c += look(layer, at);
                    if (down > 0.0) outline += look(layer, at + vec2(0.0, down)).a;
                }
                c /= 9.0;
                outline /= 9.0;
            }
        } else {
            c = look(layer, uv);
            if (down > 0.0) outline = look(layer, uv + vec2(0.0, down)).a;
        }
        if (down > 0.0) {
            c = vec4(c.rgb + v_tint.rgb * c.a, outline);
        } else if (v_info.y < 0.0) {
            c = vec4(v_tint.rgb * c.a, c.a);
        } else {
            c.rgb *= layer >= ART ? v_tint.rgb * c.a : v_tint.rgb;
        }
        if (v_info.z < 0.0) {
            // Solid parts end where their shape does, and the inside of a shell a little earlier.
            if (v_info.z == CORE && c.a < 0.95) discard;
            c.a = 1.0;
            if (v_info.z == WALL) {
                vec3 light = v_across > 0.0 ? vec3(1.0) : vec3(2.0, 20.0, 47.0) / 255.0;
                c.rgb = mix(c.rgb, light, min(abs(v_across), 0.4));
            }
        }
    }
    if (v_info.z > 0.0) {
        highp vec2 q = abs(v_local) - v_half + v_info.z;
        highp float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - v_info.z;
        c *= clamp(0.5 - d / soft, 0.0, 1.0);
    }
    c *= v_info.w;
    // What can't be seen must not hide the planes behind it.
    if (c.a < 0.012) discard;
    color = c;
}";

const WAVE_VS: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec2 a_at;
layout(location=1) in vec2 a_place;
layout(location=2) in vec3 a_kind;
uniform vec3 u_groups[GROUPS];
uniform vec2 u_size;
out vec2 v_place;
flat out vec2 v_kind;
void main() {
    vec3 group = u_groups[int(a_kind.z + 0.5)];
    v_place = a_place;
    v_kind = vec2(a_kind.x, a_kind.y * group.z);
    gl_Position = vec4((a_at + group.xy) / u_size * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
}";

const WAVE_FS: &str = r"#version 300 es
precision highp float;
in vec2 v_place;
flat in vec2 v_kind;
// Sky, base, deep, crest, glint, accent.
uniform vec3 u_colors[6];
out vec4 color;
vec3 ramp(vec3 a, vec3 b, float from, float to, float t) {
    return mix(a, b, clamp((t - from) / (to - from), 0.0, 1.0));
}
void main() {
    float t = v_place.x, a = v_kind.y;
    vec3 c;
    if (v_kind.x < 0.5) {
        c = mix(u_colors[0], u_colors[1], clamp(t, 0.0, 1.0));
    } else if (v_kind.x < 1.5) {
        c = t < 0.34 ? ramp(u_colors[3], u_colors[2], 0.0, 0.34, t)
                     : ramp(u_colors[2], u_colors[1], 0.34, 0.9, t);
        a *= mix(1.0, 0.1, clamp((t - 0.34) / 0.56, 0.0, 1.0));
    } else if (v_kind.x < 2.5) {
        c = t < 0.35 ? ramp(u_colors[5], u_colors[4], 0.0, 0.35, t)
          : t < 0.65 ? ramp(u_colors[4], u_colors[3], 0.35, 0.65, t)
                     : ramp(u_colors[3], u_colors[4], 0.65, 0.92, t);
        a *= clamp((1.0 - abs(v_place.y)) / max(fwidth(v_place.y), 0.0001) + 0.5, 0.0, 1.0);
    } else {
        float d = length(v_place);
        float edge = max(fwidth(d), 0.0001);
        float inside = clamp((1.0 - d) / edge + 0.5, 0.0, 1.0);
        if (v_kind.x < 3.5) {
            c = mix(u_colors[4], u_colors[3], min(d, 1.0));
            a *= 0.55 * (1.0 - min(d, 1.0));
        } else if (v_kind.x < 4.5) {
            float s = length(v_place * 0.5 + 0.5 - vec2(0.3, 0.24)) / 0.86;
            vec4 body = s < 0.5 ? vec4(1.0, 1.0, 1.0, mix(1.0, 0.1, s * 2.0))
                                : vec4(mix(vec3(1.0), u_colors[3], min(s, 1.0) * 2.0 - 1.0),
                                       mix(0.1, 0.56, min(s, 1.0) * 2.0 - 1.0));
            float rim = clamp((d - 0.88) / edge + 0.5, 0.0, 1.0);
            c = mix(body.rgb, u_colors[4], rim);
            a *= mix(body.a, 1.0, rim) * inside;
        } else {
            c = u_colors[4];
            a *= inside;
        }
    }
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4(c * a + noise / 255.0 * a, a);
}";

const FIGURE_VS: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec3 a_at;
layout(location=1) in vec3 a_normal;
layout(location=2) in vec3 a_color;
layout(location=3) in vec2 a_info;
uniform mat4 u_bones[BONES];
uniform mat4 u_view;
out vec3 v_normal;
out vec3 v_color;
out float v_shine;
void main() {
    mat4 bone = u_bones[int(a_info.x + 0.5)];
    v_normal = mat3(bone) * a_normal;
    v_color = a_color;
    v_shine = a_info.y;
    gl_Position = u_view * bone * vec4(a_at, 1.0);
}";

const FIGURE_FS: &str = r"#version 300 es
precision highp float;
in vec3 v_normal;
in vec3 v_color;
in float v_shine;
// The lower end of the space, and how high it fades. Zero for not at all.
uniform vec2 u_fade;
// Middle and radius of the circle that it is cut to, or a radius of zero.
uniform vec3 u_round;
out vec4 color;
void main() {
    vec3 n = normalize(v_normal);
    // Every surface shows its outside, whichever way it was made.
    if (n.z < 0.0) n = -n;
    float lit = dot(n, normalize(vec3(-0.34, 0.62, 0.71))) * 0.5 + 0.5;
    float shade = smoothstep(0.12, 0.92, lit);
    // Shade is a little cooler and richer than the color itself.
    vec3 dark = v_color * mix(vec3(0.6, 0.62, 0.74), v_color, 0.2);
    vec3 c = mix(dark, v_color * 1.03, shade);
    c += 0.1 * pow(max(1.0 - n.z, 0.0), 3.0) * smoothstep(-0.2, 0.6, n.y);
    float gleam = max(dot(n, normalize(vec3(-0.18, 0.36, 0.92))), 0.0);
    c += v_shine * 0.42 * pow(gleam, 46.0);
    float a = u_fade.y > 0.0 ? smoothstep(0.0, 1.0, (gl_FragCoord.y - u_fade.x) / u_fade.y) : 1.0;
    if (u_round.z > 0.0) {
        a *= clamp(u_round.z - length(gl_FragCoord.xy - u_round.xy) + 0.5, 0.0, 1.0);
    }
    color = vec4(min(c, vec3(1.0)) * a, a);
}";

/// A character's mesh, for as long as somebody still shows it.
struct Shape {
    of: Weak<Model>,
    vao: glow::VertexArray,
    points: glow::Buffer,
    triangles: glow::Buffer,
    count: i32,
}

struct Wallpaper {
    of: (ThemeName, bool),
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
}

/// The shader of a live wallpaper.
struct SceneShader {
    program: glow::Program,
    view: Option<glow::UniformLocation>,
    colors: Option<glow::UniformLocation>,
}

pub struct Renderer {
    gl: glow::Context,
    /// Made when a wallpaper first shows.
    scenes: HashMap<Live, SceneShader>,
    passage_program: glow::Program,
    passage_poses: [Option<glow::UniformLocation>; 2],
    /// Made for the first passage, and again when the screen changes its size.
    pages: Option<Pages>,
    /// The passage in the last frame.
    passing: Option<Passage>,
    sprite_program: glow::Program,
    /// For shaders that make their own corners.
    empty_vao: glow::VertexArray,
    sprite_vao: glow::VertexArray,
    sprite_buffer: glow::Buffer,
    sprite_size: Option<glow::UniformLocation>,
    capacity: usize,
    plane_program: glow::Program,
    plane_vao: glow::VertexArray,
    plane_buffer: glow::Buffer,
    wave_program: glow::Program,
    wave_groups: Option<glow::UniformLocation>,
    wave_size: Option<glow::UniformLocation>,
    wave_colors: Option<glow::UniformLocation>,
    wallpaper: Option<Wallpaper>,
    figure_program: glow::Program,
    figure_bones: Option<glow::UniformLocation>,
    figure_view: Option<glow::UniformLocation>,
    figure_fade: Option<glow::UniformLocation>,
    figure_round: Option<glow::UniformLocation>,
    shapes: Vec<Shape>,
    /// Skin pages, glyphs, small pictures and large pictures, in the order of the layers.
    layers: Vec<glow::Texture>,
}

/// Views plain vertex data as bytes for upload.
fn bytes<T: Copy>(data: &[T]) -> &[u8] {
    // SAFETY: only used with numbers and `repr(C)` structs of f32, which have no padding.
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
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&model.points), glow::STATIC_DRAW);
        for (index, (size, offset)) in [(3, 0), (3, 12), (3, 24), (2, 36)].into_iter().enumerate() {
            let (index, stride) = (index as u32, size_of::<Point>() as i32);
            gl.enable_vertex_attrib_array(index);
            gl.vertex_attrib_pointer_f32(index, size, glow::FLOAT, false, stride, offset);
        }
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(triangles));
        let indices = bytes(&model.triangles);
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, indices, glow::STATIC_DRAW);
        let count = model.triangles.len() as i32;
        Ok(Shape { of: Arc::downgrade(model), vao, points, triangles, count })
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
            let names = (0..LAYER_FILL).map(|i| format!("uniform sampler2D u_layer{i};"));
            let looks = (0..LAYER_FILL).map(|i| {
                if i < LAYER_GLYPHS {
                    // The pages have one size only. Seen from the side, dx and dy can be endless.
                    format!(
                        "if (layer == {i}) return textureLod(u_layer{i}, uv / vec2(textureSize(u_layer{i}, 0)), 0.0);"
                    )
                } else {
                    format!("if (layer == {i}) return textureGrad(u_layer{i}, uv, dx, dy);")
                }
            });
            let fragment = PLANE_FS
                .replace("SAMPLERS", &names.collect::<Vec<_>>().join("\n"))
                .replace("SAMPLE", &looks.collect::<Vec<_>>().join("\n    "))
                .replace("FILL", &LAYER_FILL.to_string())
                .replace("GLYPHS", &LAYER_GLYPHS.to_string())
                .replace("ART", &LAYER_ART.to_string());
            let kinds = |source: &str| {
                source
                    .replace("FACE", &format!("{FACE:.1}"))
                    .replace("WALL", &format!("{WALL:.1}"))
                    .replace("CORE", &format!("{CORE:.1}"))
                    .replace("PUFF", &format!("{PUFF:.1}"))
            };
            let plane_program = program(&gl, &kinds(PLANE_VS), &kinds(&fragment))?;
            let wave_program =
                program(&gl, &WAVE_VS.replace("GROUPS", &GROUPS.to_string()), WAVE_FS)?;
            let figure_program =
                program(&gl, &FIGURE_VS.replace("BONES", &BONES.to_string()), FIGURE_FS)?;
            let passage_program = program(&gl, passage::VERTEX, passage::FRAGMENT)?;
            gl.use_program(Some(passage_program));
            for (unit, name) in ["u_from", "u_to"].iter().enumerate() {
                let name = gl.get_uniform_location(passage_program, name);
                gl.uniform_1_i32(name.as_ref(), unit as i32);
            }
            gl.use_program(Some(plane_program));
            for unit in 0..LAYER_FILL {
                let name = gl.get_uniform_location(plane_program, &format!("u_layer{unit}"));
                gl.uniform_1_i32(name.as_ref(), unit as i32);
            }
            gl.use_program(Some(sprite_program));
            for (unit, name) in ["u_glyphs", "u_art", "u_page", "u_skin"].iter().enumerate() {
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
            let plane_vao = gl.create_vertex_array()?;
            let plane_buffer = gl.create_buffer()?;
            gl.bind_vertex_array(Some(plane_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(plane_buffer));
            for index in 0..9 {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_divisor(index, 1);
                let (stride, offset) = (size_of::<Quad>() as i32, index as i32 * 16);
                gl.vertex_attrib_pointer_f32(index, 4, glow::FLOAT, false, stride, offset);
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let mut layers = Vec::new();
            for layer in 0..LAYER_FILL {
                layers.push(match layer {
                    LAYER_GLYPHS => texture(&gl, Some((GLYPH_ATLAS, glow::R8 as i32, glow::RED)))?,
                    LAYER_ART => texture(&gl, Some((ART_ATLAS, glow::RGBA8 as i32, glow::RGBA)))?,
                    _ => texture(&gl, None)?,
                });
            }
            let wave = |name: &str| gl.get_uniform_location(wave_program, name);
            Ok(Self {
                scenes: HashMap::new(),
                passage_poses: ["u_old", "u_new"]
                    .map(|name| gl.get_uniform_location(passage_program, name)),
                passage_program,
                pages: None,
                passing: None,
                sprite_size: gl.get_uniform_location(sprite_program, "u_size"),
                sprite_program,
                empty_vao: gl.create_vertex_array()?,
                sprite_vao,
                sprite_buffer,
                capacity: 0,
                plane_program,
                plane_vao,
                plane_buffer,
                wave_groups: wave("u_groups"),
                wave_size: wave("u_size"),
                wave_colors: wave("u_colors"),
                wave_program,
                wallpaper: None,
                figure_bones: gl.get_uniform_location(figure_program, "u_bones"),
                figure_view: gl.get_uniform_location(figure_program, "u_view"),
                figure_round: gl.get_uniform_location(figure_program, "u_round"),
                figure_fade: gl.get_uniform_location(figure_program, "u_fade"),
                figure_program,
                shapes: Vec::new(),
                layers,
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
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[LAYER_GLYPHS]));
                    part(*x, *y, *w, *h, glow::RED, pixels);
                }
                Upload::Art { x, y, image } => {
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[LAYER_ART]));
                    part(*x, *y, image.width, image.height, glow::RGBA, &image.pixels);
                }
                Upload::Picture { slot, image } => {
                    debug_assert!(*slot < PICTURES);
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[LAYER_PICTURE + slot]));
                    self.whole(image.width, image.height, &image.pixels);
                    gl.generate_mipmap(glow::TEXTURE_2D);
                    let filter = glow::LINEAR_MIPMAP_LINEAR as i32;
                    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, filter);
                }
                Upload::Skin(page) => {
                    let Page { height, pixels } = skin::page(*page);
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[*page]));
                    self.whole(PAGE_WIDTH, height, &pixels);
                }
            }
        }
    }

    /// Fills the bound texture with a picture of its own size.
    fn whole(&self, width: u32, height: u32, pixels: &[u8]) {
        // SAFETY: the caller of `new` keeps the context current. The size matches the pixels.
        unsafe {
            self.gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                width as i32,
                height as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(pixels)),
            );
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
            for (unit, layer) in
                [LAYER_GLYPHS, LAYER_ART, LAYER_PICTURE + PAGE_SLOT, 0].into_iter().enumerate()
            {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[layer]));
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

    fn waves(&mut self, waves: &wave::Waves) -> Result<(), String> {
        let gl = &self.gl;
        let of = (waves.theme, waves.lower);
        // SAFETY: the attributes match the fields of `Vertex`, and the count its length.
        unsafe {
            if self.wallpaper.as_ref().is_none_or(|old| old.of != of) {
                let vertices = wave::build(waves.theme, waves.lower);
                if let Some(old) = self.wallpaper.take() {
                    gl.delete_vertex_array(old.vao);
                    gl.delete_buffer(old.buffer);
                }
                let (vao, buffer) = (gl.create_vertex_array()?, gl.create_buffer()?);
                gl.bind_vertex_array(Some(vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&vertices), glow::STATIC_DRAW);
                for (index, (size, offset)) in [(2, 0), (2, 8), (3, 16)].into_iter().enumerate() {
                    let (index, stride) = (index as u32, size_of::<Vertex>() as i32);
                    gl.enable_vertex_attrib_array(index);
                    gl.vertex_attrib_pointer_f32(index, size, glow::FLOAT, false, stride, offset);
                }
                self.wallpaper = Some(Wallpaper { of, vao, buffer, count: vertices.len() as i32 });
            }
            let Some(wallpaper) = &self.wallpaper else { return Ok(()) };
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(self.wave_program));
            gl.uniform_3_f32_slice(self.wave_groups.as_ref(), waves.groups.as_flattened());
            gl.uniform_3_f32_slice(self.wave_colors.as_ref(), &wave::colors(waves.theme));
            gl.uniform_2_f32(self.wave_size.as_ref(), wave::WIDTH, wave::height(waves.lower));
            gl.bind_vertex_array(Some(wallpaper.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, wallpaper.count);
        }
        Ok(())
    }

    fn planes(&self, painter: &Frame, x: i32, y: i32) {
        if painter.quads.is_empty() {
            return;
        }
        let gl = &self.gl;
        let clip = painter.quad_clip;
        let bottom = painter.size.1 - clip.y - clip.h;
        // SAFETY: the buffer holds as many quads as are drawn.
        unsafe {
            gl.scissor(x + clip.x as i32, y + bottom as i32, clip.w as i32, clip.h as i32);
            gl.use_program(Some(self.plane_program));
            for (unit, layer) in self.layers.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*layer));
            }
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.bind_vertex_array(Some(self.plane_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.plane_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(painter.quads), glow::STREAM_DRAW);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, painter.quads.len() as i32);
            gl.scissor(x, y, painter.size.0 as i32, painter.size.1 as i32);
        }
    }

    /// Draws the characters, each into its own part of the screen.
    fn figures(&mut self, painter: &Frame, x: i32, y: i32) -> Result<(), String> {
        let gl = &self.gl;
        // SAFETY: the attributes match the fields of `Point`, every index is within its mesh, and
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
            gl.use_program(Some(self.figure_program));
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            for figure in painter.figures {
                let of = Arc::as_ptr(&figure.model);
                let known = self.shapes.iter().position(|shape| shape.of.as_ptr() == of);
                let index = match known {
                    Some(index) => index,
                    None => {
                        self.shapes.push(shape(gl, &figure.model)?);
                        self.shapes.len() - 1
                    }
                };
                let shape = &self.shapes[index];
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
                gl.uniform_matrix_4_f32_slice(
                    self.figure_bones.as_ref(),
                    false,
                    bones.as_flattened(),
                );
                gl.uniform_matrix_4_f32_slice(self.figure_view.as_ref(), false, &figure.view.0);
                gl.uniform_2_f32(self.figure_fade.as_ref(), low as f32, figure.fade);
                let half = if figure.round { wide.min(high) as f32 / 2.0 } else { 0.0 };
                let middle = (left as f32 + wide as f32 / 2.0, low as f32 + high as f32 / 2.0);
                gl.uniform_3_f32(self.figure_round.as_ref(), middle.0, middle.1, half);
                gl.bind_vertex_array(Some(shape.vao));
                if figure.fade > 0.0 {
                    // Only the closest surface may fade, or what is inside would show through.
                    gl.color_mask(false, false, false, false);
                    gl.draw_elements(glow::TRIANGLES, shape.count, glow::UNSIGNED_SHORT, 0);
                    gl.color_mask(true, true, true, true);
                }
                gl.draw_elements(glow::TRIANGLES, shape.count, glow::UNSIGNED_SHORT, 0);
            }
            gl.bind_vertex_array(None);
            gl.viewport(x, y, painter.size.0 as i32, painter.size.1 as i32);
            gl.scissor(x, y, painter.size.0 as i32, painter.size.1 as i32);
        }
        Ok(())
    }

    /// Draws a live wallpaper over the whole viewport.
    fn scene(&mut self, scene: &Scene, (w, h): (f32, f32)) -> Result<(), String> {
        let gl = &self.gl;
        // SAFETY: the shader draws four corners without any buffer.
        unsafe {
            let shader = match self.scenes.entry(scene.wallpaper) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(place) => {
                    let source = scene::fragment(scene.wallpaper);
                    let program = program(gl, scene::VERTEX, &source)?;
                    place.insert(SceneShader {
                        program,
                        view: gl.get_uniform_location(program, "u_view"),
                        colors: gl.get_uniform_location(program, "u_colors"),
                    })
                }
            };
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.use_program(Some(shader.program));
            let lower = f32::from(u8::from(scene.lower));
            gl.uniform_4_f32(shader.view.as_ref(), w / h, lower, scene.phase, 1.0 / h);
            gl.uniform_3_f32_slice(shader.colors.as_ref(), &scene.colors);
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
        Ok(())
    }

    /// Draws everything but the wallpaper.
    fn page(&mut self, frame: &Frame, x: i32, y: i32) -> Result<(), String> {
        let gl = &self.gl;
        // SAFETY: an upload no larger than the buffer.
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.sprite_buffer));
            let size = frame.sprites.len();
            self.capacity = self.capacity.max(size.next_power_of_two()).max(256);
            // Orphan the old storage so the driver never waits for the previous frame.
            let total = (self.capacity * size_of::<Sprite>()) as i32;
            gl.buffer_data_size(glow::ARRAY_BUFFER, total, glow::STREAM_DRAW);
            gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(frame.sprites));
        }
        let split = frame.split.min(frame.sprites.len());
        self.sprites(0, split, frame.size);
        self.planes(frame, x, y);
        let over = frame.over.clamp(split, frame.sprites.len());
        self.sprites(split, over - split, frame.size);
        self.figures(frame, x, y)?;
        self.sprites(over, frame.sprites.len() - over, frame.size);
        Ok(())
    }

    /// Clears a target and prepares it for drawing. `None` is the screen.
    fn target(&self, target: Option<glow::Framebuffer>, rect: [i32; 4]) {
        let (gl, [x, y, w, h]) = (&self.gl, rect);
        // SAFETY: plain state changes.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
            gl.viewport(x, y, w, h);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(x, y, w, h);
            gl.depth_mask(true);
            gl.clear_color(0.0, 0.0, 0.0, if target.is_none() { 1.0 } else { 0.0 });
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// Draws both pictures over what is there.
    fn compose(&self, pages: &Pages, passage: &Passage) {
        let gl = &self.gl;
        // SAFETY: the shader draws four corners without any buffer.
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(self.passage_program));
            for (unit, texture) in pages.textures.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*texture));
            }
            for (place, pose) in self.passage_poses.iter().zip(passage::poses(passage)) {
                gl.uniform_4_f32_slice(place.as_ref(), &pose);
            }
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
    }

    /// Keeps a picture of the last frame, for the passage that begins. Without one the new page
    /// just shows.
    fn remember(&mut self, painter: &Painter) -> Option<()> {
        let last = painter.before()?;
        let size = (last.size.0 as i32, last.size.1 as i32);
        // SAFETY: the caller of `new` keeps the context current.
        unsafe {
            if self.pages.as_ref().is_none_or(|pages| pages.size != size) {
                if let Some(old) = self.pages.take() {
                    old.delete(&self.gl);
                    self.passing = None;
                }
                self.pages = Some(Pages::new(&self.gl, size).ok()?);
            }
        }
        let canvas = self.pages.as_ref()?.canvas;
        self.target(Some(canvas), [0, 0, size.0, size.1]);
        match self.passing {
            // The pictures of the passage that this one cuts short are still there.
            Some(passage) => self.compose(self.pages.as_ref()?, &passage),
            None => self.page(&last, 0, 0).ok()?,
        }
        // SAFETY: as above.
        unsafe { self.pages.as_ref()?.keep(&self.gl, 0) };
        Some(())
    }

    /// Gives back the memory that passages need, because a game wants it more.
    pub fn rest(&mut self) {
        if self.passing.is_none()
            && let Some(pages) = self.pages.take()
        {
            // SAFETY: the caller of `new` keeps the context current.
            unsafe { pages.delete(&self.gl) };
        }
    }

    /// Draws a finished painter into a part of the screen. `x` and `y` count from the lower left
    /// corner.
    pub fn draw(&mut self, painter: &Painter, x: i32, y: i32) -> Result<(), String> {
        let passage = painter.passage.filter(|passage| {
            if passage.begins { self.remember(painter).is_some() } else { self.passing.is_some() }
        });
        // Only now, because the last frame needs the pictures that were there.
        for upload in &painter.uploads {
            self.upload(upload);
        }
        let (w, h) = (painter.size.0 as i32, painter.size.1 as i32);
        let pages = if passage.is_some() { self.pages.take() } else { None };
        if let Some(pages) = &pages {
            self.target(Some(pages.canvas), [0, 0, w, h]);
            self.page(&painter.shown(), 0, 0)?;
            // SAFETY: the caller of `new` keeps the context current.
            unsafe { pages.keep(&self.gl, 1) };
        }
        self.target(None, [x, y, w, h]);
        if let Some(waves) = &painter.waves {
            self.waves(waves)?;
        }
        if let Some(scene) = &painter.scene {
            self.scene(scene, painter.size)?;
        }
        match (&pages, &passage) {
            (Some(pages), Some(passage)) => self.compose(pages, passage),
            _ => self.page(&painter.shown(), x, y)?,
        }
        if pages.is_some() {
            self.pages = pages;
        }
        self.passing = passage;
        Ok(())
    }
}
