//# AIR
vec3 air(float y) { return by(vec3(1.0, 0.95, 0.96), vec3(0.33, 0.29, 0.56), vec3(0.05, 0.04, 0.10)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.89, 0.97, 0.90), vec3(0.06, 0.10, 0.20), vec3(0.0, 0.015, 0.02)), by(0.55, 0.45, 0.45)); }
vec3 place(vec2 p) {
    float t = max(LINE + 0.02 - p.y, 0.02); vec2 on = vec2(p.x / t, LONG / t);
    if (u_view.y > 0.5) {
        vec3 g = plate(vec2(0.5 + 0.30 * p.x, 0.92 - 0.24 * p.y), 5.5).rgb; float w = cloth(vec2(p.x, p.y) * 0.30 + vec2(go(27.0), go(-15.0)), 3.0);
        return dim(mix(g, mix(by(vec3(1.0, 0.92, 0.95), vec3(0.16, 0.13, 0.32), vec3(0.03, 0.015, 0.05)), by(vec3(0.92, 0.98, 0.93), vec3(0.09, 0.15, 0.27), vec3(0.0, 0.02, 0.03)), w), by(0.78, 0.65, 0.65)));
    }
    vec4 land = plate(on_plate(p), -0.5);
    vec3 c = heaven(p, by(vec3(0.70, 0.86, 1.0), vec3(0.06, 0.06, 0.24), vec3(0.0, 0.0, 0.03)), by(vec3(1.0, 0.95, 0.96), vec3(0.36, 0.30, 0.58), vec3(0.09, 0.06, 0.16)));
    vec4 cl = clouds(p, 4.0, 1.0); c = mix(c, by(vec3(1.0, 0.99, 1.0), vec3(0.50, 0.42, 0.68), vec3(0.10, 0.07, 0.16)), rise(0.05, 0.75, cl.g) * cl.a * by(0.85, 0.45, 0.4));
    float wind = cloth(on * 0.050 + vec2(go(110.0), go(40.0)), 1.0) - 0.5;
    // Light falls through the branches in long soft rays.
    float ray = cloth(vec2((p.x + 0.55 * p.y) * 0.32 + go(6.0), 0.2 + go(4.0)), 2.0); float fall = rise(0.52, 0.80, ray) * rise(0.0, 0.5, p.y) * rise(1.1, 0.5, p.y);
    vec3 g = mix(c, land.rgb * (1.0 + 0.16 * wind * exp(-max(on.y - 5.0, 0.0) * 0.035)), land.a);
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
