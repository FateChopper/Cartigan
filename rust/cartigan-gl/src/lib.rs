//! OpenGL ES 3 and WebGL 2 renderer. Each screen has its own renderer and context.
//!
//! A frame is a few draw calls: the wallpaper, what is behind the objects, every plane of
//! every object, what is in front of them, and one more for every character.

mod cost;
mod figure;
mod paper;
mod passage;
mod places;
mod replicas;
mod shells;
mod solid;
mod uploads;

use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use cartigan_ui::art::Image;
use cartigan_ui::paint::{
    ART_ATLAS, ART_CELL, Body, CELL_STEPS, COAT, FLOOR, Frame, GAP, GLYPH_ATLAS, Ground, Kind,
    LAYER_ART, LAYER_FILL, LAYER_GLYPHS, LAYER_PICTURE, Matter, PAGE_SLOT, PICTURES, Painter, Quad,
    SLAB, Sprite, Upload, WELL,
};
use cartigan_ui::paper::Paper;
use cartigan_ui::passage::Passage;
use cartigan_ui::replica::Replica;
use cartigan_ui::skin::{self, PAGE_WIDTH};
use glow::HasContext;

use crate::cost::Clock;
use crate::figure::Figures;
use crate::passage::Pages;
use crate::places::Places;
use crate::replicas::{Draw, Replicas};
use crate::shells::Shells;
use crate::uploads::{AGAIN, Pending};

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
    float grow = a_shape.w == 0.0 ? a_shape.y + 1.0 : (a_shape.w == 3.0 || a_shape.w >= 8.0 ? 1.0 : 0.0);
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
uniform highp vec2 u_size;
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
// A long piece of the same glass. `d` is how far inside its edge a place is, below 0, and `round` how
// wide the edge bends. The light stays above and below the words.
vec4 plate(highp vec2 local, highp vec2 half_size, highp float d, highp float round, vec4 tint, float calm) {
    highp vec2 p = local / half_size;
    float e = clamp(1.0 + d / round, 0.0, 1.0);
    float rim = pow(1.0 - sqrt(max(1.0 - e * e, 0.0)), 2.4);
    vec3 pale = mix(tint.rgb, vec3(1.0), 0.62);
    vec3 c = mix(tint.rgb, pale, calm * (0.05 - 0.09 * p.y));
    c = mix(c, pale, 0.5 * calm * max(p.y, 0.0) * smoothstep(0.4, 1.0, e));
    vec3 film = 0.5 + 0.5 * cos(6.2832 * (vec3(0.0, 0.33, 0.67) + 1.5 * e + 0.35 * p.x - 0.3 * p.y));
    c += (film - 0.4) * 0.12 * calm * smoothstep(0.6, 0.97, e);
    c = mix(c, vec3(1.0), rim * (0.6 - 0.12 * p.y));
    float sheen = smoothstep(0.0, 0.08, 0.86 - e) * (1.0 - smoothstep(-0.86, -0.3, p.y));
    c = mix(c, mix(pale, vec3(1.0), 0.4), 0.3 * calm * sheen);
    // The lamp and its echo, where the ends of the piece bend like a ball.
    highp vec2 corner = half_size - round;
    highp vec2 lamp = (local + corner) / round - vec2(-0.46, -0.54);
    lamp = vec2(0.78 * lamp.x - 0.63 * lamp.y, 0.63 * lamp.x + 0.78 * lamp.y) / vec2(0.19, 0.07);
    highp vec2 echo = ((local - corner) / round - vec2(0.52, 0.56)) / 0.065;
    float spark = 0.9 - 0.9 * smoothstep(0.7, 1.3, length(lamp));
    spark += 0.6 - 0.6 * smoothstep(0.5, 1.4, length(echo));
    c = mix(c, vec3(1.0), spark * calm);
    float solid = max(max(0.8 * rim, 0.3 * sheen * calm), spark * calm);
    return vec4(clamp(c, 0.0, 1.0), mix(tint.a, 1.0, solid));
}
highp float dots(highp vec2 p) { p = fract(p * vec2(0.1031, 0.1030)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.x); }
highp float cloth(highp vec2 p) {
    highp vec2 i = floor(p), f = p - i; f = f * f * (3.0 - 2.0 * f);
    return mix(mix(dots(i), dots(i + vec2(1.0, 0.0)), f.x), mix(dots(i + vec2(0.0, 1.0)), dots(i + vec2(1.0)), f.x), f.y);
}
// A sheet of colored paper that scissors cut. A sticker has a pale edge all around.
vec4 sheet(vec4 tint, highp float thick, bool seal) {
    // Corners are a few straight cuts, and no cut is quite straight.
    highp vec2 q = abs(v_local) - v_half + v_shape.x, m = max(q, 0.0);
    highp float around = max(max(m.x, m.y), max(0.9239 * m.x + 0.3827 * m.y, 0.3827 * m.x + 0.9239 * m.y));
    highp float d = around + min(max(q.x, q.y), 0.0) - v_shape.x;
    highp vec2 at = v_local + v_half;
    highp float unit = max(u_size.y / 1080.0, 0.5);
    d += (cloth(at / (58.0 * unit)) - 0.5) * 0.9 * thick;
    highp vec2 up = vec2(dFdx(d), dFdy(d));
    vec3 c = tint.rgb;
    float light = dot(c, vec3(0.3, 0.6, 0.1));
    if (seal) {
        highp float rim = 0.085 * v_half.x * 2.0;
        float pale = clamp(d + rim + 0.5, 0.0, 1.0);
        // The colored paper lies on the pale one, so its edge has a shadow.
        float fall = pale * exp(-max(d + rim, 0.0) / (0.45 * rim)) * clamp(v_local.y / v_half.y + 0.6, 0.0, 1.0);
        c = mix(c, vec3(1.0, 0.975, 0.93) * (1.0 - 0.34 * fall), pale);
        c += 0.10 * (1.0 - pale) * exp(-abs(d + rim + thick) / thick) * clamp(-v_local.y / v_half.y, 0.0, 1.0);
    }
    // Fibers, and the light on the upper edge of the sheet.
    float fiber = cloth(at / vec2(1.4, 4.6) / unit + 7.0) + cloth(at.yx / vec2(1.7, 5.3) / unit) - 1.0;
    float pulp = cloth(at / (64.0 * unit)) - 0.5;
    c *= 1.0 + (0.014 + 0.026 * (1.0 - light)) * fiber + 0.030 * pulp;
    float edge = clamp(1.0 + d / (1.6 * thick), 0.0, 1.0) * dot(normalize(up + 1e-5), vec2(-0.45, 0.89));
    c += edge * (edge > 0.0 ? 0.22 : 0.10) * mix(1.0, 0.5, light);
    return vec4(clamp(c, 0.0, 1.0), tint.a * clamp(0.5 - d, 0.0, 1.0));
}
// How far a place is from the edge of the rounded shape, below 0 inside.
highp float edge() {
    highp vec2 q = abs(v_local) - v_half + v_shape.x;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - v_shape.x;
}
// Light times its cover. A pinch of noise hides banding in dark gradients.
vec4 grain(vec3 c, float a) {
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    return vec4(c * a + noise / 255.0 * a, a);
}
void main() {
    if (v_shape.z == 8.0) {
        float cover = clamp(v_half.x - length(v_local) + 0.5, 0.0, 1.0);
        vec4 c = bubble(v_local / v_half.x, v_color, v_shape.y);
        c.a *= cover;
        color = vec4(c.rgb * c.a, c.a);
        return;
    }
    if (v_shape.z == 9.0) {
        // On its own way out, so that nothing else pays for it.
        highp float d = edge();
        vec4 c = plate(v_local, v_half, d, v_shape.x, v_color, v_shape.y);
        color = grain(c.rgb, c.a * clamp(0.5 - d, 0.0, 1.0));
        return;
    }
    if (v_shape.z >= 10.0) {
        vec4 c = sheet(v_color, v_shape.y, v_shape.z > 10.5);
        color = grain(c.rgb, c.a);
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
    highp float d = edge();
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
    color = grain(c.rgb, c.a * cover);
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
uniform vec2 u_flip;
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
    if (u_flip.x > 0.5) {
        // Upside down below the ground.
        float w = gl_Position.w, unit = 2.0 * a_eye.w / u_size.y;
        gl_Position.y = 2.0 * w - gl_Position.y + 2.0 * unit * (a_eye.y - u_flip.y - a_eye.y * w);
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
    highp vec3 lean = vec3(0.0);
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
        if (v_info.y < -2.5) {
            // Out of focus.
            dx *= 7.0; dy *= 7.0;
            c = 0.4 * look(layer, uv) + 0.15 * (look(layer, uv + 0.6 * dx) + look(layer, uv - 0.6 * dx) + look(layer, uv + 0.6 * dy) + look(layer, uv - 0.6 * dy));
        } else if (v_info.y < -1.5) {
            // Which way its round edges face.
            highp vec2 to = vec2(1.3 * v_to.x, 0.0);
            dx *= 1.6; dy *= 1.6;
            highp vec2 g = vec2(look(layer, uv + to).a - look(layer, uv - to).a, look(layer, uv + to.yx).a - look(layer, uv - to.yx).a);
            lean = -0.95 * (v_edge.xyz * g.x + cross(v_face.xyz, v_edge.xyz) * g.y);
        }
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
    highp float sun = 1.0, air = v_info.y < -1.5 && v_info.y > -2.5 ? 1.3 : 1.0;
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
        highp vec3 n = normalize(v_face.xyz + lean), v = normalize(v_eye);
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

/// The player's own picture behind everything.
struct Backdrop {
    program: glow::Program,
    place: Option<glow::UniformLocation>,
    sky: Option<glow::UniformLocation>,
    look: Option<glow::UniformLocation>,
    limits: Option<glow::UniformLocation>,
    tint: Option<glow::UniformLocation>,
    texture: glow::Texture,
    /// Weak, because the texture is all that it takes from then on.
    image: Weak<Image>,
    /// Frames since the picture was uploaded, for [`AGAIN`].
    frames: u32,
}

/// The light of the objects, following the tint of the hour, but less.
fn lit_by(studio: &cartigan_ui::paint::Studio, tint: [f32; 3]) -> [[f32; 3]; 4] {
    let light = cartigan_ui::daynight::light(tint);
    studio.light.map(|lamp| std::array::from_fn(|i| lamp[i] * light[i]))
}

pub struct Renderer {
    gl: glow::Context,
    /// The live wallpapers.
    places: Places,
    /// The machines with a mesh of their own.
    replicas: Replicas,
    /// The cartridges and cards.
    shells: Shells,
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
    /// The ground of the last frame, with the time of its waves, if it mirrored something.
    mirrored: Option<(Ground, f32)>,
    /// A game wants the memory, or did until this frame.
    rests: bool,
    /// There was no memory to get ready for a screen of this size.
    lacks: (i32, i32),
    /// Runs while someone wants to know. `Some(None)` where the driver can't tell.
    clock: Option<Option<Clock>>,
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
    pending: Pending,
    /// How many samples a texture may take along a steep surface.
    sharp: f32,
    solid_vao: glow::VertexArray,
    body_buffer: glow::Buffer,
    /// As in [`solid::Mesh::from`].
    solid_from: [i32; 6],
    plane_vao: glow::VertexArray,
    plane_buffer: glow::Buffer,
    figures: Figures,
    /// Skin pages, glyphs, small pictures and large pictures, in the order of the layers.
    layers: Vec<glow::Texture>,
}

/// Where a shader takes the light from.
struct LightPlaces {
    size: Option<glow::UniformLocation>,
    studio: Option<glow::UniformLocation>,
    /// Whether it is upside down, and the height of the ground.
    flip: Option<glow::UniformLocation>,
    /// Whether there is a picture of the wallpaper to mirror.
    world: Option<glow::UniformLocation>,
}

impl LightPlaces {
    fn of(gl: &glow::Context, program: glow::Program) -> Self {
        // SAFETY: the caller made the program on this context.
        let find = |name| unsafe { gl.get_uniform_location(program, name) };
        Self {
            size: find("u_size"),
            studio: find("u_studio"),
            flip: find("u_flip"),
            world: find("u_world_"),
        }
    }
}

/// The texture unit with the small picture of the wallpaper.
const WORLD_UNIT: u32 = LAYER_FILL as u32 + 1;

/// The programs that share their light.
struct Lit {
    plane: (glow::Program, LightPlaces),
    solid: (glow::Program, LightPlaces),
    /// The same for shells, which have meshes of their own.
    shell: (glow::Program, LightPlaces),
    /// The parts of folders. Where a chip refuses it, only those are missing.
    fold: Option<(glow::Program, LightPlaces)>,
    refused: Option<String>,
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
            // Between two steps, the sharper one counts more, as for everything that is flat.
            format!("textureGrad(u_layer{i}, uv, 0.7071 * dx, 0.7071 * dy)")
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
            .replace("LIGHT\n", &places::unix(solid::LIGHT))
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
            .replace("CARD", &matter(Matter::Paper))
            .replace("WELL", &format!("{WELL:.2}"))
            .replace("GAP", &format!("{GAP:.2}"))
            .replace("SLAB", &format!("{SLAB:.1}"))
            .replace("COAT", &format!("{COAT:.1}"))
            .replace("FLOOR", &format!("{FLOOR:.1}"))
    };
    unsafe {
        let plane = program(gl, PLANE_VS, &fill(PLANE_FS))?;
        let solid = program(gl, &fill(solid::VERTEX), &fill(solid::FRAGMENT))?;
        let own = |source: &str| {
            fill(source).replacen("#version 300 es\n", "#version 300 es\n#define SHELL\n", 1)
        };
        let shell = program(gl, &own(solid::VERTEX), &own(solid::FRAGMENT))?;
        let varnish = places::unix(include_str!("../replicas/fold.frag")).replacen(
            "LIGHT\n",
            &places::unix(solid::LIGHT),
            1,
        );
        let fold = program(gl, include_str!("../replicas/fold.vert"), &varnish);
        let refused = fold.as_ref().err().cloned();
        let fold = fold.ok();
        for program in [plane, solid, shell].into_iter().chain(fold) {
            gl.use_program(Some(program));
            for unit in 0..LAYER_FILL {
                let name = gl.get_uniform_location(program, &format!("u_layer{unit}"));
                gl.uniform_1_i32(name.as_ref(), unit as i32);
            }
            let name = gl.get_uniform_location(program, "u_grain");
            gl.uniform_1_i32(name.as_ref(), LAYER_FILL as i32);
            let name = gl.get_uniform_location(program, "u_world");
            gl.uniform_1_i32(name.as_ref(), WORLD_UNIT as i32);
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
            shell: (shell, LightPlaces::of(gl, shell)),
            refused,
            fold: fold.map(|fold| (fold, LightPlaces::of(gl, fold))),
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

impl Renderer {
    /// Prepares shaders, buffers and textures. `art_rows` is [`Painter::art_rows`] of the painter
    /// that it will draw.
    ///
    /// # Safety
    /// The context must be current on this thread for as long as the renderer is used.
    pub unsafe fn new(gl: glow::Context, art_rows: u32) -> Result<Self, String> {
        unsafe {
            let sprite_program = program(&gl, SPRITE_VS, SPRITE_FS)?;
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
                Ok(mut lit) => {
                    let refused = lit.refused.take();
                    (Some(lit), refused)
                }
                Err(problem) => (None, Some(problem)),
            };
            let sharp = if gl
                .supported_extensions()
                .iter()
                .any(|name| name.ends_with("EXT_texture_filter_anisotropic"))
            {
                gl.get_parameter_f32(MOST_ANISOTROPY).clamp(1.0, SHARP)
            } else {
                1.0
            };
            Ok(Self {
                places: Places::default(),
                replicas: Replicas::default(),
                shells: Shells::default(),
                backdrop: None,
                settling: false,
                passage_corner: gl.get_uniform_location(passage_program, "u_corner"),
                passage_places: passage::NAMES
                    .map(|name| gl.get_uniform_location(passage_program, name)),
                passage_program,
                pages: None,
                passing: None,
                mirrored: None,
                rests: true,
                lacks: (0, 0),
                clock: None,
                sprite_size: gl.get_uniform_location(sprite_program, "u_size"),
                sprite_program,
                empty_vao: gl.create_vertex_array()?,
                sprite_vao,
                sprite_buffer,
                capacity: 0,
                lit,
                problem,
                pending: Pending::default(),
                sharp,
                solid_vao,
                body_buffer,
                solid_from: mesh.from.map(|from| from as i32),
                plane_vao,
                plane_buffer,
                figures: Figures::new(&gl, sharp)?,
                layers,
                gl,
            })
        }
    }

    /// What the graphics chip calls itself.
    pub fn chip(&self) -> String {
        // SAFETY: the context is current wherever the renderer is used.
        unsafe { self.gl.get_parameter_string(glow::RENDERER) }
    }

    /// Starts to measure what the graphics chip does until [`Renderer::end_cost`], in this context
    /// by any renderer. Returns the seconds of frames before, as far as the chip told. Without `on`
    /// nothing is measured.
    pub fn costs(&mut self, on: bool) -> Vec<f32> {
        // SAFETY: the context is current wherever the renderer is used.
        unsafe {
            if !on {
                if let Some(clock) = self.clock.take().flatten() {
                    clock.delete(&self.gl);
                }
                return Vec::new();
            }
            let gl = &self.gl;
            let clock = self.clock.get_or_insert_with(|| Clock::new(gl));
            let Some(clock) = clock else { return Vec::new() };
            let known = clock.take(gl);
            clock.begin(gl);
            known
        }
    }

    pub fn end_cost(&mut self) {
        if let Some(Some(clock)) = &mut self.clock {
            // SAFETY: as above.
            unsafe { clock.end(&self.gl) };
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
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.layers[*page]));
                    skin::visit_strips(*page, |height, y, pixels| {
                        if y == 0 {
                            // Allocate once before filling consecutive full-width rows.
                            gl.tex_image_2d(
                                glow::TEXTURE_2D,
                                0,
                                glow::RGBA8 as i32,
                                PAGE_WIDTH as i32,
                                height as i32,
                                0,
                                glow::RGBA,
                                glow::UNSIGNED_BYTE,
                                glow::PixelUnpackData::Slice(None),
                            );
                        }
                        let rows = pixels.len() as u32 / (4 * PAGE_WIDTH);
                        part(0, 0, y, PAGE_WIDTH, rows, glow::RGBA, pixels);
                    });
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
        let clip = painter.quad_clip;
        let bottom = painter.size.1 - clip.y - clip.h;
        // SAFETY: plain state changes.
        unsafe {
            let (w, h) = (clip.w as i32, clip.h as i32);
            self.gl.scissor(x + clip.x as i32, y + bottom as i32, w, h);
            self.solids(painter, None);
            self.gl.scissor(x, y, painter.size.0 as i32, painter.size.1 as i32);
        }
    }

    /// The same without its frame, or upside down below the ground at this height.
    ///
    /// # Safety
    /// The context must be current on this thread.
    unsafe fn solids(&self, painter: &Frame, flip: Option<f32>) {
        if painter.runs.is_empty() {
            return;
        }
        let Some(lit) = &self.lit else { return };
        let gl = &self.gl;
        // SAFETY: the buffers hold every quad and body that the runs name.
        unsafe {
            for (unit, layer) in self.layers.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*layer));
            }
            gl.active_texture(glow::TEXTURE0 + LAYER_FILL as u32);
            gl.bind_texture(glow::TEXTURE_2D, Some(lit.grain));
            let world = self.replicas.world();
            gl.active_texture(glow::TEXTURE0 + WORLD_UNIT);
            gl.bind_texture(glow::TEXTURE_2D, world);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            // Upside down, what was the front of a triangle runs the other way.
            gl.cull_face(if flip.is_some() { glow::FRONT } else { glow::BACK });
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            let programs =
                [Some(&lit.plane), Some(&lit.solid), Some(&lit.shell), lit.fold.as_ref()];
            for (program, places) in programs.into_iter().flatten() {
                gl.use_program(Some(*program));
                gl.uniform_2_f32(places.size.as_ref(), painter.size.0, painter.size.1);
                let studio = lit_by(&painter.studio, painter.tint);
                gl.uniform_3_f32_slice(places.studio.as_ref(), studio.as_flattened());
                let turned = f32::from(u8::from(flip.is_some()));
                gl.uniform_2_f32(places.flip.as_ref(), turned, flip.unwrap_or(0.0));
                gl.uniform_1_f32(places.world.as_ref(), f32::from(u8::from(world.is_some())));
            }
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.plane_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(painter.quads), glow::STREAM_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.body_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(painter.bodies), glow::STREAM_DRAW);
            for run in painter.runs {
                if flip.is_some() && matches!(run.kind, Kind::Replicas | Kind::Floor) {
                    continue;
                }
                if run.kind == Kind::Replicas {
                    let how = Draw {
                        size: painter.size,
                        studio: &lit_by(&painter.studio, painter.tint),
                        unit: LAYER_FILL as u32 + 1,
                        upside_down: false,
                    };
                    gl.enable(glow::CULL_FACE);
                    gl.disable(glow::BLEND);
                    for replica in &painter.replicas[run.from..run.to] {
                        self.replicas.draw(gl, replica, how);
                    }
                    gl.enable(glow::BLEND);
                    continue;
                }
                let shows = !run.blind;
                gl.color_mask(shows, shows, shows, shows);
                let planes = run.kind == Kind::Planes;
                let which = match run.kind {
                    Kind::Planes => 0,
                    Kind::Shells(..) => 2,
                    Kind::Folds(..) => 3,
                    _ => 1,
                };
                let Some((program, _)) = programs[which] else { continue };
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
                // The water blurs what is finer than that.
                let coarse = |small| small || flip.is_some();
                let own = match run.kind {
                    Kind::Shells(die, small) => Some(self.shells.bind(gl, die, coarse(small))),
                    Kind::Folds(fold, small) => {
                        Some(self.shells.bind_fold(gl, fold, coarse(small)))
                    }
                    _ => None,
                };
                if let Some(own) = own {
                    let Some((first, many)) = own else { continue };
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.body_buffer));
                    self.point_at::<Body>(run.from, 3, 13);
                    gl.enable(glow::CULL_FACE);
                    let kind = glow::UNSIGNED_SHORT;
                    gl.draw_elements_instanced(glow::TRIANGLES, many, kind, 2 * first, count);
                    continue;
                }
                gl.bind_vertex_array(Some(self.solid_vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.body_buffer));
                self.point_at::<Body>(run.from, 3, 13);
                let [slab, disc, middle, small, small_disc, floor] = self.solid_from;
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
                    Kind::Small => (small, small_disc - small),
                    Kind::SmallDiscs => (small_disc, floor - small_disc),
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
            gl.color_mask(true, true, true, true);
            gl.disable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
        }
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
            gl.uniform_3_f32_slice(backdrop.tint.as_ref(), &self.places.tint);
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
            let program = program(gl, paper::VERTEX, paper::FRAGMENT)?;
            Ok(Backdrop {
                program,
                place: gl.get_uniform_location(program, "u_place"),
                sky: gl.get_uniform_location(program, "u_sky"),
                look: gl.get_uniform_location(program, "u_look"),
                texture: texture(gl, None)?,
                limits: gl.get_uniform_location(program, "u_limits"),
                tint: gl.get_uniform_location(program, "u_tint"),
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
        self.figures.draw(&self.gl, frame, (x, y))?;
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
        self.figures.shade(&self.gl, &last).ok()?;
        let canvas = self.pages.as_ref()?.canvas;
        self.target(Some(canvas), [0, 0, size.0, size.1], false);
        match self.passing {
            // The pictures of the passage that this one cuts short are still there.
            Some(passage) => self.compose(self.pages.as_ref()?, &passage, (0, 0)),
            None => {
                // What is under the page goes with it.
                self.lay(self.mirrored, last.size);
                self.page(&last, 0, 0).ok()?;
            }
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

    /// Uploads one thing that no frame shows yet. It isn't kept for sending it again.
    pub fn send_ahead(&self, upload: &Upload) {
        self.upload(upload);
        // SAFETY: the caller of `new` keeps the context current.
        unsafe { self.gl.flush() };
    }

    /// Uploads what is new, and what is due to be sent again.
    fn send(&mut self, uploads: &mut Vec<Upload>, mut timing: Option<&mut Duration>) {
        // Until a character is drawn.
        self.figures.fresh = false;
        let mut pending = std::mem::take(&mut self.pending);
        let any = pending.send(uploads, |item| {
            if let Some(total) = timing.as_deref_mut().filter(|_| uploads::is_picture(item)) {
                let start = Instant::now();
                self.upload(item);
                *total += start.elapsed();
            } else {
                self.upload(item);
            }
        });
        self.pending = pending;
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
        !self.pending.is_empty() || self.figures.fresh || self.settling || self.places.settling
    }

    /// What went wrong since the last call.
    pub fn take_problem(&mut self) -> Option<String> {
        self.problem.take()
    }

    /// Draws a finished painter into a part of the screen. `x` and `y` count from the lower left
    /// corner.
    pub fn draw(&mut self, painter: &mut Painter, x: i32, y: i32) -> Result<(), String> {
        self.draw_timed(painter, x, y, None)
    }

    /// Optionally add the elapsed time spent submitting full-size pictures, including repeats
    /// and mipmap requests. The driver can finish later. Never wait for the GPU here.
    pub fn draw_timed(
        &mut self,
        painter: &mut Painter,
        x: i32,
        y: i32,
        timing: Option<&mut Duration>,
    ) -> Result<(), String> {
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
        self.send(&mut painter.uploads, timing);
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
        // The lower screen never has a machine.
        let machines = painter.scene.is_none_or(|scene| !scene.lower);
        if std::mem::take(&mut self.rests) {
            return drawn;
        }
        if self.pages.is_none() && self.lacks != size {
            self.prepare(size, machines);
        } else if machines && self.passing.is_none() && self.pages.is_some() {
            // It was the lower one until the screens changed places.
            // SAFETY: the caller of `new` keeps the context current.
            if let Err(problem) = unsafe { self.replicas.prepare(&self.gl) } {
                self.problem = Some(problem);
            }
        }
        drawn
    }

    /// Gets everything for a passage while nothing moves, because making it takes longer than a
    /// frame. Drivers finish a shader only when it draws for the first time.
    fn prepare(&mut self, size: (i32, i32), machines: bool) {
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
        // Their shaders take longer than a frame too. Without them a machine doesn't show.
        // SAFETY: as above.
        if machines && let Err(problem) = unsafe { self.replicas.prepare(&self.gl) } {
            self.problem = Some(problem);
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
        self.figures.shade(&self.gl, &painter.shown())?;
        let scenes = || {
            let older = painter.leaving.iter();
            painter.scene.iter().chain(older.flatten()).chain(&painter.room)
        };
        self.places.settling = false;
        self.places.tint = painter.tint;
        for scene in scenes() {
            // A page without its wallpaper is better than none.
            // SAFETY: the caller of `new` keeps the context current.
            if let Err(problem) = unsafe { self.places.before(&self.gl, scene, painter.size) } {
                self.problem = Some(problem);
            }
        }
        self.replicas.around = false;
        if let Some(replica) = painter.replicas.first()
            && let Err(problem) = self.surround(painter, replica)
        {
            // It still shows, but mirrors nothing.
            self.problem = Some(problem);
        }
        let ground = painter.ground.filter(|_| painter.replicas.is_empty());
        if let Some(ground) = ground
            && let Err(problem) = self.surround_folder(painter, ground)
        {
            self.problem = Some(problem);
        }
        let time = painter.scene.as_ref().map_or(0.0, |scene| scene.phase);
        self.mirrored = ground.filter(|ground| ground.mirror > 0.0).map(|ground| (ground, time));
        if let Some((pages, _)) = passage {
            self.target(Some(pages.canvas), [0, 0, w, h], false);
            self.lay(self.mirrored, painter.size);
            self.page(&painter.shown(), 0, 0)?;
            // SAFETY: the caller of `new` keeps the context current.
            unsafe { pages.keep(&self.gl, 1) };
        }
        self.target(None, [x, y, w, h], painter.over_all);
        for scene in scenes() {
            // SAFETY: as above.
            if let Err(problem) = unsafe { self.places.draw(&self.gl, scene, painter.size) } {
                self.problem = Some(problem);
            }
        }
        // SAFETY: as above.
        unsafe { self.places.after(&self.gl) };
        self.settling = false;
        if let Some(paper) = &painter.paper {
            if let Err(problem) = self.paper(paper, painter.size) {
                self.problem = Some(problem);
            }
        }
        if let Some(replica) = painter.replicas.first() {
            let ground = Ground {
                floor: replica.floor,
                scale: replica.eye[3],
                mirror: replica.mirror,
                shade: replica.shade,
                span: [0.0, painter.size.0 / replica.eye[3]],
            };
            self.lay(Some((ground, time)), painter.size);
        }
        if passage.is_none() {
            self.lay(self.mirrored, painter.size);
        }
        match passage {
            Some((pages, passage)) => self.compose(pages, passage, (x, y)),
            None => self.page(&painter.shown(), x, y)?,
        }
        // SAFETY: as above.
        unsafe {
            self.replicas.after(&self.gl);
            self.settling |= self.shells.after(&self.gl);
        }
        Ok(())
    }

    /// Puts the mirror image on the ground, if there is one.
    fn lay(&self, ground: Option<(Ground, f32)>, size: (f32, f32)) {
        if let Some((ground, time)) = ground {
            // SAFETY: the caller of `new` keeps the context current.
            unsafe { self.replicas.lay(&self.gl, ground, size, time) };
        }
    }

    /// Gets what a folder mirrors, and its own mirror image on the ground.
    fn surround_folder(&mut self, painter: &Painter, ground: Ground) -> Result<(), String> {
        // SAFETY: the caller of `new` keeps the context current.
        unsafe {
            self.around(painter)?;
            if ground.mirror > 0.0 && self.replicas.is_ready() {
                self.replicas.begin_mirror(&self.gl, painter.size)?;
                self.replicas.only(&self.gl, ground, painter.size);
                self.solids(&painter.shown(), Some(ground.floor));
                self.gl.disable(glow::SCISSOR_TEST);
            }
        }
        Ok(())
    }

    /// Draws the wallpaper into a small picture, for what mirrors it.
    ///
    /// # Safety
    /// The context must be current on this thread.
    unsafe fn around(&mut self, painter: &Painter) -> Result<(), String> {
        unsafe {
            let size = self.replicas.begin_world(&self.gl)?;
            self.places.tint = painter.tint;
            match (&painter.paper, &painter.scene) {
                (Some(paper), _) => self.paper(paper, size)?,
                (None, Some(scene)) => self.places.glimpse(&self.gl, scene, size)?,
                (None, None) => {}
            }
            if painter.has_wallpaper() {
                self.replicas.end_world(&self.gl);
            }
        }
        Ok(())
    }

    /// Gets what a machine mirrors, and its own mirror image on the ground.
    fn surround(&mut self, painter: &Painter, replica: &Replica) -> Result<(), String> {
        // SAFETY: the caller of `new` keeps the context current.
        unsafe {
            self.replicas.prepare(&self.gl)?;
            self.replicas.gather(&self.gl, replica.make)?;
            self.around(painter)?;
            if replica.mirror > 0.0 {
                let Some(lit) = &self.lit else { return Ok(()) };
                for (unit, layer) in self.layers.iter().enumerate() {
                    self.gl.active_texture(glow::TEXTURE0 + unit as u32);
                    self.gl.bind_texture(glow::TEXTURE_2D, Some(*layer));
                }
                self.gl.active_texture(glow::TEXTURE0 + LAYER_FILL as u32);
                self.gl.bind_texture(glow::TEXTURE_2D, Some(lit.grain));
                let how = Draw {
                    size: painter.size,
                    studio: &lit_by(&painter.studio, painter.tint),
                    unit: LAYER_FILL as u32 + 1,
                    upside_down: true,
                };
                self.replicas.reflect(&self.gl, replica, how)?;
            }
        }
        Ok(())
    }
}
