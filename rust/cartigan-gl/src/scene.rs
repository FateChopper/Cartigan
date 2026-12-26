//! The shaders of the live wallpapers.
//!
//! Everything repeats after one loop, because a clock that ran for days is too coarse for a GPU:
//! turns happen a whole number of times per loop, and layers scroll by whole numbers of cells.

use cartigan_ui::scene::Wallpaper;

pub const VERTEX: &str = r"#version 300 es
precision highp float;
uniform vec4 u_view;
out vec2 v_at;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    // One unit is the height of the screen, and up is up.
    v_at = vec2(corner.x * u_view.x, corner.y);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

/// The player's own picture.
pub const PAPER_VERTEX: &str = r"#version 300 es
precision highp float;
// How much of the picture is on the screen, and its upper left corner.
uniform vec4 u_place;
out vec2 v_at;
out float v_down;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_down = 1.0 - corner.y;
    v_at = u_place.zw + vec2(corner.x, v_down) * u_place.xy;
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

pub const PAPER: &str = r"#version 300 es
precision highp float;
in vec2 v_at;
in float v_down;
uniform sampler2D u_picture;
// Over the picture, at the top and at the bottom.
uniform vec3 u_sky[2];
// How much of that, and how far the picture has come in.
uniform vec2 u_look;
// The darkest and the brightest grey that letters are readable on.
uniform vec2 u_limits;
out vec4 color;
void main() {
    vec4 own = texture(u_picture, v_at);
    vec3 sky = mix(u_sky[0], u_sky[1], v_down);
    vec3 c = mix(sky, own.rgb, own.a * (1.0 - u_look.x));
    // What the haze took from the colors comes back, at the same brightness.
    float bright = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = clamp(mix(vec3(bright), c, 1.0 + 1.6 * u_look.x), 0.0, 1.0);
    float grey = sqrt(dot(c * c, vec3(0.2126, 0.7152, 0.0722)));
    c *= min(1.0, u_limits.y / max(grey, 0.001));
    c = mix(c, vec3(1.0), max(0.0, (u_limits.x - grey) / max(1.0 - grey, 0.001)));
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4((c + noise / 250.0) * u_look.y, u_look.y);
}";

const HEAD: &str = r"#version 300 es
precision highp float;
in vec2 v_at;
// Width of the screen, 1 on the lower screen, part of the loop, size of a pixel.
uniform vec4 u_view;
// Top, bottom, first and second shape, light, folder color.
uniform vec3 u_colors[6];
out vec4 color;
const float TURN = 6.2831853;
float swing(float times, float start) { return sin(TURN * (fract(times * u_view.z) + start)); }
vec3 dice(vec2 cell) {
    vec3 p = fract(vec3(cell.xyx) * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yzz) * p.zyx);
}
// 1 inside an edge and 0 outside, over the width of a pixel.
float inside(float d, float soft) { return clamp(0.5 - d / soft, 0.0, 1.0); }
vec3 sky(float y) { return mix(u_colors[1], u_colors[0], smoothstep(0.0, 1.0, y)); }
";

const TAIL: &str = r"
void main() {
    // They stay behind what is in front of them, and most of all on the lower screen.
    vec3 c = mix(sky(v_at.y), paint(v_at, u_view.w), CALM * (1.0 - 0.3 * u_view.y));
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4(c + noise / 200.0, 1.0);
}";

const BUBBLES: &str = r"
vec3 paint(vec2 at, float px) {
    vec3 c = sky(at.y);
    vec2 sun = at - vec2(u_view.x * (0.5 + 0.28 * swing(28.0, 0.1)), 0.95);
    c = mix(c, u_colors[5], 0.34 * exp(-2.6 * dot(sun, sun)));
    for (int i = 0; i < 4; i++) {
        float n = float(i);
        float many = 1.7 + n * 1.25;
        vec2 q = at * many + vec2(0.35 * swing(60.0 + 20.0 * n, n * 0.3), -64.0 * (1.0 + n) * u_view.z);
        q.x += n * 3.7;
        vec2 cell = floor(q);
        vec3 luck = dice(vec2(cell.x, mod(cell.y, 64.0)) + n * 17.0);
        float r = 0.13 + 0.2 * luck.x;
        vec2 room = vec2(0.5 - r - 0.02);
        vec2 to = q - cell - 0.5 - (luck.yz * 2.0 - 1.0) * room;
        to.x += 0.02 * swing(90.0 + floor(luck.z * 40.0), luck.y);
        float d = length(to);
        // The nearest layer is out of focus.
        float soft = i == 0 ? 0.16 : px * many * 1.4;
        float body = inside(d - r, soft);
        float rim = smoothstep(0.55, 1.0, d / r);
        float spot = 1.0 - smoothstep(0.0, 0.34, length(to - vec2(-0.36, 0.4) * r) / r);
        vec3 tint = mix(mix(u_colors[2], u_colors[3], luck.y), u_colors[5], step(0.72, luck.z) * 0.8);
        float strength = body * (0.13 + 0.42 * rim) * (i == 0 ? 0.6 : 1.0);
        c = mix(c, tint, strength);
        c = mix(c, u_colors[4], body * spot * (i == 0 ? 0.0 : 0.75));
    }
    return c;
}";

const TILES: &str = r"
vec3 paint(vec2 at, float px) {
    vec3 c = sky(at.y);
    const float MANY = 5.2;
    // A slight tilt, so the rows run over the screen instead of along it.
    vec2 q = mat2(0.9659, 0.2588, -0.2588, 0.9659) * at * MANY;
    q += vec2(64.0, 64.0) * u_view.z;
    vec2 cell = floor(q);
    vec2 name = mod(cell, 64.0);
    vec3 luck = dice(name);
    float wave = 0.5 + 0.5 * sin(TURN * ((name.x * 3.0 + name.y * 5.0) / 64.0 - fract(130.0 * u_view.z)));
    float cross = 0.5 + 0.5 * sin(TURN * ((name.y * 4.0 - name.x * 2.0) / 64.0 + fract(84.0 * u_view.z)));
    float lit = wave * wave * (0.35 + 0.65 * cross);
    float half_ = mix(0.36, 0.45, lit);
    vec2 to = q - cell - 0.5;
    const float ROUND = 0.13;
    vec2 e = abs(to) - half_ + ROUND;
    float d = length(max(e, 0.0)) + min(max(e.x, e.y), 0.0) - ROUND;
    float soft = px * MANY * 1.4;
    float shadow = 1.0 - smoothstep(-0.02, 0.09, d + 0.03 + to.y * 0.1);
    c = mix(c, u_colors[3] * 0.8, shadow * 0.16);
    vec3 face = mix(mix(u_colors[3], u_colors[2], 0.35 + 0.4 * luck.x), u_colors[5], step(0.8, luck.y) * 0.55);
    face = mix(face, u_colors[2], 0.35 * lit);
    face += (to.y + 0.1) * 0.12;
    float body = inside(d, soft);
    c = mix(c, face, body * mix(0.38, 0.86, lit));
    float edge = body * (1.0 - inside(d + 0.028, soft));
    return mix(c, u_colors[4], edge * mix(0.25, 0.9, lit));
}";

const HILLS: &str = r"
float ridge(float x, float n) {
    return 0.055 * sin(x * (1.7 + n * 0.8) + n * 2.1 + 0.4 * swing(24.0, n * 0.2))
         + 0.022 * sin(x * (4.3 + n) + n * 4.0);
}
float puff(vec2 to) {
    float d = length(to) - 0.075;
    d = min(d, length(to - vec2(0.085, -0.02)) - 0.055);
    d = min(d, length(to + vec2(0.085, 0.022)) - 0.052);
    d = min(d, length(to - vec2(0.15, -0.04)) - 0.034);
    return max(d, -to.y - 0.055);
}
vec3 paint(vec2 at, float px) {
    // The lower screen goes on where the upper one ends.
    float y = at.y - u_view.y * 0.62;
    vec3 c = mix(u_colors[1], u_colors[0], smoothstep(0.1, 1.0, y));
    vec2 sun = vec2(at.x - u_view.x * 0.78, y - 0.8);
    float far = length(sun);
    float angle = atan(sun.y, sun.x) / TURN;
    float rays = 0.5 + 0.5 * sin(TURN * (angle * 14.0 + fract(12.0 * u_view.z)));
    c = mix(c, u_colors[4], 0.1 * rays * exp(-2.2 * far));
    c = mix(c, u_colors[4], 0.85 * exp(-far * far * 90.0) + 0.3 * exp(-far * 5.0));
    for (int i = 0; i < 5; i++) {
        float n = float(i);
        float wide = u_view.x + 0.8;
        float x = fract(n * 0.381 + (5.0 + 2.0 * n) * u_view.z) * wide - 0.4;
        float size = 0.8 + 0.5 * fract(n * 0.618);
        vec2 to = (vec2(at.x - x, y - 0.6 - 0.34 * fract(n * 0.73 + 0.1))) / size;
        float d = puff(to);
        vec3 white = mix(u_colors[4], u_colors[0], clamp(0.35 - to.y * 5.0, 0.0, 0.6));
        c = mix(c, white, inside(d, px * 2.0) * 0.82);
    }
    for (int i = 0; i < 3; i++) {
        float n = float(i);
        float x = at.x + 0.05 * swing(20.0, n * 0.33);
        float top = 0.3 - 0.095 * n + ridge(x + n * 1.3, n);
        float d = y - top;
        vec3 grass = mix(u_colors[2], u_colors[3], n * 0.5);
        grass = mix(grass, u_colors[5], 0.16);
        grass = mix(grass, u_colors[4], 0.28 * exp(d * 26.0) * step(d, 0.0));
        // Mown stripes, that bend with the hill.
        float mown = sin((x * 6.0 + d * 9.0) * 3.0 + n);
        grass += 0.012 * smoothstep(-0.3, 0.3, mown);
        c = mix(c, grass, inside(d, px * 1.5));
    }
    return c;
}";

const RIBBONS: &str = r"
vec3 paint(vec2 at, float px) {
    vec3 c = sky(at.y);
    c = mix(c, u_colors[5], 0.22 * exp(-3.0 * dot(at - vec2(0.2 * u_view.x, 0.2), at - vec2(0.2 * u_view.x, 0.2))));
    for (int i = 0; i < 6; i++) {
        float n = float(i);
        float x = at.x * 1.5 + n * 0.31;
        float bend = 0.17 * sin(x * 1.25 + TURN * fract((30.0 + 4.0 * n) * u_view.z))
                   + 0.09 * sin(x * 2.3 - TURN * fract((44.0 - 3.0 * n) * u_view.z) + n);
        float middle = 0.16 + 0.135 * n + bend;
        float wide = 0.055 + 0.045 * sin(x * 0.9 + n * 1.7 + TURN * fract(26.0 * u_view.z));
        wide = abs(wide) + 0.012;
        float d = (at.y - middle) / wide;
        float body = inside((abs(d) - 1.0) * wide, px * 1.6);
        vec3 silk = mix(u_colors[2], u_colors[3], 0.5 + 0.5 * sin(n * 1.9 + x));
        silk = mix(silk, u_colors[5], i == 2 || i == 5 ? 0.5 : 0.08);
        float sheen = pow(0.5 + 0.5 * sin(d * 1.9 + x * 2.0 + n), 5.0);
        c = mix(c, silk, body * mix(0.2, 0.62, 0.5 + 0.5 * d));
        c = mix(c, u_colors[4], body * sheen * 0.3);
        float line = inside(abs((d - 1.0) * wide) - px * 0.9, px * 1.6);
        c = mix(c, u_colors[4], line * 0.62);
    }
    return c;
}";

const STARS: &str = r"
vec3 paint(vec2 at, float px) {
    vec3 c = sky(at.y);
    float river = at.y - 0.52 - 0.32 * (at.x - 0.5 * u_view.x) - 0.05 * sin(at.x * 3.0);
    c = mix(c, u_colors[5], 0.3 * exp(-river * river * 13.0));
    c = mix(c, u_colors[4], 0.1 * exp(-river * river * 60.0));
    for (int i = 0; i < 4; i++) {
        float n = float(i);
        float many = 3.0 + 3.4 * n;
        vec2 q = at * many + vec2(64.0 * u_view.z * (1.0 + step(1.5, n)), n * 5.1);
        vec2 cell = floor(q);
        vec3 luck = dice(vec2(mod(cell.x, 64.0), cell.y) + n * 29.0);
        vec2 to = q - cell - 0.5 - (luck.xy - 0.5) * 0.56;
        float twinkle = 0.55 + 0.45 * swing(150.0 + floor(luck.z * 200.0), luck.x);
        float r = (0.05 + 0.13 * luck.z * luck.z) * (0.75 + 0.25 * twinkle);
        // Four soft points, like a sparkle.
        vec2 a = abs(to) / r;
        float star = 1.0 - (sqrt(a.x) + sqrt(a.y));
        float body = smoothstep(0.0, max(0.12, px * many / r), star);
        float glow = exp(-dot(to, to) / (r * r) * 1.6);
        vec3 tint = mix(u_colors[2], u_colors[3], step(0.62, luck.y));
        float on = step(0.3, fract(luck.x * 7.0)) * twinkle;
        c = mix(c, tint, on * clamp(body + 0.3 * glow, 0.0, 1.0));
    }
    // A falling star every 10 seconds.
    float turn = 120.0 * u_view.z;
    float age = fract(turn) * 10.0;
    vec3 luck = dice(vec2(floor(turn) + 3.0, 7.0));
    vec2 way = normalize(vec2(-1.0, -0.42));
    vec2 head = vec2(u_view.x * (0.45 + 0.55 * luck.x), 0.75 + 0.3 * luck.y) + way * age * 1.1;
    vec2 to = at - head;
    float along = -dot(to, way);
    float across = abs(dot(to, vec2(-way.y, way.x)));
    float tail = step(0.0, along) * exp(-along * 7.0) * inside(across - 0.003 * exp(-along * 5.0), px * 2.0);
    tail += exp(-dot(to, to) * 9000.0);
    float seen = smoothstep(0.0, 0.1, age) * (1.0 - smoothstep(0.9, 1.4, age));
    return mix(c, u_colors[4], clamp(tail, 0.0, 1.0) * seen);
}";

const CANDY: &str = r"
vec3 paint(vec2 at, float px) {
    vec3 c = sky(at.y);
    float slant = at.x * 0.8 + at.y * 0.62;
    float q = slant * 2.6 + 64.0 * u_view.z;
    float n = floor(q);
    float d = abs(fract(q) - 0.5);
    float stripe = inside((d - 0.25) / 2.6, px * 1.6);
    vec3 luck = dice(vec2(mod(n, 64.0), 5.0));
    vec3 band = mix(u_colors[3], u_colors[5], step(0.66, luck.x) * 0.6);
    c = mix(c, band, stripe * 0.42);
    const float MANY = 15.0;
    vec2 g = mat2(0.7071, 0.7071, -0.7071, 0.7071) * at * MANY;
    vec2 cell = floor(g);
    vec2 to = g - cell - 0.5;
    float wave = 0.5 + 0.5 * sin(cell.x * 0.32 + cell.y * 0.21 - TURN * fract(160.0 * u_view.z));
    float other = 0.5 + 0.5 * sin(cell.x * 0.17 - cell.y * 0.29 + TURN * fract(110.0 * u_view.z));
    float r = 0.05 + 0.3 * wave * other;
    float dot_ = inside(length(to) - r, px * MANY * 1.5);
    c = mix(c, mix(u_colors[2], u_colors[4], wave), dot_ * 0.6);
    vec2 sun = at - vec2(u_view.x * 0.5, 1.1);
    return mix(c, u_colors[4], 0.2 * exp(-3.0 * dot(sun, sun)) * (0.8 + 0.2 * swing(100.0, 0.0)));
}";

/// A fine grid like graph paper made of dots, with light that travels over it.
const DOTS: &str = r"
vec3 grid(vec2 at, float px, float much) {
    vec3 c = sky(at.y);
    vec2 sun = at - vec2(u_view.x * (0.5 + 0.3 * swing(34.0, 0.2)), 0.6 + 0.3 * swing(26.0, 0.0));
    c = mix(c, u_colors[5], 0.3 * exp(-3.4 * dot(sun, sun)));
    const float MANY = 30.0;
    vec2 g = at * MANY + vec2(192.0, 128.0) * u_view.z;
    vec2 cell = floor(g);
    vec2 to = g - cell - 0.5;
    // Two rings of light run through each other, and the dots under them swell.
    vec2 spot = (cell + 0.5 - vec2(192.0, 128.0) * u_view.z) / MANY;
    float one = length(spot - vec2(0.2 * u_view.x, 0.1));
    float two = length(spot - vec2(0.9 * u_view.x, 1.0));
    float wave = pow(0.5 + 0.5 * sin(one * 6.0 - TURN * fract(240.0 * u_view.z)), 3.0);
    wave = max(wave, 0.8 * pow(0.5 + 0.5 * sin(two * 5.0 - TURN * fract(190.0 * u_view.z)), 3.0));
    float r = 0.13 + 0.12 * wave * much;
    float body = inside(length(to) - r, px * MANY * 1.5);
    vec3 ink = mix(u_colors[3], mix(u_colors[4], u_colors[5], 0.45), wave * much);
    return mix(c, ink, body * mix(0.55, 1.0, wave * much));
}
";

const PLAIN_DOTS: &str = r"
vec3 paint(vec2 at, float px) { return grid(at, px, 1.0); }";

/// Small things from a game room float up at three depths. All of them are drawn here.
const SYMBOLS: &str = r"
float box(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
float line(vec2 p, vec2 a, vec2 b, float r) {
    vec2 q = p - a, d = b - a;
    return length(q - d * clamp(dot(q, d) / dot(d, d), 0.0, 1.0)) - r;
}
const float LINE = 0.055;
// About one unit wide.
float symbol(int kind, vec2 p) {
    if (kind == 0) {
        // Directional pad.
        float d = min(box(p, vec2(0.46, 0.17), 0.07), box(p, vec2(0.17, 0.46), 0.07));
        return abs(d) - LINE;
    }
    if (kind == 1) {
        // Four round buttons.
        p = abs(p);
        p = p.x > p.y ? p : p.yx;
        return length(p - vec2(0.31, 0.0)) - 0.135;
    }
    if (kind == 2) {
        // A handheld that folds.
        float d = abs(box(p - vec2(0.0, 0.25), vec2(0.36, 0.21), 0.07)) - LINE;
        d = min(d, abs(box(p + vec2(0.0, 0.25), vec2(0.42, 0.21), 0.07)) - LINE);
        d = min(d, box(p - vec2(0.0, 0.25), vec2(0.17, 0.08), 0.02));
        return min(d, min(length(p - vec2(0.26, -0.25)), length(p + vec2(0.26, 0.25))) - 0.055);
    }
    if (kind == 3) {
        // A cartridge.
        float d = abs(box(p, vec2(0.36, 0.42), 0.09)) - LINE;
        d = min(d, box(p - vec2(0.0, 0.09), vec2(0.2, 0.16), 0.03));
        vec2 q = vec2(abs(p.x) - 0.1, p.y + 0.27);
        return min(d, box(q, vec2(0.045, 0.06), 0.02));
    }
    if (kind == 4) {
        // A disc.
        float r = length(p);
        return min(abs(r - 0.42) - LINE, abs(r - 0.13) - 0.75 * LINE);
    }
    if (kind == 5) {
        // A stick on its base.
        float d = length(p - vec2(0.0, 0.29)) - 0.16;
        d = min(d, line(p, vec2(0.0, 0.2), vec2(0.0, -0.2), LINE));
        return min(d, abs(box(p + vec2(0.0, 0.3), vec2(0.36, 0.11), 0.08)) - LINE);
    }
    if (kind == 6) {
        // A heart.
        p = vec2(abs(p.x), p.y + 0.4);
        p /= 0.8;
        float d = p.x + p.y > 1.0 ? length(p - vec2(0.25, 0.75)) - 0.3536
            : sqrt(min(dot(p - vec2(0.0, 1.0), p - vec2(0.0, 1.0)),
                       dot(p - 0.5 * max(p.x + p.y, 0.0), p - 0.5 * max(p.x + p.y, 0.0)))) * sign(p.x - p.y);
        return abs(0.8 * d) - LINE;
    }
    // A coin.
    float d = abs(length(p) - 0.42) - LINE;
    return min(d, box(p, vec2(0.06, 0.2), 0.05));
}
vec3 paint(vec2 at, float px) {
    vec3 c = grid(at, px, 0.35);
    for (int i = 0; i < 3; i++) {
        // From the far and small ones to a few that are near.
        float n = float(i);
        float many = 6.4 - 1.5 * n;
        vec2 q = at * many;
        q += vec2(0.25 * swing(50.0 + 14.0 * n, n * 0.37) + n * 3.3, -64.0 * (1.0 + n) * u_view.z);
        vec2 cell = floor(q);
        // Most places are free, so they don't stand in rows.
        vec2 name = vec2(cell.x, mod(cell.y, 64.0));
        vec3 luck = dice(name + n * 23.0);
        vec3 more = dice(name + n * 23.0 + 91.0);
        if (luck.z < 0.6) continue;
        vec2 to = q - cell - 0.5 - (luck.xy - 0.5) * 0.36;
        float angle = 0.5 * swing(40.0 + floor(more.x * 50.0), more.y) + 0.5 * (more.z - 0.5);
        to = mat2(cos(angle), sin(angle), -sin(angle), cos(angle)) * to;
        float size = 0.42 + 0.12 * more.y;
        float d = symbol(int(more.x * 7.999), to / size) * size;
        float soft = px * many * 1.5;
        float body = inside(d, soft);
        vec3 ink = mix(u_colors[2], u_colors[5], step(0.6, more.z));
        ink = mix(ink, u_colors[4], 0.25 * n * 0.5);
        c = mix(c, u_colors[3], 0.12 * (1.0 - smoothstep(-0.02, 0.07, d + 0.02)));
        c = mix(c, ink, body * (0.34 + 0.13 * n));
    }
    return c;
}";

pub fn fragment(wallpaper: Wallpaper) -> String {
    let body = match wallpaper {
        // Waves and pictures are drawn in ways of their own.
        Wallpaper::Bubbles | Wallpaper::Picture | Wallpaper::Waves => BUBBLES,
        Wallpaper::Tiles => TILES,
        Wallpaper::Hills => HILLS,
        Wallpaper::Ribbons => RIBBONS,
        Wallpaper::Stars => STARS,
        Wallpaper::Candy => CANDY,
        Wallpaper::Dots => PLAIN_DOTS,
        Wallpaper::Symbols => SYMBOLS,
    };
    let grid = if matches!(wallpaper, Wallpaper::Dots | Wallpaper::Symbols) { DOTS } else { "" };
    // How much of the picture there is over the plain sky.
    let calm = match wallpaper {
        Wallpaper::Hills => "0.75",
        Wallpaper::Stars => "0.6",
        Wallpaper::Dots | Wallpaper::Symbols => "0.8",
        _ => "0.5",
    };
    format!("{HEAD}{grid}{body}{}", TAIL.replace("CALM", calm))
}
