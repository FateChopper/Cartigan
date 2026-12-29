//# AIR
vec3 air(float y) { return by(vec3(1.0, 0.95, 0.96), vec3(0.33, 0.29, 0.56), vec3(0.05, 0.04, 0.10)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(1.0, 0.945, 0.96), vec3(0.10, 0.07, 0.20), vec3(0.0, 0.015, 0.02)), by(0.55, 0.45, 0.45)); }
vec3 place(vec2 p) {
    float t = max(LINE + 0.02 - p.y, 0.02); vec2 on = vec2(p.x / t, LONG / t);
    if (u_view.y > 0.5) {
        vec3 g = plate(vec2(0.5 + 0.30 * p.x, 0.92 - 0.24 * p.y), 5.5).rgb; float w = cloth(vec2(p.x, p.y) * 0.30 + vec2(go(27.0), go(-15.0)), 3.0);
        return dim(mix(g, mix(by(vec3(1.0, 0.87, 0.915), vec3(0.25, 0.15, 0.36), vec3(0.07, 0.02, 0.07)), by(vec3(1.0, 0.955, 0.955), vec3(0.15, 0.12, 0.30), vec3(0.02, 0.01, 0.03)), w), by(0.97, 0.85, 0.80)));
    }
    vec4 land = plate(on_plate(p), -0.5);
    vec3 c = heaven(p, by(vec3(0.70, 0.86, 1.0), vec3(0.06, 0.06, 0.24), vec3(0.0, 0.0, 0.03)), by(vec3(1.0, 0.95, 0.96), vec3(0.36, 0.30, 0.58), vec3(0.09, 0.06, 0.16)));
    vec4 cl = clouds(p, 4.0, 1.0); c = mix(c, by(vec3(1.0, 0.99, 1.0), vec3(0.50, 0.42, 0.68), vec3(0.10, 0.07, 0.16)), rise(0.05, 0.75, cl.g) * cl.a * by(0.85, 0.45, 0.4));
    // Fallen petals lie in drifts, more of them under the trees. Only on what is green.
    float drift = cloth(on * 0.050, 1.0), pale = rise(0.36, 0.66, drift + 0.10 * abs(p.x)) * by(0.88, 0.62, 0.55);
    vec3 fallen = by(vec3(0.99, 0.70, 0.80), vec3(0.46, 0.28, 0.52), vec3(0.16, 0.07, 0.15)) * (0.55 + 0.75 * land.g / max(by(0.62, 0.22, 0.07), 0.01));
    // Light falls through the branches in long soft rays.
    float ray = cloth(vec2((p.x + 0.55 * p.y) * 0.32 + go(6.0), 0.2 + go(4.0)), 2.0); float fall = rise(0.52, 0.80, ray) * rise(0.0, 0.5, p.y) * rise(1.1, 0.5, p.y);
    vec3 g = mix(c, mix(land.rgb, min(fallen, by(vec3(1.0, 0.86, 0.91), vec3(0.62, 0.42, 0.66), vec3(0.24, 0.12, 0.22))), pale * rise(LINE + 0.01, LINE - 0.10, p.y) * rise(0.0, by(0.10, 0.03, 0.01), land.g - max(land.r, land.b))), land.a);
    return dim(g + by(vec3(0.16, 0.14, 0.10), vec3(0.05, 0.05, 0.10), vec3(0.03, 0.03, 0.06)) * fall);
}
//# THINGS
Thing thing(int i) {
    // Petals fall and turn over in the wind.
    Thing t; float s = dice(i, 1.0), r = floor(90.0 + 70.0 * dice(i, 2.0)), run = fract(u_phase * r + s), near = dice(i, 3.0); float x = dice(i, 4.0);
    t.at = vec3((x - 0.5) * (u_view.x + 0.5) + 0.40 * (run - 0.5) + 0.05 * sw(r * 4.0, s), 1.08 - 1.16 * run + 0.02 * sw(r * 5.0, s), -0.9 + 1.2 * near);
    // None of them right in front of the name.
    t.at.x += 0.30 * sign(t.at.x) * exp(-square(t.at.x / 0.45)) * rise(0.60, 0.25, t.at.y);
    t.turn = turn(TAU * fract(u_phase * r * 3.0 + s), 1.2 * sw(r * 2.0, s), TAU * s + 1.0 * sw(r * 2.0, 0.3)); t.size = vec3((0.030 + 0.020 * near) * by(1.0, 1.0, 1.0));
    t.one = by(mix(vec3(1.0, 0.72, 0.82), vec3(1.0, 0.86, 0.91), dice(i, 5.0)), vec3(0.95, 0.68, 0.84), vec3(0.75, 0.48, 0.62)); t.two = t.one; t.three = t.one; t.haze = 0.30 * (1.0 - near); t.gloss = 0.25; t.shown = u_view.y > 0.5 ? (i < 5 ? 1.0 : 0.0) : 1.0; return t;
}
