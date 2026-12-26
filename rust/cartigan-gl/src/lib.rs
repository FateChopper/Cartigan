//! OpenGL ES 3 and WebGL 2 renderer. Each screen has its own renderer and context.
//!
//! A frame is a few draw calls: the wallpaper, what is behind the objects, every plane of
//! every object, what is in front of them, and one more for every character.

mod passage;
mod scene;
mod solid;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Weak};

use cartigan_ui::art::Image;
use cartigan_ui::avatar::{BONES, Model, Point};
use cartigan_ui::paint::{
    ART_ATLAS, ART_CELL, Body, CELL_STEPS, COAT, FLOOR, Frame, GAP, GLYPH_ATLAS, Kind, LAYER_ART,
    LAYER_FILL, LAYER_GLYPHS, LAYER_PICTURE, Matter, PAGE_SLOT, PICTURES, Painter, Quad, RINGS,
    SLAB, Sprite, Upload, WELL,
};
use cartigan_ui::paper::Paper;
use cartigan_ui::passage::Passage;
use cartigan_ui::scene::{Scene, Wallpaper as Live};
use cartigan_ui::skin::{self, PAGE_WIDTH, Page};
use cartigan_ui::theme::ThemeName;
use cartigan_ui::wave::{self, GROUPS, Vertex};
use glow::HasContext;

use crate::passage::Pages;

/// `TEXTURE_MAX_ANISOTROPY_EXT` and the most that a chip offers.
const ANISOTROPY: u32 = 0x84FE;
const MOST_ANISOTROPY: u32 = 0x84FF;
/// Texture filtering at steep angles.
const SHARP: f32 = 16.0;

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
    float grow = a_shape.w == 0.0 ? a_shape.y + 1.0 : (a_shape.w == 3.0 || a_shape.w == 8.0 ? 1.0 : 0.0);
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
// A glossy ball of thin colored glass, lit from the upper left. `calm` takes its lights away.
vec4 bubble(highp vec2 p, vec4 tint, float calm) {
    float r = length(p);
    float z = sqrt(max(1.0 - r * r, 0.0));
    // Seen at a slant it catches the sky, so its edge is bright all around.
    float rim = pow(1.0 - z, 2.4);
    vec3 pale = mix(tint.rgb, vec3(1.0), 0.62);
    vec3 c = mix(tint.rgb, pale, 0.22 - 0.2 * p.y);
    // The light that went through gathers on the other side.
    float through = max(dot(p, vec2(0.28, 0.96)), 0.0);
    c = mix(c, pale, 0.85 * calm * through * through * (1.0 - smoothstep(0.7, 1.02, r)));
    // Its skin breaks light into colors, most where it is seen at a slant.
    vec3 film = 0.5 + 0.5 * cos(6.2832 * (vec3(0.0, 0.33, 0.67) + 1.5 * r + 0.35 * p.x - 0.3 * p.y));
    c += (film - 0.36) * 0.3 * calm * smoothstep(0.5, 0.95, r);
    c = mix(c, vec3(1.0), 0.72 * rim);
    // A wide window in the upper half, bent by the ball.
    float window = smoothstep(0.0, 0.05, 0.85 - length(p - vec2(0.0, -0.05)));
    float sill = p.y - 0.42 * p.x * p.x + 0.16;
    window *= (1.0 - smoothstep(-0.03, 0.03, sill)) * (0.2 + 0.62 * (1.0 - smoothstep(-0.75, -0.1, p.y)));
    c = mix(c, vec3(1.0), window * calm);
    // The lamp itself, and its echo at the bottom.
    vec2 lamp = p - vec2(-0.46, -0.54);
    lamp = vec2(0.78 * lamp.x - 0.63 * lamp.y, 0.63 * lamp.x + 0.78 * lamp.y) / vec2(0.21, 0.095);
    vec2 echo = (p - vec2(0.5, 0.58)) / 0.075;
    float spark = 1.0 - smoothstep(0.75, 1.25, length(lamp));
    spark += 0.75 - 0.75 * smoothstep(0.5, 1.4, length(echo));
    c = mix(c, vec3(1.0), min(spark, 1.0) * calm);
    float solid = max(mix(0.86, 1.0, rim), max(window, spark));
    return vec4(clamp(c, 0.0, 1.0), min(solid, 1.0) * tint.a);
}
void main() {
    if (v_shape.z == 8.0) {
        float cover = clamp(v_half.x - length(v_local) + 0.5, 0.0, 1.0);
        vec4 c = bubble(v_local / v_half.x, v_color, v_shape.y);
        c.a *= cover;
        color = vec4(c.rgb * c.a, c.a);
        return;
    }
    if (v_shape.z >= 5.0) {
        highp vec2 size = vec2(textureSize(u_skin, 0));
        // Between two steps, the sharper one counts more.
        vec4 c = texture(u_skin, v_uv / size, -0.5);
        if (v_shape.z == 6.0) {
            // The light of the part, and as much of its color as shows.
            float outline = texture(u_skin, (v_uv + vec2(0.0, v_shape.x)) / size, -0.5).a;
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
        // GLSL leaves it open what a step from the larger edge to the smaller one is.
        cover = 1.0 - smoothstep(-v_shape.y, v_shape.y, d);
        cover *= cover;
    } else {
        cover = clamp(0.5 - d, 0.0, 1.0);
    }
    if (v_shape.z == 2.0) c *= texture(u_art, v_uv, -0.5);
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
layout(location=9) in vec4 a_face;
layout(location=10) in vec4 a_eye;
layout(location=11) in vec4 a_well;
layout(location=12) in vec4 a_across;
uniform vec2 u_size;
out highp vec3 v_eye;
flat out highp vec4 v_well;
flat out highp vec4 v_edge;
flat out highp vec4 v_face;
flat out highp vec2 v_hole;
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
    v_smooth = v_uv;
    v_across = corner.x;
    v_half = a_size.xy * 0.5;
    v_local = (corner * 2.0 - 1.0) * v_half;
    v_tint = a_tint;
    v_to = a_to;
    v_info = a_info;
    vec4 top = corner.x == 0.0 ? a_corner0 : a_corner1;
    vec4 bottom = corner.x == 0.0 ? a_corner2 : a_corner3;
    gl_Position = corner.y == 0.0 ? top : bottom;
    v_face = a_face;
    v_well = a_well;
    v_edge = a_across;
    v_hole = a_size.zw;
    if (a_eye.z > 0.0) {
        // Back from the screen to the place in space.
        float w = gl_Position.w;
        vec2 q = vec2(gl_Position.x + w, w - gl_Position.y) * u_size / (2.0 * a_eye.w);
        v_eye = a_eye.xyz - vec3(q + a_eye.xy * (1.0 - w), a_eye.z * (1.0 - w));
    } else {
        v_eye = vec3(0.0, 0.0, 1.0);
    }
}";

/// `SAMPLERS` and `SAMPLE` are filled in with one case per texture.
const PLANE_FS: &str = r"#version 300 es
precision highp float;
precision highp int;
centroid in highp vec2 v_uv;
centroid in highp float v_across;
in highp vec2 v_smooth;
in highp vec2 v_local;
flat in highp vec4 v_tint;
flat in highp vec4 v_to;
flat in highp vec4 v_info;
flat in highp vec2 v_half;
in highp vec3 v_eye;
flat in highp vec4 v_face;
flat in highp vec2 v_hole;
flat in highp vec4 v_well;
flat in highp vec4 v_edge;
SAMPLERS
out vec4 color;
highp vec2 dx, dy;
vec4 look(int layer, highp vec2 uv) {
    SAMPLE
    return vec4(0.0);
}
// How many pixels a large picture has.
highp vec2 extent(int layer) {
    SIZES
    return vec2(1.0);
}
// A picture that is shown larger than it is. The curve through its pixels keeps edges sharper than
// straight lines from one to the next.
vec4 enlarged(int layer, highp vec2 uv, highp vec2 size) {
    highp vec2 at = uv * size, middle = floor(at - 0.5) + 0.5, t = at - middle;
    highp vec2 w0 = t * (-0.5 + t * (1.0 - 0.5 * t));
    highp vec2 w1 = 1.0 + t * t * (-2.5 + 1.5 * t);
    highp vec2 w2 = t * (0.5 + t * (2.0 - 1.5 * t));
    highp vec2 w3 = t * t * (-0.5 + 0.5 * t);
    highp vec2 w12 = w1 + w2;
    highp vec2 p0 = (middle - 1.0) / size, p3 = (middle + 2.0) / size;
    highp vec2 p12 = (middle + w2 / w12) / size;
    vec4 c = look(layer, vec2(p12.x, p0.y)) * w12.x * w0.y
           + look(layer, vec2(p0.x, p12.y)) * w0.x * w12.y
           + look(layer, p12) * w12.x * w12.y
           + look(layer, vec2(p3.x, p12.y)) * w3.x * w12.y
           + look(layer, vec2(p12.x, p3.y)) * w12.x * w3.y;
    highp float all = w12.x * w0.y + w12.y * (w0.x + w12.x + w3.x) + w12.x * w3.y;
    return clamp(c / all, 0.0, 1.0);
}
uniform highp sampler2D u_grain;
LIGHT
void main() {
    int layer = int(v_info.x + 0.5);
    dx = dFdx(v_smooth);
    dy = dFdy(v_smooth);
    highp float soft = max(fwidth(v_local.x) + fwidth(v_local.y), 0.0001) * 0.5;
    vec4 c;
    float outline = 1.0;
    if (layer == FILL) {
        c = mix(v_tint, v_to, v_across);
        c.rgb *= c.a;
    } else if (layer == GLYPHS) {
        c = vec4(v_tint.rgb, 1.0) * look(layer, v_uv).r;
    } else {
        highp vec2 uv = v_uv;
        highp float down = v_info.y > 0.0 ? v_info.y : 0.0;
        bool grown = false;
        highp vec2 size;
        if (layer > ART) {
            size = extent(layer);
            grown = max(dot(dx * size, dx * size), dot(dy * size, dy * size)) < 0.8;
        }
        c = grown ? enlarged(layer, uv, size) : look(layer, uv);
        if (down > 0.0) outline = look(layer, uv + vec2(0.0, down)).a;
        if (down > 0.0) {
            c = vec4(c.rgb + v_tint.rgb * c.a, outline);
        } else if (v_info.y < 0.0) {
            c = vec4(v_tint.rgb * c.a, c.a);
        } else {
            c.rgb *= layer >= ART ? v_tint.rgb * c.a : v_tint.rgb;
        }
    }
    if (v_info.z > 0.0) {
        highp vec2 q = abs(v_local) - v_half + v_info.z;
        highp float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - v_info.z;
        c *= clamp(0.5 - d / soft, 0.0, 1.0);
        if (v_hole.x > 0.0) c *= clamp(0.5 + (length(v_local) - v_hole.x) / soft, 0.0, 1.0);
    }
    // How much of the window's light and of the light around it gets here.
    highp float sun = 1.0, air = 1.0;
    if (v_edge.w > 0.0 && c.a > 0.004) {
        // Paper on the ground of a recess. The opening is above it, so its edge hides some of it.
        highp vec3 n = v_face.xyz, v = normalize(v_eye);
        highp vec3 low = cross(n, v_edge.xyz);
        highp vec2 p = v_local - v_well.xy, half_ = v_well.zw;
        highp float round_ = v_edge.w;
        highp float paper = box(p, half_ - GAP, round_ - GAP);
        highp vec2 slant = vec2(dot(v, v_edge.xyz), dot(v, low)) / max(dot(v, n), 0.04);
        highp float mouth = box(p + slant * WELL, half_, round_);
        // It was cut out of a white sheet.
        highp float cut_ = smoothstep(-0.9 - soft, -0.9 + soft, paper);
        c.rgb = mix(c.rgb, vec3(0.93) * c.a, 0.8 * cut_);
        c *= clamp(0.5 - paper / soft, 0.0, 1.0)
           * clamp(0.5 - mouth / soft, 0.0, 1.0);
        slant = vec2(dot(LAMP, v_edge.xyz), dot(LAMP, low)) / max(dot(LAMP, n), 0.2);
        sun = smoothstep(1.0, -1.0, box(p + slant * WELL, half_, round_));
        air = mix(0.66, 1.0, smoothstep(0.0, 5.0, -box(p, half_, round_)));
    }
    if (v_face.w > 0.0 && c.a > 0.004) {
        // Paper or film on a solid part, in the same light.
        highp vec3 n = v_face.xyz, v = normalize(v_eye);
        highp vec3 even = c.rgb / c.a;
        // White paper throws back more light than plastic of any color.
        even = even * even * air * 1.36 * (ambient(n) + sun * u_studio[2] * key(n));
        highp float f = fresnel(max(dot(n, v), 0.0)) * v_face.w;
        // Not quite flat, like the front under it.
        highp vec3 bent = normalize(n + vec3(0.1 * v_local / v_half, 0.0));
        if (v_edge.w > 0.0) {
            // Coated paper has fibers, which only the light on it shows.
            highp vec2 bump = texture(u_grain, v_local / 70.0).xy * 2.0 - 1.0;
            bent = normalize(bent + 0.05 * vec3(bump, 0.0));
        }
        even = even * (1.0 - f) + f * air * around(reflect(-v, bent), 0.08);
        c.rgb = vec3(film(even)) * c.a;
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
    // What shows its inside is lit from there. At the very edge the normal can lean a bit too far.
    if (n.z < -0.3) n = -n;
    n = normalize(vec3(n.xy, max(n.z, 0.0)));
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

/// Frames after which everything that was sent is sent again. A graphics driver can lose what
/// comes with a heavy frame, and without this a letter or a cover would be missing until the app
/// starts again.
const AGAIN: [u32; 2] = [1, 9];
/// The same for a skin page, once the page has calmed down.
const SKIN_AGAIN: u32 = 24;

/// What is still to be sent again, and how many frames ago it was sent first.
struct Sent {
    upload: Upload,
    frames: u32,
}

/// The texture that an upload goes to, and its place there.
fn place(upload: &Upload) -> (usize, [u32; 4]) {
    match upload {
        Upload::Glyph { x, y, w, h, .. } => (LAYER_GLYPHS, [*x, *y, *w, *h]),
        Upload::Art { x, y, image } => (LAYER_ART, [*x, *y, image.width, image.height]),
        Upload::Picture { slot, .. } => (LAYER_PICTURE + slot, [0, 0, 1, 1]),
        Upload::Skin(page) => (*page, [0, 0, 1, 1]),
    }
}

/// Whether one takes the place of the other, at least in part.
fn over(a: &Upload, b: &Upload) -> bool {
    let ((layer, [x, y, w, h]), (other, [left, top, wide, high])) = (place(a), place(b));
    layer == other && x < left + wide && left < x + w && y < top + high && top < y + h
}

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

struct Wallpaper {
    of: (ThemeName, bool),
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
}

/// The player's own picture behind everything.
struct Backdrop {
    program: glow::Program,
    place: Option<glow::UniformLocation>,
    sky: Option<glow::UniformLocation>,
    look: Option<glow::UniformLocation>,
    limits: Option<glow::UniformLocation>,
    texture: glow::Texture,
    /// Weak, because the texture is all that it takes from then on.
    image: Weak<Image>,
    /// Frames since the picture was uploaded, for [`AGAIN`].
    frames: u32,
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
    /// `None` for one that this graphics chip doesn't take, so it isn't tried on every frame.
    scenes: HashMap<Live, Option<SceneShader>>,
    /// Made when a picture first shows. `Some(None)` where that didn't work.
    backdrop: Option<Option<Backdrop>>,
    /// A picture was drawn that is still due to be sent again.
    settling: bool,
    passage_program: glow::Program,
    passage_places: [Option<glow::UniformLocation>; 7],
    passage_corner: Option<glow::UniformLocation>,
    /// Made for the first passage, and again when the screen changes its size.
    pages: Option<Pages>,
    /// The passage in the last frame.
    passing: Option<Passage>,
    /// A game wants the memory, or did until this frame.
    rests: bool,
    /// There was no memory to get ready for a screen of this size.
    lacks: (i32, i32),
    sprite_program: glow::Program,
    /// For shaders that make their own corners.
    empty_vao: glow::VertexArray,
    sprite_vao: glow::VertexArray,
    sprite_buffer: glow::Buffer,
    sprite_size: Option<glow::UniformLocation>,
    capacity: usize,
    /// For the objects. If the driver can't make it, the rest of the page still shows.
    lit: Option<Lit>,
    problem: Option<String>,
    /// For [`AGAIN`].
    sent: Vec<Sent>,
    /// Skin pages that are still to be sent again, and how many frames ago they came.
    skins: Vec<(usize, u32)>,
    /// The last frame showed a character whose mesh is still to be sent again.
    fresh: bool,
    /// How many samples a texture may take along a steep surface.
    sharp: f32,
    solid_vao: glow::VertexArray,
    body_buffer: glow::Buffer,
    /// As in [`solid::Mesh::from`].
    solid_from: [i32; 5],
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

/// Where a shader takes the light from.
struct LightPlaces {
    size: Option<glow::UniformLocation>,
    studio: Option<glow::UniformLocation>,
}

impl LightPlaces {
    fn of(gl: &glow::Context, program: glow::Program) -> Self {
        // SAFETY: the caller made the program on this context.
        let find = |name| unsafe { gl.get_uniform_location(program, name) };
        Self { size: find("u_size"), studio: find("u_studio") }
    }
}

/// The two programs that share their light.
struct Lit {
    plane: (glow::Program, LightPlaces),
    solid: (glow::Program, LightPlaces),
    /// What [`solid::grain`] makes.
    grain: glow::Texture,
}

/// # Safety
/// The context must be current on this thread.
unsafe fn lit(gl: &glow::Context) -> Result<Lit, String> {
    let names = (0..LAYER_FILL).map(|i| format!("uniform sampler2D u_layer{i};"));
    let names = names.collect::<Vec<_>>().join("\n");
    let each = |how: &dyn Fn(usize) -> String| {
        (0..LAYER_FILL)
            .map(|i| format!("if (layer == {i}) return {};", how(i)))
            .collect::<Vec<_>>()
            .join("\n    ")
    };
    let pixels = |i: usize| i < LAYER_GLYPHS;
    let looks = each(&|i| {
        if pixels(i) {
            format!(
                "textureGrad(u_layer{i}, uv / PAGE(u_layer{i}), dx / PAGE(u_layer{i}), dy / PAGE(u_layer{i}))"
            )
        } else {
            format!("textureGrad(u_layer{i}, uv, dx, dy)")
        }
    });
    let samplers = format!("{names}\n#define PAGE(page) vec2(textureSize(page, 0))");
    let matter = |matter: Matter| format!("{:.1}", f32::from(matter as u8));
    let sizes = (LAYER_PICTURE..LAYER_FILL)
        .map(|i| format!("if (layer == {i}) return vec2(textureSize(u_layer{i}, 0));"))
        .collect::<Vec<_>>()
        .join("\n    ");
    let fill = |source: &str| {
        source
            .replace("SIZES", &sizes)
            .replace("SAMPLERS", &samplers)
            .replace("SAMPLE", &looks)
            .replace("LIGHT\n", solid::LIGHT)
            .replace("FILL", &LAYER_FILL.to_string())
            .replace("GLYPHS", &LAYER_GLYPHS.to_string())
            .replace("ART", &LAYER_ART.to_string())
            .replace("GRAIN", "110.0")
            .replace("PLASTIC", &matter(Matter::Plastic))
            .replace("CLEAR", &matter(Matter::Clear))
            .replace("GLITTER", &matter(Matter::Glitter))
            .replace("GLASS", &matter(Matter::Glass))
            .replace("GLOSS", &matter(Matter::Gloss))
            .replace("METAL", &matter(Matter::Metal))
            .replace("RUBBER", &matter(Matter::Rubber))
            .replace("WOOD", &matter(Matter::Wood))
            .replace("WELL", &format!("{WELL:.2}"))
            .replace("GAP", &format!("{GAP:.2}"))
            .replace("SLAB", &format!("{SLAB:.1}"))
            .replace("COAT", &format!("{COAT:.1}"))
            .replace("RINGS", &format!("{RINGS:.1}"))
            .replace("FLOOR", &format!("{FLOOR:.1}"))
    };
    unsafe {
        let plane = program(gl, PLANE_VS, &fill(PLANE_FS))?;
        let solid = program(gl, &fill(solid::VERTEX), &fill(solid::FRAGMENT))?;
        for program in [plane, solid] {
            gl.use_program(Some(program));
            for unit in 0..LAYER_FILL {
                let name = gl.get_uniform_location(program, &format!("u_layer{unit}"));
                gl.uniform_1_i32(name.as_ref(), unit as i32);
            }
            let name = gl.get_uniform_location(program, "u_grain");
            gl.uniform_1_i32(name.as_ref(), LAYER_FILL as i32);
        }
        // It repeats, and has smaller copies for what is far away.
        let grain = texture(gl, None)?;
        let side = solid::GRAIN as i32;
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            side,
            side,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&solid::grain())),
        );
        gl.generate_mipmap(glow::TEXTURE_2D);
        for (name, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
            (glow::TEXTURE_WRAP_S, glow::REPEAT),
            (glow::TEXTURE_WRAP_T, glow::REPEAT),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        Ok(Lit {
            grain,
            plane: (plane, LightPlaces::of(gl, plane)),
            solid: (solid, LightPlaces::of(gl, solid)),
        })
    }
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
    size: Option<((u32, u32), i32, u32)>,
) -> Result<glow::Texture, String> {
    unsafe {
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        if let Some(((wide, high), internal, format)) = size {
            let empty = glow::PixelUnpackData::Slice(None);
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                internal,
                wide as i32,
                high as i32,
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

/// The texture for small pictures. Smaller copies of each are made one by one as they come in.
///
/// # Safety
/// The context must be current on this thread.
unsafe fn cells(gl: &glow::Context, rows: u32) -> Result<glow::Texture, String> {
    unsafe {
        let size = (ART_ATLAS, rows * ART_CELL.1);
        let texture = texture(gl, Some((size, glow::RGBA8 as i32, glow::RGBA)))?;
        let most = CELL_STEPS as i32;
        let filter = glow::LINEAR_MIPMAP_LINEAR as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, filter);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, most);
        for level in 1..=most {
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                level,
                glow::RGBA8 as i32,
                size.0 as i32 >> level,
                size.1 as i32 >> level,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
        }
        Ok(texture)
    }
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
        for (index, (size, offset)) in [(3, 0), (3, 12), (3, 24), (2, 36)].into_iter().enumerate() {
            let (index, stride) = (index as u32, size_of::<Point>() as i32);
            gl.enable_vertex_attrib_array(index);
            gl.vertex_attrib_pointer_f32(index, size, glow::FLOAT, false, stride, offset);
        }
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(triangles));
        fill(gl, model);
        let count = model.triangles.len() as i32;
        Ok(Shape { frames: 0, of: Arc::downgrade(model), vao, points, triangles, count })
    }
}

impl Renderer {
    /// Prepares shaders, buffers and textures. `art_rows` is [`Painter::art_rows`] of the painter
    /// that it will draw.
    ///
    /// # Safety
    /// The context must be current on this thread for as long as the renderer is used.
    pub unsafe fn new(gl: glow::Context, art_rows: u32) -> Result<Self, String> {
        unsafe {
            let sprite_program = program(&gl, SPRITE_VS, SPRITE_FS)?;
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
            for index in 0..13 {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_divisor(index, 1);
            }
            let mesh = solid::mesh();
            let solid_vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(solid_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(gl.create_buffer()?));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&mesh.corners), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(gl.create_buffer()?));
            let triangles = bytes(&mesh.triangles);
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, triangles, glow::STATIC_DRAW);
            let body_buffer = gl.create_buffer()?;
            for index in 0..16 {
                gl.enable_vertex_attrib_array(index);
                if index < 3 {
                    let stride = size_of::<solid::Corner>() as i32;
                    let offset = index as i32 * 16;
                    gl.vertex_attrib_pointer_f32(index, 4, glow::FLOAT, false, stride, offset);
                } else {
                    gl.vertex_attrib_divisor(index, 1);
                }
            }
            gl.bind_vertex_array(None);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let mut layers = Vec::new();
            for layer in 0..LAYER_FILL {
                layers.push(match layer {
                    LAYER_GLYPHS => texture(&gl, Some((GLYPH_ATLAS, glow::R8 as i32, glow::RED)))?,
                    LAYER_ART => cells(&gl, art_rows)?,
                    _ => texture(&gl, None)?,
                });
            }
            let (lit, problem) = match lit(&gl) {
                Ok(lit) => (Some(lit), None),
                Err(problem) => (None, Some(problem)),
            };
            let wave = |name: &str| gl.get_uniform_location(wave_program, name);
            Ok(Self {
                scenes: HashMap::new(),
                backdrop: None,
                settling: false,
                passage_corner: gl.get_uniform_location(passage_program, "u_corner"),
                passage_places: passage::NAMES
                    .map(|name| gl.get_uniform_location(passage_program, name)),
                passage_program,
                pages: None,
                passing: None,
                rests: true,
                lacks: (0, 0),
                sprite_size: gl.get_uniform_location(sprite_program, "u_size"),
                sprite_program,
                empty_vao: gl.create_vertex_array()?,
                sprite_vao,
                sprite_buffer,
                capacity: 0,
                lit,
                problem,
                sent: Vec::new(),
                skins: Vec::new(),
                fresh: false,
                sharp: if gl
                    .supported_extensions()
                    .iter()
                    .any(|name| name.ends_with("EXT_texture_filter_anisotropic"))
                {
                    gl.get_parameter_f32(MOST_ANISOTROPY).clamp(1.0, SHARP)
                } else {
                    1.0
                },
                solid_vao,
                body_buffer,
                solid_from: mesh.from.map(|from| from as i32),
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
            let part = |level: u32, x: u32, y: u32, w: u32, h: u32, format: u32, pixels: &[u8]| {
                let data = glow::PixelUnpackData::Slice(Some(pixels));
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    level as i32,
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
                    part(0, *x, *y, *w, *h, glow::RED, pixels);
                }
                Upload::Art { x, y, image } => {
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[LAYER_ART]));
                    let mut small = None;
                    for level in 0..=CELL_STEPS {
                        let own: &Image = small.as_ref().unwrap_or(image);
                        let (w, h) = (own.width, own.height);
                        part(level, x >> level, y >> level, w, h, glow::RGBA, &own.pixels);
                        if level < CELL_STEPS {
                            small = Some(own.half());
                        }
                    }
                }
                Upload::Picture { slot, image } => {
                    debug_assert!(*slot < PICTURES);
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[LAYER_PICTURE + slot]));
                    self.whole(image.width, image.height, &image.pixels);
                    self.sharpen(None);
                }
                Upload::Skin(page) => {
                    let Page { height, pixels } = skin::page(*page);
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[*page]));
                    self.whole(PAGE_WIDTH, height, &pixels);
                    // Its parts are 8 pixels apart, so there is room for three steps.
                    self.sharpen(Some(3));
                }
            }
        }
    }

    /// Prepares the bound texture for being seen small and at an angle. `steps` limits how small.
    fn sharpen(&self, steps: Option<i32>) {
        let gl = &self.gl;
        // SAFETY: the caller of `new` keeps the context current.
        unsafe {
            if let Some(steps) = steps {
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, steps);
            }
            gl.generate_mipmap(glow::TEXTURE_2D);
            let filter = glow::LINEAR_MIPMAP_LINEAR as i32;
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, filter);
            if self.sharp > 1.0 {
                gl.tex_parameter_f32(glow::TEXTURE_2D, ANISOTROPY, self.sharp);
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
            gl.uniform_3_f32_slice(self.wave_colors.as_ref(), &waves.colors);
            gl.uniform_2_f32(self.wave_size.as_ref(), wave::WIDTH, wave::height(waves.lower));
            gl.bind_vertex_array(Some(wallpaper.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, wallpaper.count);
        }
        Ok(())
    }

    /// Points the attributes of the bound buffer at one of its elements, because GLES 3.0 has no
    /// base instance.
    ///
    /// # Safety
    /// The buffer must hold `T`s, which are made of `count` groups of four numbers.
    unsafe fn point_at<T>(&self, first: usize, attribute: u32, count: u32) {
        let stride = size_of::<T>();
        for index in 0..count {
            let offset = (first * stride + index as usize * 16) as i32;
            let place = attribute + index;
            // SAFETY: up to the caller.
            unsafe {
                let gl = &self.gl;
                gl.vertex_attrib_pointer_f32(place, 4, glow::FLOAT, false, stride as i32, offset);
            }
        }
    }

    /// Draws the objects: solid parts, and what is printed on them.
    fn objects(&self, painter: &Frame, x: i32, y: i32) {
        if painter.runs.is_empty() {
            return;
        }
        let Some(lit) = &self.lit else { return };
        let gl = &self.gl;
        let clip = painter.quad_clip;
        let bottom = painter.size.1 - clip.y - clip.h;
        // SAFETY: the buffers hold every quad and body that the runs name.
        unsafe {
            gl.scissor(x + clip.x as i32, y + bottom as i32, clip.w as i32, clip.h as i32);
            for (unit, layer) in self.layers.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*layer));
            }
            gl.active_texture(glow::TEXTURE0 + LAYER_FILL as u32);
            gl.bind_texture(glow::TEXTURE_2D, Some(lit.grain));
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.cull_face(glow::BACK);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            let programs = [&lit.plane, &lit.solid];
            for (program, places) in programs {
                gl.use_program(Some(*program));
                gl.uniform_2_f32(places.size.as_ref(), painter.size.0, painter.size.1);
                let studio = painter.studio.light.as_flattened();
                gl.uniform_3_f32_slice(places.studio.as_ref(), studio);
            }
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.plane_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(painter.quads), glow::STREAM_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.body_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(painter.bodies), glow::STREAM_DRAW);
            for run in painter.runs {
                let planes = run.kind == Kind::Planes;
                let (program, _) = programs[usize::from(!planes)];
                gl.use_program(Some(*program));
                let count = (run.to - run.from) as i32;
                if planes {
                    gl.disable(glow::CULL_FACE);
                    gl.bind_vertex_array(Some(self.plane_vao));
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.plane_buffer));
                    self.point_at::<Quad>(run.from, 0, 13);
                    gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, count);
                    continue;
                }
                gl.bind_vertex_array(Some(self.solid_vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.body_buffer));
                self.point_at::<Body>(run.from, 3, 13);
                let [slab, disc, middle, small, floor] = self.solid_from;
                if run.kind == Kind::Floor {
                    gl.disable(glow::CULL_FACE);
                    let count = solid::FLOOR;
                    gl.draw_elements_instanced(
                        glow::TRIANGLES,
                        count,
                        glow::UNSIGNED_SHORT,
                        2 * floor,
                        1,
                    );
                    continue;
                }
                gl.enable(glow::CULL_FACE);
                let (first, many) = match run.kind {
                    Kind::Slabs => (slab, disc - slab),
                    Kind::Middle => (middle, small - middle),
                    Kind::Small => (small, floor - small),
                    _ => (disc, middle - disc),
                };
                gl.draw_elements_instanced(
                    glow::TRIANGLES,
                    many,
                    glow::UNSIGNED_SHORT,
                    first * 2,
                    count,
                );
            }
            gl.disable(glow::CULL_FACE);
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
            self.fresh = false;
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
                let shape = &mut self.shapes[index];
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
                    let program = match program(gl, scene::VERTEX, &source) {
                        Ok(program) => program,
                        Err(problem) => {
                            place.insert(None);
                            return Err(problem);
                        }
                    };
                    place.insert(Some(SceneShader {
                        program,
                        view: gl.get_uniform_location(program, "u_view"),
                        colors: gl.get_uniform_location(program, "u_colors"),
                    }))
                }
            };
            let Some(shader) = shader else { return Ok(()) };
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            if scene.shown < 1.0 {
                // On its way in or out, over the wallpaper before or after it.
                gl.enable(glow::BLEND);
                gl.blend_color(0.0, 0.0, 0.0, scene.shown);
                gl.blend_func(glow::CONSTANT_ALPHA, glow::ONE_MINUS_CONSTANT_ALPHA);
            } else {
                gl.disable(glow::BLEND);
            }
            gl.use_program(Some(shader.program));
            let lower = f32::from(u8::from(scene.lower));
            gl.uniform_4_f32(shader.view.as_ref(), w / h, lower, scene.phase, 1.0 / h);
            gl.uniform_3_f32_slice(shader.colors.as_ref(), &scene.colors);
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
        Ok(())
    }

    /// Draws the player's picture over the whole viewport.
    fn paper(&mut self, paper: &Paper, size: (f32, f32)) -> Result<(), String> {
        if self.backdrop.is_none() {
            let made = self.backdrop();
            let problem = made.as_ref().err().cloned();
            self.backdrop = Some(made.ok());
            if let Some(problem) = problem {
                return Err(problem);
            }
        }
        let Some(Some(mut backdrop)) = self.backdrop.take() else {
            self.backdrop = Some(None);
            return Ok(());
        };
        let gl = &self.gl;
        // SAFETY: the shader draws four corners without any buffer.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(backdrop.texture));
            let new = !std::ptr::eq(backdrop.image.as_ptr(), Arc::as_ptr(&paper.image));
            if new {
                (backdrop.image, backdrop.frames) = (Arc::downgrade(&paper.image), 0);
            }
            if new || AGAIN.contains(&backdrop.frames) {
                let image = &paper.image;
                self.whole(image.width, image.height, &image.pixels);
                self.sharpen(None);
            }
            backdrop.frames = backdrop.frames.saturating_add(1);
            self.settling = backdrop.frames <= AGAIN[1];
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(backdrop.program));
            let [wide, high, x, y] = paper.part(size);
            gl.uniform_4_f32(backdrop.place.as_ref(), wide, high, x, y);
            let sky: Vec<f32> = paper.sky.iter().flat_map(|color| color.0[..3].to_vec()).collect();
            gl.uniform_3_f32_slice(backdrop.sky.as_ref(), &sky);
            gl.uniform_2_f32(backdrop.look.as_ref(), paper.veil, paper.shown);
            let [dark, bright] = paper.limits;
            gl.uniform_2_f32(backdrop.limits.as_ref(), dark, bright);
            gl.bind_vertex_array(Some(self.empty_vao));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
        self.backdrop = Some(Some(backdrop));
        Ok(())
    }

    fn backdrop(&self) -> Result<Backdrop, String> {
        let gl = &self.gl;
        // SAFETY: the caller of `new` keeps the context current.
        unsafe {
            let program = program(gl, scene::PAPER_VERTEX, scene::PAPER)?;
            Ok(Backdrop {
                program,
                place: gl.get_uniform_location(program, "u_place"),
                sky: gl.get_uniform_location(program, "u_sky"),
                look: gl.get_uniform_location(program, "u_look"),
                texture: texture(gl, None)?,
                limits: gl.get_uniform_location(program, "u_limits"),
                image: Weak::new(),
                frames: 0,
            })
        }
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
        self.objects(frame, x, y);
        let over = frame.over.clamp(split, frame.sprites.len());
        self.sprites(split, over - split, frame.size);
        self.figures(frame, x, y)?;
        self.sprites(over, frame.sprites.len() - over, frame.size);
        Ok(())
    }

    /// Clears a target and prepares it for drawing. `None` is the screen.
    fn target(&self, target: Option<glow::Framebuffer>, rect: [i32; 4], keep: bool) {
        let (gl, [x, y, w, h]) = (&self.gl, rect);
        // SAFETY: plain state changes.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
            gl.viewport(x, y, w, h);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(x, y, w, h);
            gl.depth_mask(true);
            gl.clear_color(0.0, 0.0, 0.0, if target.is_none() { 1.0 } else { 0.0 });
            gl.clear(if keep { 0 } else { glow::COLOR_BUFFER_BIT } | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// Draws both pictures over what is there.
    fn compose(&self, pages: &Pages, passage: &Passage, (x, y): (i32, i32)) {
        let gl = &self.gl;
        let size = (pages.size.0 as f32, pages.size.1 as f32);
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
            for (place, pose) in self.passage_places.iter().zip(passage::values(passage, size)) {
                gl.uniform_4_f32_slice(place.as_ref(), &pose);
            }
            gl.uniform_2_f32(self.passage_corner.as_ref(), x as f32, y as f32);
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
        self.target(Some(canvas), [0, 0, size.0, size.1], false);
        match self.passing {
            // The pictures of the passage that this one cuts short are still there.
            Some(passage) => self.compose(self.pages.as_ref()?, &passage, (0, 0)),
            None => self.page(&last, 0, 0).ok()?,
        }
        // SAFETY: as above.
        unsafe { self.pages.as_ref()?.keep(&self.gl, 0) };
        Some(())
    }

    /// Gives back the memory that passages need, because a game wants it more.
    pub fn rest(&mut self) {
        self.rests = true;
        self.lacks = (0, 0);
        if self.passing.is_none()
            && let Some(pages) = self.pages.take()
        {
            // SAFETY: the caller of `new` keeps the context current.
            unsafe { pages.delete(&self.gl) };
        }
    }

    /// Uploads what is new, and what is due to be sent again.
    fn send(&mut self, uploads: &mut Vec<Upload>) {
        // Until a character is drawn.
        self.fresh = false;
        self.sent.retain(|old| !uploads.iter().any(|new| over(&old.upload, new)));
        self.sent.iter_mut().for_each(|sent| sent.frames += 1);
        let due = self.sent.iter().filter(|sent| AGAIN.contains(&sent.frames));
        let mut any = !uploads.is_empty();
        for upload in due.map(|sent| &sent.upload).chain(uploads.iter()) {
            self.upload(upload);
            any = true;
        }
        self.sent.retain(|sent| sent.frames < AGAIN[1]);
        // A skin page takes long to unpack, so it comes only once more, and never two in a frame.
        self.skins.iter_mut().for_each(|(_, frames)| *frames += 1);
        if self.skins.first().is_some_and(|(_, frames)| *frames >= SKIN_AGAIN) {
            let (page, _) = self.skins.remove(0);
            self.upload(&Upload::Skin(page));
            any = true;
        }
        for upload in uploads.drain(..) {
            match upload {
                Upload::Skin(page) => self.skins.push((page, 0)),
                upload => self.sent.push(Sent { upload, frames: 0 }),
            }
        }
        if !any {
            return;
        }
        // SAFETY: the caller of `new` keeps the context current.
        unsafe {
            // On its way before the heavier work, whatever becomes of that.
            self.gl.flush();
            if cfg!(target_arch = "wasm32") {
                // A browser reports errors by itself, and asking makes it wait for the whole frame.
                return;
            }
            let code = self.gl.get_error();
            if code != glow::NO_ERROR {
                self.problem = Some(format!("Graphics error {code:#x} after an upload"));
            }
        }
    }

    /// Whether something waits to be sent again, so the next frame shouldn't take long.
    pub fn unsettled(&self) -> bool {
        !self.sent.is_empty() || !self.skins.is_empty() || self.fresh || self.settling
    }

    /// What went wrong since the last call.
    pub fn take_problem(&mut self) -> Option<String> {
        self.problem.take()
    }

    /// Draws a finished painter into a part of the screen. `x` and `y` count from the lower left
    /// corner.
    pub fn draw(&mut self, painter: &mut Painter, x: i32, y: i32) -> Result<(), String> {
        let passage = painter.passage.filter(|passage| {
            if passage.turns && self.passing.is_some() {
                // What was the new page until now is the old one from here on.
                self.pages.as_mut().map(Pages::turn).is_some()
            } else if passage.begins || passage.turns {
                self.remember(painter).is_some()
            } else {
                self.passing.is_some()
            }
        });
        // Only now, because the last frame needs the pictures that were there.
        self.send(&mut painter.uploads);
        // Both pictures of a passage are as large as the screen was when it began. If that changes on
        // the way, the new page just shows.
        let size = (painter.size.0 as i32, painter.size.1 as i32);
        let passage = passage.filter(|_| self.pages.as_ref().is_some_and(|p| p.size == size));
        let pages = if passage.is_some() { self.pages.take() } else { None };
        let drawn = self.paint(painter, (x, y), pages.as_ref().zip(passage.as_ref()));
        if pages.is_some() {
            self.pages = pages;
        }
        self.passing = passage;
        if !std::mem::take(&mut self.rests) && self.pages.is_none() && self.lacks != size {
            self.prepare(size);
        }
        drawn
    }

    /// Gets everything for a passage while nothing moves, because making it takes longer than a
    /// frame. Drivers finish a shader only when it draws for the first time.
    fn prepare(&mut self, size: (i32, i32)) {
        // SAFETY: the caller of `new` keeps the context current.
        let Ok(pages) = (unsafe { Pages::new(&self.gl, size) }) else {
            self.lacks = size;
            return;
        };
        self.target(Some(pages.canvas), [0, 0, size.0, size.1], false);
        self.compose(&pages, &Passage::still(), (0, 0));
        // SAFETY: as above.
        unsafe {
            pages.keep(&self.gl, 0);
            pages.keep(&self.gl, 1);
        }
        self.pages = Some(pages);
    }

    /// Draws a page, or two on their way past each other.
    fn paint(
        &mut self,
        painter: &Painter,
        (x, y): (i32, i32),
        passage: Option<(&Pages, &Passage)>,
    ) -> Result<(), String> {
        let (w, h) = (painter.size.0 as i32, painter.size.1 as i32);
        if let Some((pages, _)) = passage {
            self.target(Some(pages.canvas), [0, 0, w, h], false);
            self.page(&painter.shown(), 0, 0)?;
            // SAFETY: the caller of `new` keeps the context current.
            unsafe { pages.keep(&self.gl, 1) };
        }
        self.target(None, [x, y, w, h], painter.over_all);
        if let Some(waves) = &painter.waves {
            // A page without its wallpaper is better than none.
            if let Err(problem) = self.waves(waves) {
                self.problem = Some(problem);
            }
        }
        for scene in painter.scene.iter().chain(&painter.leaving) {
            if let Err(problem) = self.scene(scene, painter.size) {
                self.problem = Some(problem);
            }
        }
        self.settling = false;
        if let Some(paper) = &painter.paper {
            if let Err(problem) = self.paper(paper, painter.size) {
                self.problem = Some(problem);
            }
        }
        match passage {
            Some((pages, passage)) => self.compose(pages, passage, (x, y)),
            None => self.page(&painter.shown(), x, y)?,
        }
        Ok(())
    }
}
