//! The meshes of solid parts, and the light on them.

/// A corner of a mesh. The shader puts it in place, so every size shares the same mesh.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corner {
    /// Which round corner it belongs to, from -1 to 1, and the way out of it.
    ring: [f32; 4],
    /// The way it faces there, how far it is from the outline and how deep, in rolls of the edge.
    turn: [f32; 4],
    /// How much it faces to the side and to the front, 1 at the back, and 1 at the hole.
    roll: [f32; 4],
}

/// How many corners of triangles the floor has, at the end of the mesh.
pub const FLOOR: i32 = 6;

pub struct Mesh {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u16>,
    /// Where the triangles of the slab, the disc, the coarser slabs, the coarser disc and the floor
    /// begin.
    pub from: [usize; 6],
}

/// How round a corner is. 2 is a circle. A little more bends without a visible beginning.
const ROUND: f32 = 2.5;

/// Place and direction on a rounded corner, from 0 to a quarter turn.
fn bend(t: f32) -> ([f32; 2], [f32; 2]) {
    let (sin, cos) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
    let at = [cos, sin].map(|v| v.max(0.0).powf(2.0 / ROUND));
    let face = [cos, sin].map(|v| v.max(0.0).powf(2.0 - 2.0 / ROUND));
    let long = face[0].hypot(face[1]);
    (at, face.map(|v| v / long))
}

pub fn mesh() -> Mesh {
    let slab = |turns: usize| {
        let mut ring = Vec::new();
        for corner in 0..4 {
            let (sx, sy) = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)][corner];
            for step in 0..=turns {
                // Clockwise on the screen, where down is up.
                let t = step as f32 / turns as f32;
                let (at, face) = bend(if corner % 2 == 0 { 1.0 - t } else { t });
                ring.push(([sx, sy, at[0] * sx, at[1] * sy], [face[0] * sx, face[1] * sy]));
            }
        }
        ring
    };
    let disc = |around: usize| -> Vec<_> {
        let turn = |step: usize| (step as f32 / around as f32 * std::f32::consts::TAU).sin_cos();
        (0..around).map(turn).map(|(sin, cos)| ([0.0, 0.0, cos, sin], [cos, sin])).collect()
    };
    let mut mesh = Mesh { corners: Vec::new(), triangles: Vec::new(), from: [0; 6] };
    let kinds = [
        (slab(20), 10, false),
        (disc(128), 5, true),
        (slab(10), 5, false),
        (slab(5), 3, false),
        (disc(64), 3, true),
    ];
    for (kind, (ring, rolls, hole)) in kinds.into_iter().enumerate() {
        mesh.from[kind] = mesh.triangles.len();
        let first = mesh.corners.len();
        let mut rows = Vec::new();
        for back in [false, true] {
            for step in 0..=rolls {
                let step = if back { rolls - step } else { step };
                let ([deep, out], [facing, side]) = bend(step as f32 / rolls as f32);
                let facing = if back { -facing } else { facing };
                rows.push((
                    [1.0 - out, 1.0 - deep],
                    [side, facing, f32::from(u8::from(back)), 0.0],
                ));
            }
        }
        if hole {
            // Around the back to the hole, and through it to the front.
            rows.push(([0.0, 0.0], [0.0, -1.0, 1.0, 1.0]));
            rows.push(([0.0, 0.0], [-1.0, 0.0, 1.0, 1.0]));
            rows.push(([0.0, 0.0], [-1.0, 0.0, 0.0, 1.0]));
            rows.push(([0.0, 0.0], [0.0, 1.0, 0.0, 1.0]));
        }
        for ([inset, deep], roll) in &rows {
            for (ring, face) in &ring {
                mesh.corners.push(Corner {
                    ring: *ring,
                    turn: [face[0], face[1], *inset, *deep],
                    roll: *roll,
                });
            }
        }
        let many = ring.len();
        let at = |row: usize, step: usize| (first + row * many + step % many) as u16;
        let last = rows.len() - 1;
        let pairs = (0..last).map(|row| (row, row + 1)).chain(hole.then_some((last, 0)));
        for (a, b) in pairs {
            for step in 0..many {
                let next = step + 1;
                mesh.triangles.extend([at(a, step), at(a, next), at(b, step)]);
                mesh.triangles.extend([at(b, step), at(a, next), at(b, next)]);
            }
        }
        if !hole {
            // The flat sides, as strips between the left and the right.
            for (row, back) in [(0, false), (last, true)] {
                for step in 0..many / 2 - 1 {
                    let (r0, r1) = (at(row, step), at(row, step + 1));
                    let (l0, l1) = (at(row, many - 1 - step), at(row, many - 2 - step));
                    if back {
                        mesh.triangles.extend([l0, r0, r1, l0, r1, l1]);
                    } else {
                        mesh.triangles.extend([l0, r1, r0, l0, l1, r1]);
                    }
                }
            }
        }
    }
    mesh.from[5] = mesh.triangles.len();
    // Four corners for the floor.
    let first = mesh.corners.len() as u16;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        mesh.corners.push(Corner { ring: [0.0, 0.0, x, y], turn: [0.0; 4], roll: [0.0; 4] });
    }
    mesh.triangles.extend([0, 1, 2, 2, 1, 3].map(|corner| first + corner));
    mesh
}

/// How wide the texture of the grain is, in pixels.
pub const GRAIN: usize = 512;

/// Noise from 0 to 1 that repeats after `many` cells.
fn noise(x: f32, y: f32, many: u32, seed: u32) -> f32 {
    let dice = |x: u32, y: u32| {
        let mut h = (x % many)
            .wrapping_mul(0x9e37_79b1)
            .wrapping_add((y % many).wrapping_mul(0x85eb_ca77))
            .wrapping_add(seed.wrapping_mul(0xc2b2_ae3d));
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
        ((h ^ (h >> 15)) & 0xffff) as f32 / 65535.0
    };
    let (cx, cy) = (x as u32, y as u32);
    let [tx, ty] = [x.fract(), y.fract()].map(|t| t * t * (3.0 - 2.0 * t));
    let row = |cy: u32| dice(cx, cy) * (1.0 - tx) + dice(cx + 1, cy) * tx;
    row(cy) * (1.0 - ty) + row(cy + 1) * ty
}

/// The fine relief that a mold leaves in plastic. It repeats without an edge. Red and green are how
/// much the surface leans to the side and down, and blue is how high it is.
pub fn grain() -> Vec<u8> {
    let side = GRAIN as f32;
    let mut high = Vec::with_capacity(GRAIN * GRAIN);
    for y in 0..GRAIN {
        for x in 0..GRAIN {
            let octave = |many: u32, seed| {
                let step = many as f32 / side;
                noise(x as f32 * step, y as f32 * step, many, seed)
            };
            high.push(0.62 * octave(220, 1) + 0.32 * octave(110, 2) + 0.06 * octave(24, 3));
        }
    }
    let mut pixels = Vec::with_capacity(4 * GRAIN * GRAIN);
    for y in 0..GRAIN {
        for x in 0..GRAIN {
            let at = |x: usize, y: usize| high[y % GRAIN * GRAIN + x % GRAIN];
            let lean = [at(x + GRAIN - 1, y) - at(x + 1, y), at(x, y + GRAIN - 1) - at(x, y + 1)];
            let to = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels.extend([to(0.5 + 2.2 * lean[0]), to(0.5 + 2.2 * lean[1]), to(at(x, y)), 255]);
        }
    }
    pixels
}

pub const VERTEX: &str = r"#version 300 es
precision highp float;
#ifdef SHELL
layout(location=0) in vec3 a_at;
layout(location=1) in vec2 a_way;
layout(location=2) in vec2 a_kind; // what it is made of, and how open it lies
flat out int v_kind;
out float v_open;
#else
layout(location=0) in vec4 a_ring;
layout(location=1) in vec4 a_turn;
layout(location=2) in vec4 a_roll;
#endif
layout(location=3) in vec4 a_row0;
layout(location=4) in vec4 a_row1;
layout(location=5) in vec4 a_row2;
layout(location=6) in vec4 a_eye;
layout(location=7) in vec4 a_size;
layout(location=8) in vec4 a_form;
layout(location=9) in vec4 a_color;
layout(location=10) in vec4 a_order;
layout(location=11) in vec4 a_look;
layout(location=12) in vec4 a_corners;
layout(location=13) in vec4 a_well;
layout(location=14) in vec4 a_ribs;
layout(location=15) in vec4 a_rear;
uniform vec2 u_size;
uniform vec2 u_flip;
out vec3 v_normal;
out vec3 v_eye;
// Place on the front, from its middle, how much it faces the front, and how far behind it is.
out vec4 v_own;
flat out vec4 v_color;
flat out vec4 v_form;
flat out vec4 v_size;
flat out vec3 v_x;
flat out vec3 v_y;
flat out vec4 v_look;
flat out vec4 v_well;
flat out vec4 v_ribs;
flat out vec4 v_rear;
void main() {
    vec2 half_ = a_size.xy * 0.5;
#ifdef SHELL
    // The mesh has its middle at zero, and its front to the player.
    vec3 own = a_at * 160.0, normal = vec3(a_way, 1.0 - abs(a_way.x) - abs(a_way.y));
    if (normal.z < 0.0) normal.xy = (1.0 - abs(normal.yx)) * vec2(normal.x >= 0.0 ? 1.0 : -1.0, normal.y >= 0.0 ? 1.0 : -1.0);
    normal = normalize(normal);
    v_kind = int(a_kind.x + 0.5);
    v_open = a_kind.y / 255.0;
    // A thinner one, as in a folder, keeps the relief of its front.
    float deep = 0.5 * a_form.x - own.z;
    if (deep > 4.0) deep = 4.0 + (deep - 4.0) * (a_size.z - 4.0) / (a_form.x - 4.0);
    vec3 at = vec3(own.xy + half_, -deep);
    v_own = vec4(own.xy, normal.z, -at.z);
    // Not quite flat, so that reflections have a shape.
    normal.xy += 0.1 * normal.z * normal.z * own.xy / half_;
#else
    float corner_ = a_ring.y < 0.0 ? (a_ring.x < 0.0 ? a_corners.x : a_corners.y)
                                   : (a_ring.x > 0.0 ? a_corners.z : a_corners.w);
    float radius = abs(corner_);
    vec2 ring = a_ring.zw, side = a_turn.xy;
    if (radius >= min(half_.x, half_.y) - 0.01) {
        // As round as it gets is a circle.
        ring = side = normalize(ring);
    }
    if (corner_ < 0.0) {
        // Cut off straight.
        ring /= abs(ring.x) + abs(ring.y);
        // Its ends belong to the walls beside it.
        if (min(abs(a_ring.z), abs(a_ring.w)) > 0.01) side = normalize(a_ring.xy);
    }
    vec3 at, normal;
    if (a_form.z >= FLOOR) {
        vec2 corner = a_ring.zw * a_size.x;
        at = vec3(corner.x, 0.0, corner.y);
        normal = vec3(0.0, -1.0, 0.0);
        v_own = vec4(corner, 0.0, 0.0);
    } else {
        vec2 out_ = ring * mix(radius - a_form.x * a_turn.z, a_form.w, a_roll.w);
        vec2 place = a_ring.xy * (half_ - radius) + out_;
        float deep = a_form.x * a_turn.w * (1.0 - a_roll.w);
        at = vec3(half_ + place, a_roll.z > 0.5 ? deep - a_size.z : -deep);
        normal = vec3(side * a_roll.x, a_roll.y);
        // Not quite flat, so that reflections have a shape.
        if (a_form.z == SLAB) normal.xy += 0.1 * a_roll.y * a_roll.y * place / half_;
        v_own = vec4(place, a_roll.y, -at.z);
        if (a_form.z == SLAB && (a_size.w != 0.0 || a_form.w > 0.0)) {
            // The front is smaller than the back, and leans.
            float front = 1.0 + at.z / a_size.z;
            at.xy -= place / half_ * a_form.w * front;
            float down = at.y / a_size.y;
            at.z -= front * (a_size.w > 0.0 ? a_size.w * (1.0 - down) : -a_size.w * down);
            normal.z += a_roll.x * a_form.w / a_size.z;
            normal.y -= max(a_roll.y, 0.0) * a_size.w / a_size.y;
        }
    }
#endif
    vec3 p = vec3(dot(a_row0, vec4(at, 1.0)), dot(a_row1, vec4(at, 1.0)), dot(a_row2, vec4(at, 1.0)));
    v_x = normalize(vec3(a_row0.x, a_row1.x, a_row2.x));
    v_y = normalize(vec3(a_row0.y, a_row1.y, a_row2.y));
    v_normal = vec3(dot(a_row0.xyz, normal), dot(a_row1.xyz, normal), dot(a_row2.xyz, normal));
    v_color = a_color;
    v_form = a_form;
    v_size = a_size;
    v_look = a_look;
    v_well = a_well;
    v_ribs = a_ribs;
    v_rear = a_rear;
    vec2 s = 2.0 * a_eye.w / u_size;
    if (a_eye.z > 0.0) {
        float w = max((a_eye.z - p.z) / a_eye.z, 0.05);
        // Upside down below the ground.
        float down = u_flip.x > 0.5 ? 2.0 * u_flip.y - p.y : p.y;
        gl_Position = vec4((p.x - a_eye.x + a_eye.x * w) * s.x - w,
                           w - (down - a_eye.y + a_eye.y * w) * s.y, 0.0, w);
        v_eye = a_eye.xyz - p;
    } else {
        gl_Position = vec4(p.x * s.x - 1.0, 1.0 - p.y * s.y, 0.0, 1.0);
        v_eye = vec3(0.0, 0.0, 1.0);
    }
    float near = clamp(p.z / a_order.z, -0.9, 0.9);
    gl_Position.z = a_order.x * gl_Position.w - a_order.y * (near + a_order.w * gl_Position.w);
}";

/// The light on a surface: from the whole page, and from two windows.
pub const LIGHT: &str = r"
// From above, from below, the window, and the lamp beside it.
uniform highp vec3 u_studio[4];
// A wide window above on the left, and a narrow one on the right.
const highp vec3 LAMP = vec3(-0.40, -0.66, 0.636);
const highp vec3 LAMP_X = vec3(0.846, 0.0, 0.532);
const highp vec3 LAMP_Y = vec3(-0.351, 0.751, 0.559);
const highp vec3 SIDE = vec3(0.86, -0.18, 0.478);

// How far a place is from the outline of a box with round corners.
highp float box(highp vec2 p, highp vec2 half_, highp float round_) {
    highp vec2 q = abs(p) - half_ + round_;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - round_;
}
highp float pane(highp vec2 p, highp vec2 half_, highp float soft) {
    highp vec2 q = abs(p) - half_ + 0.06;
    highp float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - 0.06;
    return smoothstep(soft, -soft, d);
}
// What there is to see in a direction. Rougher surfaces see it less sharply.
highp vec3 around(highp vec3 d, highp float rough) {
    highp float up = 0.5 - 0.5 * d.y;
    highp vec3 c = mix(u_studio[1] * 0.42, u_studio[0] * 0.62, smoothstep(0.2, 0.85, up));
    // The horizon glows a little.
    c += u_studio[0] * 0.16 * exp(-18.0 * (up - 0.5) * (up - 0.5));
    highp float soft = 0.05 + 0.9 * rough;
    highp float front = dot(d, LAMP);
    if (front > 0.05) {
        highp vec2 p = vec2(dot(d, LAMP_X), dot(d, LAMP_Y)) / front;
        c += u_studio[2] * (9.0 / (1.0 + 5.0 * rough)) * pane(p, vec2(0.46, 0.30), soft);
    }
    front = dot(d, SIDE);
    if (front > 0.05) {
        highp vec2 p = vec2(d.z * SIDE.x - d.x * SIDE.z, d.y + 0.18) / front;
        c += u_studio[3] * (4.2 / (1.0 + 4.0 * rough)) * pane(p, vec2(0.05, 0.62), soft);
    }
    return c;
}
// Light from the whole page, and from the window above, on a surface with nothing in the way.
highp vec3 ambient(highp vec3 n) {
    highp float up = 0.5 - 0.5 * n.y;
    return mix(u_studio[1] * 0.55, u_studio[0], up) * (0.40 + 0.12 * n.z);
}
highp float key(highp vec3 n) {
    highp float d = dot(n, LAMP) * 0.82 + 0.18;
    return max(d, 0.0) * 0.78;
}

highp vec3 daylight(highp vec3 n) {
    return ambient(n) + u_studio[2] * key(n);
}
highp float fresnel(highp float cosine) {
    highp float m = clamp(1.0 - cosine, 0.0, 1.0);
    highp float m2 = m * m;
    return 0.04 + 0.62 * m2 * m2 * m;
}
// Bright spots end softly, like on film.
highp vec3 film(highp vec3 c) {
    highp vec3 over = max(c - 0.72, 0.0);
    return sqrt(min(c, 0.72) + 0.28 * (1.0 - exp(-over / 0.28)));
}
";

pub const FRAGMENT: &str = r"#version 300 es
precision highp float;
precision highp int;
in vec3 v_normal;
in vec3 v_eye;
in vec4 v_own;
flat in vec4 v_color;
flat in vec4 v_form;
flat in vec4 v_size;
flat in vec3 v_x;
flat in vec3 v_y;
flat in vec4 v_look;
flat in vec4 v_well;
flat in vec4 v_ribs;
flat in vec4 v_rear;
#ifdef SHELL
flat in int v_kind;
in float v_open;
#endif
out vec4 color;
uniform highp sampler2D u_grain;
LIGHT
const highp float TAU = 6.2831853;
vec3 dice(vec2 cell) {
    vec3 p = fract(vec3(cell.xyx) * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yzz) * p.zyx);
}
float cloud(vec2 p) {
    vec2 cell = floor(p), t = fract(p);
    t = t * t * (3.0 - 2.0 * t);
    return mix(mix(dice(cell).x, dice(cell + vec2(1.0, 0.0)).x, t.x),
               mix(dice(cell + vec2(0.0, 1.0)).x, dice(cell + vec2(1.0)).x, t.x), t.y);
}
// The way out of a box from a place near its outline.
vec2 way(vec2 p, vec2 half_, float round_) {
    vec2 q = abs(p) - half_ + round_;
    vec2 g = min(q.x, q.y) > 0.0 ? normalize(q) : (q.x > q.y ? vec2(1.0, 0.0) : vec2(0.0, 1.0));
    return g * sign(p);
}
// A recess with upright walls. The eye sees its ground shifted, and its walls beside that. `n` is
// the surface around it.
void sink(vec4 hole, float deep, vec3 v, inout vec3 n, inout float sun, inout float air) {
    float round_ = min(v_look.z, min(hole.z, hole.w));
    vec2 p = v_own.xy - hole.xy;
    float d = box(p, hole.zw, round_);
    if (d > 1.6) return;
    if (d > 0.0) {
        // Its edge is a little round.
        vec2 g = way(p, hole.zw, round_);
        n = normalize(n - (v_x * g.x + v_y * g.y) * 0.9 * (1.0 - d / 1.6));
        return;
    }
    vec2 slant = vec2(dot(v, v_x), dot(v, v_y)) / max(dot(v, n), 0.04);
    vec2 q = p - slant * deep;
    float e = box(q, hole.zw, round_);
    if (e > 0.0) {
        float t = clamp(-d / max(e - d, 0.001), 0.0, 1.0);
        vec2 g = way(mix(p, q, t), hole.zw, round_);
        n = normalize(0.2 * n - v_x * g.x - v_y * g.y);
        air = mix(0.85, 0.5, t);
        return;
    }
    slant = vec2(dot(LAMP, v_x), dot(LAMP, v_y)) / max(dot(LAMP, n), 0.2);
    sun = smoothstep(1.0, -1.0, box(q + slant * deep, hole.zw, round_));
    air = mix(0.45, 1.0, smoothstep(0.0, 5.0, -e));
}
// The colors of light that the tracks of a disc throw back, for a difference in path.
vec3 rainbow(float path) {
    vec3 c = vec3(0.0);
    for (int order = 1; order <= 3; order++) {
        // Red, green and blue peak at their own wavelengths, in micrometers.
        vec3 x = (path / float(order) - vec3(0.63, 0.53, 0.46)) / vec3(0.055, 0.05, 0.045);
        c += exp(-x * x) / float(order);
    }
    return c;
}
// Light along the tracks, from both windows, in white and in colors.
vec3 tracks(vec3 n, vec3 v, float wide, float colors) {
    vec2 out_ = normalize(v_own.xy);
    vec3 radial = v_x * out_.x + v_y * out_.y;
    vec3 along = v_y * out_.x - v_x * out_.y;
    vec3 c = vec3(0.0);
    for (int i = 0; i < 2; i++) {
        vec3 l = i == 0 ? LAMP : SIDE;
        vec3 h = normalize(l + v);
        float t = dot(h, along);
        float streak = exp(-t * t / (wide * wide));
        float path = abs(dot(l + v, radial)) * 1.6;
        c += (i == 0 ? 1.0 : 0.6) * streak * mix(vec3(0.42), rainbow(path), colors);
    }
    return c * max(dot(n, LAMP), 0.0) * u_studio[2];
}
void main() {
    vec3 n = normalize(v_normal), v = normalize(v_eye);
    if (v_form.z == FLOOR) {
        // How far a point is from the outline of what stands here.
        float turn = v_form.x;
        vec2 p = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * v_own.xy;
        vec2 q = abs(p) - v_size.yz + 5.0;
        float away = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - 5.0;
        // Dark and sharp where it touches, and a soft shade from the light above around it.
        // Its lower corners are round, so towards its ends it is a little off the ground.
        float end = clamp((abs(p.x) - v_size.y) / max(v_form.w, 0.01) + 1.0, 0.0, 1.0);
        float gap = v_form.w * (1.0 - sqrt(1.0 - end * end));
        float lift = max(v_form.y, smoothstep(0.0, 26.0, gap));
        float touch = (1.0 - lift) * (1.0 - smoothstep(-6.0 - 30.0 * lift, 7.0 + 40.0 * lift, away));
        float shade = 1.0 - smoothstep(-20.0, 80.0, away);
        float a = (0.5 * touch + 0.34 * shade * shade) * v_color.a;
        color = vec4(vec3(0.0, 0.05, 0.08) * a, a);
        return;
    }
    bool front = v_own.z > 0.5;
    vec3 d = reflect(-v, n);
    float facing = max(dot(n, v), 0.0);
#ifndef SHELL
    if (v_form.z != SLAB) {
        float r = length(v_own.xy) / v_size.w;
        if (v_form.z == COAT) {
            if (!front) discard;
            bool print = r > 0.385 && r < 0.983;
            vec3 c = tracks(n, v, 0.13, print ? 0.25 : 0.9) * (print ? 0.2 : 0.75);
            c += fresnel(facing) * around(d, 0.06) * 0.8;
            c *= smoothstep(0.125, 0.14, r);
            color = vec4(sqrt(min(c, vec3(1.0))) * 0.0 + min(c, vec3(1.0)) * v_color.a, 0.0);
            return;
        }
        vec3 light = daylight(n);
        vec3 seen = around(d, 0.2);
        // Silver, that shows the page around it.
        vec3 silver = 0.5 * light + 0.45 * seen;
        float solid_ = 1.0;
        vec3 c = silver;
        float px = max(fwidth(r), 0.0005);
        if (!front) {
            // The side that is read, with the track that is written from the middle.
            if (v_own.z < -0.5) {
                float read = smoothstep(0.385, 0.385 + px, r);
                c = v_color.rgb * v_color.rgb
                  * (0.62 * silver + 1.7 * read * tracks(n, v, 0.34, 0.95));
                c += 0.12 * read * tracks(n, v, 0.2, 1.0);
                c += (0.04 + fresnel(facing)) * seen;
            }
        } else if (r > 0.36 && r < 0.385) {
            // The bare metal around the hub, where the number of the pressing stands.
            float turn = atan(v_own.y, v_own.x) / TAU;
            float code = step(0.45, dice(vec2(floor(turn * 260.0), 3.0)).x)
                       * step(abs(turn - 0.2), 0.11)
                       * smoothstep(0.367, 0.367 + px, r) * smoothstep(0.379, 0.379 - px, r);
            c *= 1.0 - 0.45 * code;
            c += 0.25 * around(d, 0.05);
        }
        float hub = smoothstep(0.36 + px, 0.36 - px, r);
        // Clear plastic around the hole and at the rim.
        float rim = smoothstep(0.984, 0.989, r);
        float clear = max(hub, rim * 0.7);
        solid_ = mix(1.0, 0.36 + 0.5 * (1.0 - facing), clear);
        c = mix(c, 0.55 * light + 0.5 * seen, clear);
        vec2 off = (r - vec2(0.283, 0.142)) / vec2(0.007, 0.008);
        float ring = exp(-off.x * off.x) + exp(-off.y * off.y);
        c += 0.35 * ring * light;
        solid_ = min(solid_ + 0.3 * ring * hub, 1.0);
        float a = solid_ * v_color.a;
        color = vec4(film(c) * a, a);
        return;
    }
#endif
    vec2 place = v_own.xy;
    if (v_own.z > 0.98 && v_well.z > 0.0 && v_look.x != CLEAR
        && box(place - v_well.xy, v_well.zw, v_look.z) < -14.0) {
        // The ground of a recess. Paper covers nearly all of it, so it isn't worth much work.
        vec3 c = film(v_color.rgb * v_color.rgb * daylight(n));
        color = vec4(c * v_color.a, v_color.a);
        return;
    }
#ifdef SHELL
    if (v_kind == 1 && v_own.z > 0.98 && v_look.x != CLEAR) {
        // The same here. Between ribs a little of it shows.
        vec3 c = film(0.62 * v_color.rgb * v_color.rgb * daylight(n) * v_open);
        color = vec4(c * v_color.a, v_color.a);
        return;
    }
#endif
    float px = max(fwidth(place.x), 0.001);
    float matter = v_look.x;
    vec3 base = v_color.rgb * v_color.rgb;
#ifdef SHELL
    // Deep in it, gold, the board, steel, black, and paper.
    if (v_kind == 1) base *= 0.62;
    else if (v_kind == 2) base = vec3(0.86, 0.55, 0.16);
    else if (v_kind == 3) base = vec3(0.012, 0.10, 0.055);
    else if (v_kind == 4) base = vec3(0.56, 0.58, 0.61);
    else if (v_kind == 5) base = vec3(0.006);
    else if (v_kind == 6) base *= 0.86;
    else if (v_kind == 7) base = vec3(0.8);
    // A panel or a frame that is polished, where the rest has a grain.
    bool polished = v_kind == 6 && matter == PLASTIC;
    if (v_kind == 4) matter = METAL;
    else if (v_kind > 1 && v_kind != 6) matter = PLASTIC;
#endif
    // Handling takes the color off the edges first, and leaves fine scratches in the gloss.
    float wear = v_look.y;
    float gloss = v_form.y;
#ifdef SHELL
    if (v_kind == 1) gloss *= 0.15;
#endif
    if (wear > 0.0) {
        float edge = 1.0 - smoothstep(0.35, 0.93, v_own.z);
        float rubbed = smoothstep(1.0 - 0.62 * wear, 1.08 - 0.5 * wear,
                                  0.62 * cloud(place * 0.35) + 0.38 * cloud(place * 1.7)) * edge;
        base = mix(base, mix(base, vec3(0.75), 0.4), rubbed * 0.7);
        float scratch = smoothstep(0.93, 1.0, cloud(vec2(place.x * 2.4 + place.y * 1.9, (place.x - place.y) * 0.03)));
        gloss *= 1.0 - 0.6 * max(rubbed, scratch * wear);
    }
    // The grain of the mold, or of what else it is made of.
    vec2 flat_ = abs(v_own.z) > 0.5 ? place : vec2(place.x + place.y, v_own.w);
    float fine = max(length(fwidth(v_own.xy)), fwidth(v_own.w));
    float extras = v_look.w;
    float arrow = floor(extras / 4.0);
    extras -= 4.0 * arrow;
    bool foot = extras >= 2.0;
    bool seam = mod(extras, 2.0) >= 1.0;
    vec2 long_ = v_size.x >= v_size.y ? flat_ : flat_.yx;
    if (matter == METAL || matter == WOOD) flat_ = long_ * vec2(matter == WOOD ? 0.018 : 0.05, 1.0);
    // Nobody sees it on what is far away or small, like the many tiles of a list.
    float near = smoothstep(0.72, 0.6, fine);
    vec4 grain = vec4(0.5);
    if (near > 0.0) grain = textureLod(u_grain, flat_ / GRAIN, log2(max(fine * 512.0 / GRAIN, 1.0)));
    vec2 bump = grain.xy * 2.0 - 1.0;
    float coarse = matter == METAL ? 0.16 : matter == RUBBER ? 0.3 : matter == WOOD ? 0.05
                 : matter == CARD ? 0.13
                 : matter == PLASTIC ? 0.07 : 0.0;
    if (matter == METAL) bump = v_size.x >= v_size.y ? vec2(0.0, bump.y) : vec2(bump.y, 0.0);
#ifdef SHELL
    if (polished) coarse = 0.0;
#endif
    if (near > 0.0) n = normalize(n + (v_x * bump.x + v_y * bump.y) * coarse * near);
    if (matter == WOOD) {
        // Rings of a tree cut along its trunk, with fine dark pores.
        float bend = textureLod(u_grain, long_ * vec2(0.0009, 0.004), 2.0).b;
        float ring = fract(long_.y * 0.075 + bend * 3.2);
        float late = smoothstep(0.15, 0.85, ring) * smoothstep(1.0, 0.9, ring);
        float pore = smoothstep(0.52, 0.72, grain.b);
        base *= mix(vec3(1.0), vec3(0.42, 0.30, 0.22), 0.75 * late);
        base *= 1.0 - 0.28 * pore;
    } else if (matter == PLASTIC && near > 0.0) {
        // Its color and its shine are never quite even.
        base *= 0.94 + 0.12 * grain.b;
        gloss *= 0.8 + 0.4 * grain.b;
    }
    if (matter == CARD) {
        // Fibers in it, and a pale core where it was cut.
        float pulp = near > 0.0 ? mix(0.5, grain.b, near) : 0.5;
        float cloudy = textureLod(u_grain, place * 0.0035, 1.0).b;
        base *= 0.91 + 0.12 * pulp + 0.10 * cloudy;
        base = mix(base, mix(base, vec3(0.9, 0.86, 0.78), 0.45), smoothstep(0.97, 0.6, abs(v_own.z)));
    }
    // How much of the window's light and of the light around it gets here.
    float sun = 1.0, air = 1.0, gold = 0.0;
#ifdef SHELL
    sun = smoothstep(0.08, 0.5, v_open);
    air = v_open;
    gold = v_kind == 2 ? 1.0 : 0.0;
#else
    if (v_own.z > 0.98) {
        if (v_well.z > 0.0) sink(v_well, WELL, v, n, sun, air);
        if (v_rear.w < 0.0) sink(v_rear * vec4(1.0, 1.0, 1.0, -1.0), 1.1, v, n, sun, air);
        if (arrow > 0.0) {
            // A triangle that points down.
            vec2 p = vec2(abs(place.x), place.y - arrow);
            float side = dot(p - vec2(0.0, 5.0), vec2(0.8192, 0.5736));
            float top = -p.y - 5.0;
            float in_ = max(side, top);
            vec2 g = side > top ? vec2(0.8192 * sign(place.x), 0.5736) : vec2(0.0, -1.0);
            float wall = smoothstep(-1.6, -0.8, in_) * smoothstep(0.6, -0.2, in_);
            n = normalize(n - (v_x * g.x + v_y * g.y) * 0.8 * wall);
            air *= 1.0 - 0.2 * smoothstep(0.0, -1.5, in_);
        }
        if (v_ribs.w > 0.0) {
            vec2 p = place - v_ribs.xy;
            if (v_ribs.z < 0.0) p.x = abs(place.x) - v_ribs.x;
            vec2 q = abs(v_ribs.zw);
            float in_ = smoothstep(0.0, -1.4, box(p, q, 1.5));
            // Whole ribs, whatever the size.
            float wave = p.y / q.y * floor(q.y / 4.2 + 0.5) * 0.5 * TAU;
            n = normalize(n + v_y * 0.75 * in_ * sin(wave));
            air *= 1.0 - in_ * (0.24 - 0.24 * cos(wave));
        }
    } else if (v_own.z < -0.98) {
        if (v_rear.z > 0.0) sink(v_rear, WELL, v, n, sun, air);
        if (v_ribs.w < 0.0) {
            vec2 p = place - v_ribs.xy, q = abs(v_ribs.zw);
            float in_ = smoothstep(px, -px, box(p, q, 2.0));
            float many = floor(q.x / 5.5 + 0.5);
            float next = abs(fract(p.x / q.x * 0.5 * many + 0.5 * many) - 0.5);
            float pad = smoothstep(px / 11.0, -px / 11.0, next - 0.32)
                      * smoothstep(px, -px, abs(p.y) - q.y + 3.0);
            base = mix(base, mix(vec3(0.01, 0.035, 0.025), vec3(0.86, 0.55, 0.16), pad), in_);
            gold = in_ * pad;
        }
    } else if (foot && place.y > 0.5 * v_size.y - 0.5) {
        // An opening in the lower end, and in it the edge of a board with its contacts.
        vec2 p = vec2(place.x, v_own.w - 0.52 * v_size.z);
        vec2 half_ = vec2(0.41 * v_size.x, 0.26 * v_size.z);
        float mouth = box(p, half_, 2.0);
        if (mouth < 0.0) {
            vec3 deep = normalize(cross(v_x, v_y));
            vec2 q = p - vec2(dot(v, v_x), -dot(v, deep)) / max(dot(v, v_y), 0.1) * 5.0;
            float board = smoothstep(0.7, -0.7, abs(q.y) - 0.07 * v_size.z);
            board *= step(abs(q.x), half_.x - 5.0);
            float next = abs(fract(q.x / 6.4) - 0.5);
            float pad = smoothstep(0.36, 0.30, next);
            base = mix(base * 0.05, mix(vec3(0.01, 0.05, 0.03), vec3(0.86, 0.55, 0.16), pad), board);
            gold = board * pad;
            sun = 0.5 * board;
            air = mix(0.25, 0.8, board);
        } else {
            air *= mix(0.7, 1.0, smoothstep(0.0, 2.0, mouth));
        }
    } else if (seam) {
        // Two halves meet around its side.
        float to = abs(v_own.w - 0.52 * v_size.z) * smoothstep(1.0, 0.0, abs(v_own.z));
        float line = abs(v_own.z) < 0.02 ? smoothstep(1.0, 0.4, to) : 0.0;
        sun *= 1.0 - 0.6 * line;
        air *= 1.0 - 0.6 * line;
    }
#endif
    facing = max(dot(n, v), 0.0);
    d = reflect(-v, n);
    vec3 light = air * ambient(n) + sun * u_studio[2] * key(n);
    vec3 c = base * light;
    // Light enters soft plastic and leaves it a little further on, in a richer color.
    float turn = smoothstep(0.55, 0.0, dot(n, LAMP)) * smoothstep(-0.9, -0.1, dot(n, LAMP));
    c += base * base * 0.16 * turn;
    if (matter == GLITTER) {
        // Flakes at three depths, each lying a little differently.
        for (int i = 0; i < 3; i++) {
            float many = 0.55 + 0.3 * float(i);
            vec2 q = place * many + float(i) * 13.7 - v.xy * float(i) * 1.5;
            vec2 cell = floor(q);
            vec3 luck = dice(cell + float(i) * 31.0);
            vec3 m = normalize(n + v_x * (luck.x - 0.5) * 0.9 + v_y * (luck.y - 0.5) * 0.9);
            float flake = 1.0 - smoothstep(0.16, 0.4, length(fract(q) - 0.5 - (luck.yz - 0.5) * 0.3));
            float flash = pow(max(dot(reflect(-v, m), LAMP), 0.0), 60.0)
                        + 0.5 * pow(max(dot(reflect(-v, m), SIDE), 0.0), 60.0);
            vec3 tint = mix(vec3(1.0), 0.5 + 0.5 * cos(TAU * (luck.z + vec3(0.0, 0.33, 0.67))), 0.45);
            c += flake * (0.05 * light * base + flash * 1.8 * tint);
        }
    }
    float f = fresnel(facing) * gloss;
    // Molded plastic isn't polished, so it shows the window softly.
    float rough = matter == PLASTIC ? 0.22 + 0.3 * wear : matter == RUBBER ? 0.9 : matter == WOOD ? 0.12 : 0.05;
#ifdef SHELL
    if (polished) {
        rough = 0.05 + 0.2 * wear;
        // Where it is seen from its side it is narrower than a pixel, and would only sparkle.
        f = min(1.6 * f + 0.03 * gloss, 1.0) * smoothstep(0.02, 0.2, facing);
    }
#endif
    c = c * (1.0 - f) + air * (f * around(d, rough) + gloss * 0.02 * around(d, 0.8));
    c += gold * base * 0.7 * around(d, 0.15);
#ifdef SHELL
    // Its rounded edges catch both lamps.
    float lamp = max(dot(d, LAMP), 0.0), side_ = max(dot(d, SIDE), 0.0);
    float tight = polished ? 90.0 : 22.0;
    c += sun * gloss * (polished ? 0.9 : 0.30) * (pow(lamp, tight) + 0.5 * pow(side_, tight));
#endif
    if (matter == METAL) {
        // Metal has no color but that of its reflections.
        float edge = pow(1.0 - facing, 5.0);
        c = mix(base, vec3(1.0), 0.6 * edge) * air
          * (0.30 * light + 0.85 * around(d, 0.32) + 0.25 * around(d, 0.08));
    } else if (matter == GLOSS) {
        c += air * (0.03 + 0.5 * f) * around(d, 0.02);
    } else if (matter == GLASS) {
        // The picture tube lies a little behind the glass, and gets less light near its frame.
        vec2 q = abs(place) / (0.5 * v_size.xy);
        float frame = 1.0 - 0.45 * smoothstep(0.7, 1.0, max(q.x, q.y));
        c = base * light * 0.55 * frame + air * (0.02 + 1.3 * fresnel(facing)) * around(d, 0.015);
    } else if (matter == CARD) {
        // It throws back light from everywhere and mirrors nothing.
        c = base * light * 1.42;
    } else if (matter == RUBBER) {
        c = base * light * 0.94 + air * 0.012 * around(d, 1.0);
    }
    float thick = 1.0;
    if (matter == CLEAR) {
        // Clear plastic: what is behind it shows, and light gathers at the edges.
        float edge = pow(1.0 - facing, 1.6);
        vec3 through = around(refract(-v, n, 0.67), 0.5);
        c = base * (0.22 * light + 0.5 * through) + f * around(d, 0.04)
          + base * edge * 0.5 * u_studio[0];
        thick = mix(0.34, 0.9, edge);
    }
    float a = v_color.a * thick;
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4((film(c) + noise / 255.0) * a, a);
}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grain_repeats_without_an_edge() {
        let pixels = grain();
        let high = |x: usize, y: usize| i32::from(pixels[4 * (y * GRAIN + x) + 2]);
        let step = |of: &dyn Fn(usize) -> i32| (0..GRAIN).map(of).max().unwrap_or(0);
        let within = step(&|y| (high(100, y) - high(101, y)).abs());
        let across = step(&|y| (high(GRAIN - 1, y) - high(0, y)).abs());
        let down = step(&|x| (high(x, GRAIN - 1) - high(x, 0)).abs());
        assert!(within > 0 && across <= 2 * within && down <= 2 * within);
    }

    #[test]
    fn every_mesh_has_whole_triangles_of_its_own_corners() {
        let mesh = mesh();
        assert_eq!(mesh.from[0], 0);
        assert!(mesh.from.windows(2).all(|pair| pair[0] < pair[1] && pair[1] % 3 == 0));
        assert_eq!(mesh.from[5] + FLOOR as usize, mesh.triangles.len());
        assert!(mesh.corners.len() < usize::from(u16::MAX));
        assert!(mesh.triangles.iter().all(|corner| usize::from(*corner) < mesh.corners.len()));
        // Parts under 40 pixels must stay cheap, because a machine has up to 80 of them.
        assert!((mesh.from[4] - mesh.from[3]) / 3 < 400);
        // And so must the discs in a folder. There are 25 on a page, and each is drawn twice.
        assert!((mesh.from[5] - mesh.from[4]) / 3 < 1600);
    }
}
