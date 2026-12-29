//# AIR
vec3 air(float y) { return by(vec3(0.93, 0.98, 0.99), vec3(0.13, 0.25, 0.42), vec3(0.02, 0.05, 0.07)); }
//# CAST
// Nine things take turns on six places. Every 8 1/3 seconds one leaves and another one comes.
const int KINDS_ = 9, SPOTS = 6;
void turn_(int kind, out vec4 spot, out float grow, out float way, out float s) {
    float steps = u_phase * 360.0; int n = int(floor(steps)) + 360; float since = fract(steps) * 8.3333;
    int m = n - (n - kind) % KINDS_; int age = n - m; int at = m % SPOTS; grow = 1.0; way = 0.0; s = float(at) * 0.37;
    spot = at == 0 ? vec4(-0.76, 0.655, 0.0, 1.0) : at == 1 ? vec4(0.71, 0.335, 0.1, 1.0) : at == 2 ? vec4(-0.60, 0.385, 0.5, 1.0) : at == 3 ? vec4(0.775, 0.685, 0.15, 1.0) : at == 4 ? vec4(-0.80, 0.150, 0.3, 1.0) : vec4(0.56, 0.60, 0.75, 1.0);
    if (u_view.y > 0.5) spot.w = 0.0;
    if (age == 0) { float r = 1.0 - clamp((since - 0.45) / 0.6, 0.0, 1.0); grow = since < 0.45 ? 0.0 : 1.0 - r * r * r + 0.9 * r * (1.0 - r) * (1.0 - r); way = -2.4 * r * r * r; }
    else if (age == SPOTS) { float q = clamp(since / 0.45, 0.0, 1.0); grow = 1.0 - q * q; way = 2.4 * q * q; }
    else if (age > SPOTS) grow = 0.0;
}
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.95, 0.985, 0.99), vec3(0.06, 0.13, 0.25), vec3(0.0, 0.015, 0.02)), by(0.40, 0.45, 0.40)); }
vec3 place(vec2 p) {
    // A bright room. Sun comes through a window and a plant that sways before it.
    float floor_ = u_view.y > 0.5 ? 0.0 : rise(0.40, 0.20, p.y);
    vec3 wall = mix(by(vec3(0.79, 0.905, 0.935), vec3(0.085, 0.175, 0.32), vec3(0.0, 0.020, 0.030)), by(vec3(0.885, 0.955, 0.97), vec3(0.055, 0.115, 0.235), vec3(0.0)), rise(0.0, 1.0, 0.72 - 0.35 * p.x + 0.3 * (p.y - 0.5)));
    vec3 c = mix(wall, by(vec3(0.80, 0.925, 0.945), vec3(0.07, 0.155, 0.29), vec3(0.0, 0.018, 0.026)), floor_ * (0.75 + 0.25 * p.y));
    c = mix(c, by(vec3(0.93, 0.98, 0.985), vec3(0.10, 0.20, 0.36), vec3(0.0, 0.025, 0.035)), rise(0.20, 0.0, p.y) * 0.6);
    // The window: four panes, slanted, and bent where the wall becomes the floor.
    float bend = max(0.30 - p.y, 0.0); vec2 w = vec2(p.x + 0.34 * (p.y - 0.5) + 0.9 * bend, p.y - 0.12 * p.x); w.x -= 0.05 * sw(10.0, 0.0);
    vec2 leaf = w * vec2(0.62, 0.72) + vec2(0.5, 0.15) + 0.010 * vec2(sw(270.0, p.y * 0.3), sw(190.0, 0.2 + p.x * 0.3)); leaf += 0.014 * (vec2(cloth(p * 0.5 + go(60.0), 2.0), cloth(p.yx * 0.5 - go(45.0), 2.0)) - 0.5);
    float shut = texture(u_sky, vec2(leaf.x, 1.0 - leaf.y), 0.0).r, soft = 0.030 + 0.05 * bend, light = 0.0;
    for (int i = 0; i < 2; i++) { vec2 q = abs(vec2(w.x - (i == 0 ? -0.36 : 0.36), abs(w.y - 0.52) - 0.225)) - vec2(0.30, 0.17); light = max(light, rise(soft, -soft, max(q.x, q.y))); }
    light *= mix(1.0, 0.12, shut) * (u_view.y > 0.5 ? 0.35 : 1.0);
    return c + by(vec3(0.125, 0.075, 0.030), vec3(0.085, 0.130, 0.170), vec3(0.022, 0.055, 0.060)) * light;
}
//# THINGS
Thing thing(int kind) {
    Thing t; vec4 a; float grow, way, s; turn_(kind, a, grow, way, s); bool left = a.x < 0.0;
    vec3 body = by(vec3(0.60, 0.86, 0.95), vec3(0.40, 0.70, 0.88), vec3(0.20, 0.47, 0.55)), white = by(vec3(1.0), vec3(0.88, 0.96, 1.0), vec3(0.60, 0.80, 0.84)), rose = by(vec3(1.0, 0.55, 0.65), vec3(0.98, 0.52, 0.64), vec3(0.70, 0.36, 0.45)), sun = by(vec3(1.0, 0.82, 0.42), vec3(1.0, 0.78, 0.42), vec3(0.72, 0.55, 0.27)), mint = by(vec3(0.52, 0.89, 0.80), vec3(0.36, 0.80, 0.74), vec3(0.18, 0.52, 0.47));
    float part = 1.0; t.one = body; t.two = white; t.three = rose;
    if (kind == 1) { part = 0.86; t.one = rose; } else if (kind == 2) { t.one = mint; } else if (kind == 3) { part = 0.76; t.one = sun; t.two = mix(sun, vec3(1.0), 0.35); t.three = white; } else if (kind == 4) { part = 1.06; t.one = white; t.two = body; }
    else if (kind == 5) { part = 0.92; t.one = mix(white, body, 0.25); t.two = body; t.three = white; } else if (kind == 7) { part = 0.92; t.one = sun; t.two = white; } else if (kind == 8) part = 0.84;
    float beat = kind == 1 ? 0.05 * max(sin(TAU * 2.0 * go(600.0)), 0.0) * step(go(600.0), 0.5) : 0.0;
    t.size = slim() * vec3(0.225 * part * (1.0 - 0.28 * a.z) * max(grow, 0.0) * (1.0 + beat)); t.shown = a.w * step(0.004, grow);
    t.at = vec3(a.x * u_view.x * 0.5625 + 0.008 * sw(310.0, s), a.y + 0.014 * sw(520.0, s), -0.4 * a.z); t.turn = turn(0.22 + 0.09 * sw(400.0, s + 0.4), 0.42 * sw(270.0, s) + way, (left ? 0.15 : -0.15) + 0.08 * sw(230.0, s)); t.haze = by(0.04, 0.10, 0.18) + 0.22 * a.z; t.gloss = 1.0; return t;
}
//# MOTES
Mote mote(int kind) {
    // Their shadows on the wall.
    Mote m; vec4 a; float grow, way, s; turn_(kind, a, grow, way, s); m.at = vec2(a.x * u_view.x * 0.5625 + 0.008 * sw(310.0, s) + 0.045, a.y - 0.055 + 0.010 * sw(520.0, s)); m.size = slim() * vec2(0.145, 0.125) * (1.0 - 0.25 * a.z) * max(grow, 0.001) * (0.6 + 0.4 * abs(cos(way))); m.roll = a.x < 0.0 ? 0.15 : -0.15;
    m.color = vec4(by(vec3(0.42, 0.66, 0.76), vec3(0.0, 0.03, 0.10), vec3(0.0)), a.w * by(0.34, 0.42, 0.5) * step(0.004, grow)); m.look = vec4(0.0, -0.15, 0.0, 0.0); return m;
}
