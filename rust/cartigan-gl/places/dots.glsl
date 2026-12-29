//# AIR
vec3 air(float y) { return by(vec3(0.93, 0.98, 0.99), vec3(0.10, 0.21, 0.38), vec3(0.01, 0.03, 0.05)); }
//# FIELD
const float TOP = 0.80, HIGH = 0.62, FAR_ = 1.8, STEP = 0.36;
// How high a pearl lies: two long waves that cross each other, and a soft hill that wanders.
float lift(vec2 at) {
    float a = sin(TAU * (at.x * 0.13 + at.y * 0.10 - go(250.0))), b = sin(TAU * (at.x * -0.09 + at.y * 0.17 - go(180.0) + 0.3));
    return 0.13 * (0.5 + 0.5 * a) * (0.5 + 0.5 * a) + 0.10 * (0.5 + 0.5 * b) * (0.5 + 0.5 * b);
}
float round_(vec2 at) { return 0.080 * (1.0 - rise(1.55, 0.95, abs(at.x)) * rise(3.1, 2.7, at.y)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.965, 0.99, 0.995), vec3(0.06, 0.14, 0.27), vec3(0.0, 0.012, 0.018)), by(0.55, 0.50, 0.50)); }
vec3 place(vec2 p) {
    vec3 up = by(vec3(0.84, 0.94, 0.965), vec3(0.07, 0.15, 0.30), vec3(0.0, 0.010, 0.016)), low = by(vec3(0.965, 0.99, 0.995), vec3(0.09, 0.19, 0.35), vec3(0.0, 0.022, 0.030));
    vec3 c = mix(low, up, rise(0.25, 1.0, p.y));
    if (u_view.y > 0.5) {
        // Seen from above: small dots, like the paper of a sketchbook.
        vec2 q = p / 0.074; vec2 cell = floor(q), to = fract(q) - 0.5; float w = 0.5 + 0.5 * sin(TAU * (cell.x * 0.05 + cell.y * 0.035 - go(250.0))); w *= w;
        float r = 0.10 + 0.05 * w, d = length(to), e = u_view.w / 0.074; c = by(vec3(0.945, 0.982, 0.99), vec3(0.07, 0.155, 0.30), vec3(0.0, 0.014, 0.020));
        return mix(c, mix(by(vec3(0.79, 0.91, 0.94), vec3(0.13, 0.26, 0.43), vec3(0.03, 0.10, 0.13)), by(vec3(0.60, 0.88, 0.92), vec3(0.16, 0.43, 0.58), vec3(0.04, 0.27, 0.31)), w), rise(r + e, r - e, d) * 0.75);
    }
    float t = TOP - p.y;
    if (t > 0.02) {
        // The shadow of each pearl on the floor.
        float far = HIGH * FAR_ / t; vec2 on = vec2(p.x * far / FAR_, far), cell = vec2((floor(on.x / STEP) + 0.5) * STEP, (floor((on.y - 0.05) / STEP) + 0.5) * STEP), to = on - cell; float r = round_(cell), h = lift(cell);
        float d = length((to - vec2(0.03 + 0.35 * h, -0.02 - 0.10 * h)) * vec2(1.0, 0.8)), dark = r < 0.004 ? 0.0 : rise(r * (1.25 + 3.0 * h), r * 0.2, d) * (0.42 - 0.9 * h) * rise(11.0, 5.0, far);
        c = mix(c, by(vec3(0.46, 0.70, 0.78), vec3(0.0, 0.03, 0.10), vec3(0.0)), clamp(dark, 0.0, 1.0));
    }
    return c;
}
//# MOTES
Mote mote(int i) {
    Mote m; int col = i % 33, row = 25 - i / 33; vec2 on = vec2((float(col) - 16.0 + 0.5) * STEP, (float(row) + 0.5) * STEP + 1.08); on.y = (floor(on.y / STEP) + 0.5) * STEP;
    float h = lift(on), r = round_(on), k = FAR_ / on.y; m.at = vec2(on.x * k, TOP - (HIGH - h - r) * k); m.size = vec2(r * k); m.roll = 0.0;
    float w = rise(0.03, 0.20, h); vec3 c = mix(by(vec3(0.93, 0.975, 0.985), vec3(0.20, 0.36, 0.56), vec3(0.05, 0.12, 0.15)), by(vec3(0.36, 0.82, 0.88), vec3(0.22, 0.80, 0.90), vec3(0.08, 0.58, 0.60)), w);
    c = mix(c, mix(u_shade, vec3(1.0), 0.15), 0.35 * w * rise(1.3, 0.2, abs(on.x)));
    float haze = rise(4.5, 10.4, on.y); m.color = vec4(c, u_view.y > 0.5 || abs(m.at.x) > 0.5 * u_view.x + m.size.x ? 0.0 : rise(10.6, 8.0, on.y)); m.look = vec4(2.0, by(0.10, 0.30 + 0.9 * w, 0.2 + 0.9 * w), 0.9, 0.85 * haze); return m;
}
