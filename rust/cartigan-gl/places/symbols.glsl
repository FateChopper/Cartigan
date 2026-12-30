//# AIR
vec3 air(float y) { return by(vec3(0.93, 0.98, 0.99), vec3(0.13, 0.25, 0.42), vec3(0.02, 0.05, 0.07)); }
//# CAST
// Nine things take turns on six places. Every 8 1/3 seconds one leaves and another one comes.
const int KINDS_ = 9, SPOTS = 6;
void turn_(int kind, out vec4 spot, out float grow, out float way, out float s) {
    float steps = u_phase * 360.0; int n = int(floor(steps)) + 360; float since = fract(steps) * 8.3333;
    int m = n - (n - kind) % KINDS_; int age = n - m; int at = m % SPOTS; grow = 1.0; way = 0.0; s = float(at) * 0.37;
    spot = at == 0 ? vec4(-0.76, 0.655, 0.0, 1.0) : at == 1 ? vec4(0.71, 0.335, 0.1, 1.0) : at == 2 ? vec4(-0.60, 0.385, 0.5, 1.0) : at == 3 ? vec4(0.775, 0.685, 0.15, 1.0) : at == 4 ? vec4(-0.80, 0.150, 0.3, 1.0) : vec4(0.56, 0.60, 0.75, 1.0);
    // On one screen the folders and their names stand in front of the lower ones.
    spot = aside(spot); if (u_view.y > 0.5 || u_beside > 0.5 && spot.y < 0.45 || u_view.x < 0.9 && spot.y < 0.66) spot.w = 0.0;
    if (age == 0) { float r = 1.0 - clamp((since - 0.45) / 0.6, 0.0, 1.0); grow = since < 0.45 ? 0.0 : 1.0 - r * r * r + 0.9 * r * (1.0 - r) * (1.0 - r); way = -2.4 * r * r * r; }
    else if (age == SPOTS) { float q = clamp(since / 0.45, 0.0, 1.0); grow = 1.0 - q * q; way = 2.4 * q * q; }
    else if (age > SPOTS) grow = 0.0;
}
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.95, 0.985, 0.99), vec3(0.06, 0.13, 0.25), vec3(0.0, 0.015, 0.02)), by(0.40, 0.72, 0.40)); }
// Six signs of games, as flat shapes: how far outside of each one a place is.
float sign_(vec2 q, int kind) {
    vec2 a = abs(q);
    if (kind == 0) return min(max(a.x - 0.30, a.y - 0.105), max(a.x - 0.105, a.y - 0.30));                       // a cross to steer with
    if (kind == 1) return abs(length(q) - 0.235) - 0.065;                                                         // a ring
    if (kind == 2) { q.y += 0.06; a = abs(q); float r = length(a - vec2(0.135, 0.125)) - 0.150, d = a.x + abs(q.y + 0.03) - 0.0; return q.y > 0.11 - 0.0 * d ? r : max((a.x * 0.80 - q.y * 0.60) - 0.165, min(r, q.y - 0.14)); } // a heart
    if (kind == 3) { vec2 r = max(a - vec2(0.17, 0.17), 0.0); return length(r) + min(max(a.x - 0.17, a.y - 0.17), 0.0) - 0.09; }  // a button
    if (kind == 4) { q.x = a.x; const vec2 u = vec2(0.809017, -0.587785); q -= 2.0 * max(dot(u, q), 0.0) * u; q -= 2.0 * max(dot(vec2(-u.x, u.y), q), 0.0) * vec2(-u.x, u.y); q.x = abs(q.x); q.y -= 0.27; vec2 e = 0.50 * vec2(-u.y, u.x) - vec2(0.0, 1.0); float h = clamp(dot(q, e) / dot(e, e), 0.0, 0.27); return length(q - e * h) * sign(q.y * e.x - q.x * e.y) - 0.035; } // a star
    vec2 r = max(a - vec2(0.17, 0.0), 0.0); return length(r) - 0.125;                                              // a pill
}
// They lie on the wall in slanted rows, pressed into it, and slide along slowly.
float signs(vec2 at, out float lit) {
    vec2 q = mat2(0.94, 0.34, -0.34, 0.94) * at / 0.205 + vec2(go(60.0) * 12.0 + 1.2 * u_walk.x, 0.0); vec2 cell = floor(q); q.x += 0.5 * mod(cell.y, 2.0); cell.x = floor(q.x);
    int kind = int(mod(cell.x + 2.0 * cell.y, 6.0)); float turn_ = 0.35 * sin(mod(cell.x, 12.0) * 2.4 + cell.y * 1.7), s = sin(turn_), c = cos(turn_); vec2 to = mat2(c, s, -s, c) * (fract(q) - 0.5) / 0.92;
    float e = max(u_view.w / 0.205 * 1.8, 0.012), d = sign_(to, kind); lit = rise(e, -e, d) - rise(e, -e, sign_(to + vec2(-0.022, 0.030), kind)); return rise(e, -e, d);
}
vec3 place(vec2 p) {
    vec2 at = sheet(p); float edge, much = u_view.y > 0.5 ? 1.0 : 0.62 * rise(0.05, 0.45, p.y), mark = signs(at, edge), crest = clamp(stir(at), 0.0, 1.0);
    // A bright room. Sun comes through a window and a plant that sways before it.
    float floor_ = u_view.y > 0.5 ? 1.0 : rise(0.40, 0.20, p.y);
    vec3 wall = mix(by(vec3(0.79, 0.905, 0.935), vec3(0.085, 0.175, 0.32), vec3(0.0, 0.020, 0.030)), by(vec3(0.885, 0.955, 0.97), vec3(0.055, 0.115, 0.235), vec3(0.0)), rise(0.0, 1.0, 0.72 - 0.35 * p.x + 0.3 * (p.y - 0.5)));
    vec3 c = mix(wall, by(vec3(0.80, 0.925, 0.945), vec3(0.07, 0.155, 0.29), vec3(0.0, 0.018, 0.026)), floor_ * (u_view.y > 0.5 ? 0.75 : 0.75 + 0.25 * p.y));
    c = mix(c, by(vec3(0.93, 0.98, 0.985), vec3(0.10, 0.20, 0.36), vec3(0.0, 0.025, 0.035)), (u_view.y > 0.5 ? rise(-0.3, 1.0, p.y) : rise(0.20, 0.0, p.y)) * 0.6);
    c = mix(c, by(vec3(0.70, 0.88, 0.925), vec3(0.11, 0.24, 0.41), vec3(0.01, 0.050, 0.062)), mark * much * 0.62); c += by(vec3(0.16), vec3(0.05, 0.08, 0.10), vec3(0.02, 0.04, 0.05)) * -edge * much;
    // A wave of a finger lights them up.
    c = mix(c, by(vec3(0.42, 0.86, 0.90), vec3(0.20, 0.66, 0.80), vec3(0.05, 0.42, 0.46)), mark * crest * by(0.85, 0.50, 0.80));
    // The window: four panes, slanted, and bent where the wall becomes the floor.
    float bend = max(0.30 - p.y, 0.0); vec2 w = vec2(p.x + 0.34 * (p.y - 0.5) + 0.9 * bend, p.y - 0.12 * p.x); w.x -= 0.05 * sw(10.0, 0.0);
    vec2 leaf = w * vec2(0.62, 0.72) + vec2(0.5, 0.15) + 0.010 * vec2(sw(270.0, p.y * 0.3), sw(190.0, 0.2 + p.x * 0.3)); leaf += 0.014 * (vec2(cloth(p * 0.5 + go(60.0), 2.0), cloth(p.yx * 0.5 - go(45.0), 2.0)) - 0.5);
    float shut = texture(u_sky, vec2(leaf.x, 1.0 - leaf.y), 0.0).r, soft = 0.030 + 0.05 * bend, light = 0.0;
    for (int i = 0; i < 2; i++) { vec2 q = abs(vec2(w.x - (i == 0 ? -0.36 : 0.36), abs(w.y - 0.52) - 0.225)) - vec2(0.30, 0.17); light = max(light, rise(soft, -soft, max(q.x, q.y))); }
    light *= mix(1.0, 0.12, shut) * (u_view.y > 0.5 ? 0.0 : 0.7);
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
    t.at = vec3(a.x * u_view.x * 0.5625 + 0.008 * sw(310.0, s) - 0.030 * clamp(u_walk.y, -1.5, 1.5), a.y + 0.014 * sw(520.0, s), -0.4 * a.z); t.turn = turn(0.22 + 0.09 * sw(400.0, s + 0.4), 0.42 * sw(270.0, s) + way + 1.6 * length(push(a.xy)), (left ? 0.15 : -0.15) + 0.08 * sw(230.0, s)); t.haze = by(0.04, 0.10, 0.18) + 0.22 * a.z; t.gloss = 1.0; return t;
}
//# MOTES
Mote mote(int kind) {
    // Their shadows on the wall.
    Mote m; vec4 a; float grow, way, s; turn_(kind, a, grow, way, s); m.at = vec2(a.x * u_view.x * 0.5625 + 0.008 * sw(310.0, s) - 0.020 * clamp(u_walk.y, -1.5, 1.5) + 0.045, a.y - 0.055 + 0.010 * sw(520.0, s)); m.size = slim() * vec2(0.145, 0.125) * (1.0 - 0.25 * a.z) * max(grow, 0.001) * (0.6 + 0.4 * abs(cos(way))); m.roll = a.x < 0.0 ? 0.15 : -0.15;
    m.color = vec4(by(vec3(0.42, 0.66, 0.76), vec3(0.0, 0.03, 0.10), vec3(0.0)), a.w * by(0.34, 0.42, 0.5) * step(0.004, grow)); m.look = vec4(0.0, -0.15, 0.0, 0.0); return m;
}
