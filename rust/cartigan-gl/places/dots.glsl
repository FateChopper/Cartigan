//# AIR
vec3 air(float y) { return by(vec3(0.93, 0.98, 0.99), vec3(0.10, 0.21, 0.38), vec3(0.01, 0.03, 0.05)); }
//# FIELD
const float TOP = 0.80, HIGH = 0.62, FAR_ = 1.8, STEP = 0.36;
// The waves of the fingers, on the floor that these lie on.
float run_(vec2 on) {
    if (u_ring_count < 0.5) return 0.0;
    float crest = 0.0;
    for (int i = 0; i < 6; i++) { vec4 r = u_rings[i]; if (r.w <= 0.0 || r.y > TOP - 0.10) continue; float far = HIGH * FAR_ / (TOP - r.y), x = (length(on - vec2(r.x * far / FAR_, far)) - 2.4 * r.z) / (0.30 + 0.10 * r.z); crest += r.w * exp(-x * x); }
    return crest;
}
// How high a pearl lies: two long waves that cross each other, and a soft hill that wanders.
float lift(vec2 on) {
    vec2 at = vec2(on.x + u_walk.x, on.y);
    float a = sin(TAU * (at.x * 0.13 + at.y * 0.10 - go(250.0))), b = sin(TAU * (at.x * -0.09 + at.y * 0.17 - go(180.0) + 0.3));
    return 0.16 * run_(on) + 0.13 * (0.5 + 0.5 * a) * (0.5 + 0.5 * a) + 0.10 * (0.5 + 0.5 * b) * (0.5 + 0.5 * b);
}
float round_(vec2 at) { return 0.080 * (1.0 - rise(1.55, 0.95, abs(at.x)) * rise(3.1, 2.7, at.y)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.965, 0.99, 0.995), vec3(0.06, 0.14, 0.27), vec3(0.0, 0.012, 0.018)), by(0.55, 0.50, 0.50)); }
vec3 place(vec2 p) {
    vec3 up = by(vec3(0.84, 0.94, 0.965), vec3(0.07, 0.15, 0.30), vec3(0.0, 0.010, 0.016)), low = by(vec3(0.965, 0.99, 0.995), vec3(0.09, 0.19, 0.35), vec3(0.0, 0.022, 0.030));
    vec3 c = mix(low, up, rise(0.25, 1.0, p.y));
    if (u_view.y > 0.5) {
        // Seen from above: one big pattern of the same pearls, half sunk into the wall.
        vec2 at = sheet(p); const float WIDE = 0.128; vec2 q = vec2(at.x + 0.22 * u_walk.x, at.y) / WIDE; q.x += 0.5 * mod(floor(q.y), 2.0); vec2 cell = floor(q), to = fract(q) - 0.5, mid = at - to * WIDE; float w = 0.5 + 0.5 * sin(TAU * (cell.x * 0.07 + cell.y * 0.05 - go(250.0))); w = clamp(w * w * 0.7 + 1.1 * stir(mid), 0.0, 1.3);
        float r = 0.27 + 0.075 * w, d = length(to), e = u_view.w * LESS / WIDE; c = by(vec3(0.935, 0.978, 0.988), vec3(0.065, 0.145, 0.285), vec3(0.0, 0.012, 0.018));
        vec3 one = mix(by(vec3(0.83, 0.935, 0.955), vec3(0.105, 0.215, 0.375), vec3(0.015, 0.060, 0.078)), by(vec3(0.60, 0.90, 0.93), vec3(0.14, 0.42, 0.56), vec3(0.03, 0.25, 0.29)), min(w, 1.0));
        // Light from above left, and a soft shade on the wall below right.
        c = mix(c, by(vec3(0.74, 0.88, 0.92), vec3(0.03, 0.08, 0.18), vec3(0.0)), rise(r + 0.13, r - 0.10, length(to - vec2(0.035, -0.055))) * by(0.55, 0.60, 0.6));
        one *= 1.0 + 0.16 * dot(to / r, vec2(-0.5, 0.8)) * rise(0.0, r, d); one = mix(one, vec3(1.0), rise(0.16, 0.0, length((to - vec2(-0.10, 0.13)) * vec2(1.0, 1.3))) * by(0.55, 0.16, 0.10));
        return mix(c, one, rise(r + e, r - e, d));
    }
    float t = TOP - p.y;
    if (t > 0.02) {
        // The shadow of each pearl on the floor.
        float far = HIGH * FAR_ / t; vec2 on = vec2(p.x * far / FAR_, far), cell = vec2((floor((on.x + mod(u_walk.x, STEP)) / STEP) + 0.5) * STEP - mod(u_walk.x, STEP), (floor((on.y - 0.05) / STEP) + 0.5) * STEP), to = on - cell; float r = round_(cell), h = lift(cell);
        float d = length((to - vec2(0.03 + 0.35 * h, -0.02 - 0.10 * h)) * vec2(1.0, 0.8)), dark = r < 0.004 ? 0.0 : rise(r * (1.25 + 3.0 * h), r * 0.2, d) * (0.42 - 0.9 * h) * rise(11.0, 5.0, far);
        c = mix(c, by(vec3(0.46, 0.70, 0.78), vec3(0.0, 0.03, 0.10), vec3(0.0)), clamp(dark, 0.0, 1.0));
    }
    return c;
}
//# MOTES
Mote mote(int i) {
    Mote m; int col = i % 33, row = 25 - i / 33; vec2 on = vec2((float(col) - 16.0 + 0.5) * STEP - mod(u_walk.x, STEP), (float(row) + 0.5) * STEP + 1.08); on.y = (floor(on.y / STEP) + 0.5) * STEP;
    float h = lift(on), r = round_(on), k = FAR_ / on.y; m.at = vec2(on.x * k, TOP - (HIGH - h - r) * k); m.size = vec2(r * k); m.roll = 0.0;
    float w = rise(0.03, 0.20, h); vec3 c = mix(by(vec3(0.93, 0.975, 0.985), vec3(0.20, 0.36, 0.56), vec3(0.05, 0.12, 0.15)), by(vec3(0.36, 0.82, 0.88), vec3(0.22, 0.80, 0.90), vec3(0.08, 0.58, 0.60)), w);
    c = mix(c, mix(u_shade, vec3(1.0), 0.15), 0.35 * w * rise(1.3, 0.2, abs(on.x)));
    float haze = rise(4.5, 10.4, on.y); m.color = vec4(c, u_view.y > 0.5 || abs(m.at.x) > 0.5 * u_view.x + m.size.x ? 0.0 : rise(10.6, 8.0, on.y)); m.look = vec4(2.0, by(0.10, 0.30 + 0.9 * w, 0.2 + 0.9 * w), 0.9, 0.85 * haze); return m;
}
