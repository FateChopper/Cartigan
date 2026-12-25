//! The meshes of solid parts, and the light on them.
//!
//! The light is ray traced in the shader: every point of an object sends rays out that meet the
//! other parts of the object, with the pictures on them, or the light of the page around it. There
//! are a dozen parts at most, and each has an exact formula, so no other hardware is needed.

use cartigan_ui::paint::BLOCKS;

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
    /// Where the triangles of the disc begin.
    pub disc: usize,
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
    const TURNS: usize = 20;
    const ROLLS: usize = 10;
    const AROUND: usize = 180;
    let mut slab = Vec::new();
    for corner in 0..4 {
        let (sx, sy) = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)][corner];
        for step in 0..=TURNS {
            // Clockwise on the screen, where down is up.
            let t = step as f32 / TURNS as f32;
            let (at, face) = bend(if corner % 2 == 0 { 1.0 - t } else { t });
            slab.push(([sx, sy, at[0] * sx, at[1] * sy], [face[0] * sx, face[1] * sy]));
        }
    }
    let disc: Vec<_> = (0..AROUND)
        .map(|step| {
            let (sin, cos) = (step as f32 / AROUND as f32 * std::f32::consts::TAU).sin_cos();
            ([0.0, 0.0, cos, sin], [cos, sin])
        })
        .collect();
    let mut mesh = Mesh { corners: Vec::new(), triangles: Vec::new(), disc: 0 };
    for (ring, hole) in [(&slab, false), (&disc, true)] {
        if hole {
            mesh.disc = mesh.triangles.len();
        }
        let first = mesh.corners.len();
        let mut rows = Vec::new();
        for back in [false, true] {
            for step in 0..=ROLLS {
                let step = if back { ROLLS - step } else { step };
                let ([deep, out], [facing, side]) = bend(step as f32 / ROLLS as f32);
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
            for (ring, face) in ring {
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
    // Four corners for the floor.
    let first = mesh.corners.len() as u16;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        mesh.corners.push(Corner { ring: [0.0, 0.0, x, y], turn: [0.0; 4], roll: [0.0; 4] });
    }
    mesh.triangles.extend([0, 1, 2, 2, 1, 3].map(|corner| first + corner));
    mesh
}

pub const VERTEX: &str = r"#version 300 es
precision highp float;
layout(location=0) in vec4 a_ring;
layout(location=1) in vec4 a_turn;
layout(location=2) in vec4 a_roll;
layout(location=3) in vec4 a_row0;
layout(location=4) in vec4 a_row1;
layout(location=5) in vec4 a_row2;
layout(location=6) in vec4 a_eye;
layout(location=7) in vec4 a_size;
layout(location=8) in vec4 a_form;
layout(location=9) in vec4 a_color;
layout(location=10) in vec4 a_order;
layout(location=11) in vec4 a_look;
uniform vec2 u_size;
out vec3 v_at;
out vec3 v_normal;
out vec3 v_eye;
// Place on the front, from its middle.
out vec3 v_own;
flat out vec4 v_color;
flat out vec4 v_form;
flat out vec4 v_size;
flat out vec3 v_x;
flat out vec3 v_y;
flat out vec4 v_look;
void main() {
    vec2 half_ = a_size.xy * 0.5;
    float radius = a_size.w;
    vec3 at, normal;
    if (a_form.z == FLOOR) {
        vec2 corner = a_ring.zw * a_size.x;
        at = vec3(corner.x, 0.0, corner.y);
        normal = vec3(0.0, -1.0, 0.0);
        v_own = vec3(corner, 0.0);
    } else {
        vec2 out_ = a_ring.zw * mix(radius - a_form.x * a_turn.z, a_form.w, a_roll.w);
        vec2 place = a_ring.xy * (half_ - radius) + out_;
        float deep = a_form.x * a_turn.w * (1.0 - a_roll.w);
        at = vec3(half_ + place, a_roll.z > 0.5 ? deep - a_size.z : -deep);
        normal = vec3(a_turn.xy * a_roll.x, a_roll.y);
        // Not quite flat, so that reflections have a shape.
        if (a_form.z == SLAB) normal.xy += 0.1 * a_roll.y * a_roll.y * place / half_;
        v_own = vec3(place, a_roll.y);
    }
    vec3 p = vec3(dot(a_row0, vec4(at, 1.0)), dot(a_row1, vec4(at, 1.0)), dot(a_row2, vec4(at, 1.0)));
    v_x = normalize(vec3(a_row0.x, a_row1.x, a_row2.x));
    v_y = normalize(vec3(a_row0.y, a_row1.y, a_row2.y));
    v_normal = vec3(dot(a_row0.xyz, normal), dot(a_row1.xyz, normal), dot(a_row2.xyz, normal));
    v_at = p;
    v_color = a_color;
    v_form = a_form;
    v_size = a_size;
    v_look = a_look;
    vec2 s = 2.0 * a_eye.w / u_size;
    if (a_eye.z > 0.0) {
        float w = max((a_eye.z - p.z) / a_eye.z, 0.05);
        gl_Position = vec4((p.x - a_eye.x + a_eye.x * w) * s.x - w,
                           w - (p.y - a_eye.y + a_eye.y * w) * s.y, 0.0, w);
        v_eye = a_eye.xyz - p;
    } else {
        gl_Position = vec4(p.x * s.x - 1.0, 1.0 - p.y * s.y, 0.0, 1.0);
        v_eye = vec3(0.0, 0.0, 1.0);
    }
    float near = clamp(p.z / a_order.z, -0.9, 0.9);
    gl_Position.z = a_order.x * gl_Position.w - a_order.y * (near + a_order.w * gl_Position.w);
}";

/// The light that reaches a point. `RAYS` are sent for each kind of light.
pub const LIGHT: &str = r"
uniform highp vec4 u_blocks[ALL];
uniform int u_count;
// Some drivers also read for pixels that skip a branch, with whatever is in the index.
const int LAST = COUNT - 1;
// From above, from below, the window, and the lamp beside it.
uniform highp vec3 u_studio[4];
const highp float TAU = 6.2831853;
// A wide window above on the left, and a narrow one on the right.
const highp vec3 LAMP = vec3(-0.40, -0.66, 0.636);
const highp vec3 LAMP_X = vec3(0.846, 0.0, 0.532);
const highp vec3 LAMP_Y = vec3(-0.351, 0.751, 0.559);
const highp vec3 SIDE = vec3(0.86, -0.18, 0.478);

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

struct Hit { highp float t; int block; highp vec3 at; highp vec3 normal; };

highp float solid(highp vec3 p, highp vec4 size, highp float roll) {
    highp vec2 q = abs(p.xy - size.xy * 0.5) - size.xy * 0.5 + size.w;
    highp float side = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - size.w;
    highp vec2 e = vec2(side, abs(p.z + size.z * 0.5) - size.z * 0.5) + roll;
    return length(max(e, 0.0)) + min(max(e.x, e.y), 0.0) - roll;
}
#if LEVEL > 0
// The nearest block that a ray meets, other than the one it comes from. A `sharp` ray follows the
// round edges.
Hit trace(highp vec3 from, highp vec3 way, int own, bool sharp) {
    Hit best = Hit(1.0e6, -1, vec3(0.0), vec3(0.0));
    for (int i = 0; i < u_count; i++) {
        if (i == own) continue;
        int b = clamp(i, 0, LAST) * 10;
        if (u_blocks[b + 9].y < 0.5) continue;
        highp vec4 size = u_blocks[b + 3];
        highp vec3 o = vec3(dot(u_blocks[b], vec4(from, 1.0)), dot(u_blocks[b + 1], vec4(from, 1.0)),
                            dot(u_blocks[b + 2], vec4(from, 1.0)));
        highp vec3 d = vec3(dot(u_blocks[b].xyz, way), dot(u_blocks[b + 1].xyz, way),
                            dot(u_blocks[b + 2].xyz, way));
        d = mix(d, vec3(1.0e-5), lessThan(abs(d), vec3(1.0e-5)));
        bool disc = size.z < 0.0;
        size.z = abs(size.z);
        highp vec3 half_ = size.xyz * 0.5;
        highp vec3 middle = vec3(half_.xy, -half_.z);
        highp vec3 inv = 1.0 / d;
        highp vec3 n = inv * (o - middle);
        highp vec3 k = abs(inv) * half_;
        highp vec3 near = -n - k, far = -n + k;
        highp float t = max(max(near.x, near.y), near.z), end = min(min(far.x, far.y), far.z);
        if (t > end || end < 0.0 || t > best.t) continue;
        t = max(t, 0.0);
        highp vec3 p = o + d * t;
        highp vec3 face = step(near.yzx, near.xyz) * step(near.zxy, near.xyz) * -sign(d);
        highp float roll = u_blocks[b + 4].w;
        if (sharp) {
            highp float long_ = length(d);
            bool met = false;
            for (int s = 0; s < 28; s++) {
                highp float gap = solid(o + d * t, size, roll);
                if (gap < 0.05) { met = true; break; }
                t += gap / long_;
                if (t > end) break;
            }
            if (!met || t > best.t) continue;
            p = o + d * t;
            const highp vec2 E = vec2(0.05, -0.05);
            face = normalize(E.xyy * solid(p + E.xyy, size, roll) + E.yyx * solid(p + E.yyx, size, roll)
                           + E.yxy * solid(p + E.yxy, size, roll) + E.xxx * solid(p + E.xxx, size, roll));
        } else {
            // Past the round corner?
            highp vec2 q = abs(p.xy - half_.xy) - half_.xy + size.w;
            if (min(q.x, q.y) > 0.0 && dot(q, q) > size.w * size.w) continue;
        }
        if (disc && length(p.xy - half_.xy) < 0.125 * half_.x) continue;
        best = Hit(t, i, p, face);
    }
    return best;
}
bool within(highp vec2 p, highp vec4 area) {
    return p.x > area.x && p.y > area.y && p.x < area.z && p.y < area.w;
}
// The color of a block where a ray met it, with the light that falls on it there.
highp vec3 glow(Hit hit, highp float lod) {
    int b = clamp(hit.block, 0, LAST) * 10;
    highp vec3 c = u_blocks[b + 4].rgb;
    if (hit.normal.z > 0.5) {
        highp vec4 print = u_blocks[b + 7];
        if (within(hit.at.xy, u_blocks[b + 5])) c = u_blocks[b + 6].rgb;
        if (within(hit.at.xy, print)) {
            highp vec4 uv = u_blocks[b + 8];
            highp vec2 t = (hit.at.xy - print.xy) / (print.zw - print.xy);
            vec4 seen = peek(int(u_blocks[b + 9].x + 0.5), mix(uv.xy, uv.zw, t), lod);
            c = mix(c, seen.rgb, seen.a);
        }
    }
    highp vec3 n = u_blocks[b].xyz * hit.normal.x + u_blocks[b + 1].xyz * hit.normal.y
                 + u_blocks[b + 2].xyz * hit.normal.z;
    n = normalize(n);
    return c * c * (ambient(n) + u_studio[2] * key(n));
}
#endif
highp float chance(highp vec2 at) {
    return fract(52.9829189 * fract(dot(at, vec2(0.06711056, 0.00583715))));
}
void frame(highp vec3 n, out highp vec3 a, out highp vec3 b) {
    highp float s = n.z >= 0.0 ? 1.0 : -1.0;
    highp float k = -1.0 / (s + n.z), m = n.x * n.y * k;
    a = vec3(1.0 + s * n.x * n.x * k, s * m, -s * n.x);
    b = vec3(m, s + n.y * n.y * k, -n.y);
}
// All light that falls on a point: from the page, from the lamp past everything in its way, and
// what the other blocks throw back in their own colors.
highp vec3 daylight(highp vec3 p, highp vec3 n, int own) {
    highp vec3 open = ambient(n);
    highp float lamp = key(n);
#if LEVEL == 1
    // The same light, estimated once per block: how close it is above this point, and how far from
    // its outline the way to the lamp passes through it.
    for (int i = 0; i < u_count; i++) {
        int b = clamp(i, 0, LAST) * 10;
        if (i == own || u_blocks[b + 9].y < 0.5) continue;
        highp vec4 size = u_blocks[b + 3];
        size.z = abs(size.z);
        highp mat4x3 to = transpose(mat3x4(u_blocks[b], u_blocks[b + 1], u_blocks[b + 2]));
        highp float unit = 1.0 / max(length(u_blocks[b].xyz), 0.0001);
        highp vec3 o = to * vec4(p, 1.0), l = mat3(to) * LAMP;
        // Nothing is in the way of a point that lies in front of the whole block.
        if (o.z * unit > 10.0 && l.z > 0.0) continue;
        highp float near = solid(o + mat3(to) * n * 12.0, size, u_blocks[b + 4].w) * unit / 12.0;
        near = 0.14 + 0.86 * clamp(near, 0.0, 1.0);
        highp vec3 c = u_blocks[b + 4].rgb;
        open = open * near + open * c * c * (1.0 - near) * 0.4;
        highp float t = -(o.z + size.z * 0.5) / (abs(l.z) < 0.001 ? 0.001 : l.z);
        if (t < 2.0) continue;
        highp vec2 q = abs(o.xy + l.xy * t - size.xy * 0.5) - size.xy * 0.5 + size.w;
        highp float side = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - size.w;
        highp float free = smoothstep(-0.32, 0.32, side * unit / t);
        lamp *= mix(free, 1.0, smoothstep(90.0, 190.0, t));
    }
#elif LEVEL == 2
    if (u_count > 1 || (u_count == 1 && own != 0)) {
        highp vec3 back = vec3(0.0);
        highp float free = 0.0, seen = 0.0;
        highp vec3 a, b;
        frame(n, a, b);
        highp float turn = chance(gl_FragCoord.xy);
        for (int i = 0; i < RAYS; i++) {
            highp float s = (float(i) + 0.5) / float(RAYS);
            highp float angle = TAU * fract(float(i) * 0.61803399 + turn);
            highp float r = sqrt(s);
            highp vec3 d = (a * cos(angle) + b * sin(angle)) * r + n * sqrt(1.0 - s);
            Hit hit = trace(p, d, own, false);
            if (hit.block < 0) free += 1.0;
            else back += glow(hit, 5.0);
            // Anywhere in the window.
            highp vec2 q = vec2(fract(s + turn), fract(float(i) * 0.61803399 + turn * 7.0)) - 0.5;
            d = LAMP + LAMP_X * q.x * 0.92 + LAMP_Y * q.y * 0.6;
            if (trace(p, d, own, false).block < 0) seen += 1.0;
        }
        const highp float ONE = 1.0 / float(RAYS);
        open = open * free * ONE + back * ONE * 0.62;
        lamp *= seen * ONE;
    }
#endif
    return open + u_studio[2] * lamp;
}
// What a glossy surface shows.
highp vec3 mirror(highp vec3 p, highp vec3 d, int own, highp float rough) {
#if LEVEL == 2
    if (u_count > 0) {
        Hit hit = trace(p, d, own, true);
        if (hit.block >= 0) return glow(hit, 1.0);
    }
#endif
    return around(d, rough);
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
in vec3 v_at;
in vec3 v_normal;
in vec3 v_eye;
in vec3 v_own;
flat in vec4 v_color;
flat in vec4 v_form;
flat in vec4 v_size;
flat in vec3 v_x;
flat in vec3 v_y;
flat in vec4 v_look;
out vec4 color;
SAMPLERS
vec4 peek(int layer, vec2 uv, float lod) {
    PEEK
    return vec4(0.0);
}
LIGHT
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
// How high the wrap lies: folds that run together at the corners.
float folds(vec2 p) {
    vec2 q = abs(p) - v_size.xy * 0.5;
    float corner = exp(-length(q) / 34.0);
    float angle = atan(q.y, q.x);
    float fold = corner * sin(angle * 22.0 + 3.0 * cloud(p * 0.05)) * 1.3;
    return fold + 1.6 * cloud(p * vec2(0.035, 0.012) + 7.0) + 0.6 * cloud(p * vec2(0.02, 0.11));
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
        float r = length(v_own.xy) / v_size.x;
        float px = max(fwidth(r), 0.0001);
        float inside = clamp((1.0 - r) / px + 0.5, 0.0, 1.0);
        if (inside <= 0.0) discard;
        // Clear glass with a bright edge and a ring in it.
        float line = clamp(1.6 - abs(r - 0.985) / px, 0.0, 1.0);
        float ring = clamp(1.3 - abs(r - 0.79) / px, 0.0, 1.0);
        float sheen = mix(0.34, 0.1, smoothstep(-1.0, 1.0, v_own.y / v_size.x));
        float a = 0.7 * sheen + 0.55 * line + 0.5 * ring;
        vec3 c = v_color.rgb * v_color.rgb * a;
        // Nothing but the object darkens it.
        float open = 1.0;
        float close = 1.0 - smoothstep(0.0, 0.8, r);
        open -= v_form.y * close;
        float edge = smoothstep(1.0, 0.72, r);
#if LEVEL > 0
        if (u_count > 0) {
            vec3 full = ambient(n) + u_studio[2] * key(n);
            vec3 light = daylight(v_at, n, -1);
            open = clamp(dot(light, vec3(0.333)) / dot(full, vec3(0.333)), 0.0, 1.0);
            open = mix(1.0, open, 0.9 * smoothstep(1.0, 0.55, r));
            vec3 d = reflect(-v, n);
            Hit hit = trace(v_at, d, -1, true);
            if (hit.block >= 0) {
                // Closer things are clearer.
                float clear = edge * exp(-hit.t / 70.0) * 0.72;
                c = mix(c, glow(hit, 1.0), clear);
                a = mix(a, 1.0, clear);
            }
        }
#endif
        float shade = (1.0 - open) * 0.62;
        c *= 1.0 - shade;
        a = 1.0 - (1.0 - a) * (1.0 - shade);
        a = clamp(a, 0.0, 1.0) * inside * v_color.a;
        c = sqrt(clamp(c / max(a, 0.0001) * inside * v_color.a, 0.0, 1.0));
        color = vec4(c * a, a);
        return;
    }
    bool front = v_own.z > 0.5;
    vec3 d = reflect(-v, n);
    float facing = max(dot(n, v), 0.0);
    if (v_form.z != SLAB) {
        float r = length(v_own.xy) / v_size.w;
        if (v_form.z == COAT) {
            if (!front) discard;
            bool print = r > 0.335 && r < 0.965;
            vec3 c = tracks(n, v, 0.13, print ? 0.25 : 0.9) * (print ? 0.2 : 0.75);
            c += fresnel(facing) * mirror(v_at, d, 0, 0.06) * 0.8;
            c *= smoothstep(0.125, 0.14, r);
            color = vec4(sqrt(min(c, vec3(1.0))) * 0.0 + min(c, vec3(1.0)) * v_color.a, 0.0);
            return;
        }
        vec3 light = daylight(v_at, n, 0);
        vec3 seen = mirror(v_at, d, 0, 0.2);
        // Silver, that shows the page around it.
        vec3 silver = 0.5 * light + 0.45 * seen;
        float solid_ = 1.0;
        vec3 c = silver;
        if (!front) {
            if (v_own.z < -0.5) c = 0.7 * silver + 1.4 * tracks(n, v, 0.34, 0.95);
        }
        float hub = smoothstep(0.30, 0.292, r);
        // Clear plastic around the hole and at the rim.
        float rim = smoothstep(0.972, 0.98, r);
        float clear = max(hub, rim * 0.7);
        solid_ = mix(1.0, 0.36 + 0.5 * (1.0 - facing), clear);
        c = mix(c, 0.55 * light + 0.5 * seen, clear);
        float ring = exp(-pow((r - 0.215) / 0.006, 2.0)) + exp(-pow((r - 0.145) / 0.01, 2.0));
        c += 0.35 * ring * light;
        solid_ = min(solid_ + 0.3 * ring * hub, 1.0);
        float a = solid_ * v_color.a;
        color = vec4(film(c) * a, a);
        return;
    }
    int own = int(floor(v_form.w + 0.5));
    vec2 place = v_own.xy;
    float matter = v_look.x;
    if (matter == 3.0) {
        const vec2 E = vec2(0.6, 0.0);
        vec2 slope = vec2(folds(place + E) - folds(place - E), folds(place + E.yx) - folds(place - E.yx));
        n = normalize(n - (v_x * slope.x + v_y * slope.y) * 0.55 * abs(v_own.z));
        d = reflect(-v, n);
        float f = 0.05 + 0.75 * pow(1.0 - max(dot(n, v), 0.0), 4.0);
        vec3 c = f * around(d, 0.05);
        // Where two sheets are welded together.
        float seam = front ? exp(-pow((place.y - v_size.y * 0.41) / 0.7, 2.0)) : 0.0;
        c += 0.10 * seam * u_studio[2];
        float a = 0.035 + 0.05 * f;
        color = vec4(sqrt(min(c, vec3(1.0))) * 0.62 * v_color.a, a * v_color.a);
        return;
    }
    vec3 base = v_color.rgb * v_color.rgb;
    // Handling takes the color off the edges first, and leaves fine scratches in the gloss.
    float wear = v_look.y;
    float gloss = v_form.y;
    if (wear > 0.0) {
        float edge = 1.0 - smoothstep(0.35, 0.93, v_own.z);
        float rubbed = smoothstep(1.0 - 0.62 * wear, 1.08 - 0.5 * wear,
                                  0.62 * cloud(place * 0.35) + 0.38 * cloud(place * 1.7)) * edge;
        base = mix(base, mix(base, vec3(0.75), 0.4), rubbed * 0.7);
        float scratch = smoothstep(0.93, 1.0, cloud(vec2(place.x * 2.4 + place.y * 1.9, (place.x - place.y) * 0.03)));
        gloss *= 1.0 - 0.6 * max(rubbed, scratch * wear);
    }
    vec3 light = daylight(v_at, n, own);
    vec3 c = base * light;
    // Light enters soft plastic and leaves it a little further on, in a richer color.
    float turn = smoothstep(0.55, 0.0, dot(n, LAMP)) * smoothstep(-0.9, -0.1, dot(n, LAMP));
    c += base * base * 0.16 * turn;
    if (matter == 2.0) {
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
    c = c * (1.0 - f) + f * mirror(v_at, d, own, 0.1 + 0.3 * wear) + gloss * 0.02 * around(d, 0.8);
    float thick = 1.0;
    if (matter == 1.0) {
        // Clear plastic: what is behind it shows, and light gathers at the edges.
        float edge = pow(1.0 - facing, 1.6);
        vec3 through = around(refract(-v, n, 0.67), 0.5);
        c = base * (0.22 * light + 0.5 * through) + f * mirror(v_at, d, own, 0.04)
          + base * edge * 0.5 * u_studio[0];
        thick = mix(0.34, 0.9, edge);
    }
    float a = v_color.a * thick;
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4((film(c) + noise / 255.0) * a, a);
}";

/// Fills in what depends on the quality.
pub fn light(rays: u32) -> String {
    LIGHT
        .replace("RAYS", &rays.to_string())
        .replace("ALL", &(BLOCKS * 10).to_string())
        .replace("COUNT", &BLOCKS.to_string())
}
