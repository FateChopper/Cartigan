//# AIR
vec3 air(float y) { return by(vec3(1.0, 0.95, 0.96), vec3(0.33, 0.29, 0.56), vec3(0.05, 0.04, 0.10)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(1.0, 0.945, 0.96), vec3(0.10, 0.07, 0.20), vec3(0.0, 0.015, 0.02)), by(0.45, 0.74, 0.45)); }
vec3 place(vec2 p) {
    vec2 at = sheet(p); float t = max(LINE + 0.02 - at.y, 0.02); vec2 on = vec2(at.x * LONG, LONG) / t;
    vec4 lawn = land(at, u_view.y > 0.5 ? 0.0 : -0.5); vec3 c = air(0.0);
    if (u_view.y < 0.5) {
        c = heaven(p, by(vec3(0.72, 0.87, 1.0), vec3(0.06, 0.06, 0.24), vec3(0.0, 0.0, 0.03)), by(vec3(1.0, 0.96, 0.97), vec3(0.36, 0.30, 0.58), vec3(0.09, 0.06, 0.16)));
        vec4 cl = clouds(vec2(p.x + 0.04 * u_walk.x, p.y), 4.0, 2.0); c = mix(c, by(vec3(1.0, 0.99, 1.0), vec3(0.50, 0.42, 0.68), vec3(0.10, 0.07, 0.16)), rise(0.15, 0.85, cl.g) * cl.a * by(0.80, 0.45, 0.4));
    }
    float wind = cloth(vec2(on.x + u_walk.x, on.y) * 0.030 + vec2(go(45.0), go(21.0)), 2.0) - 0.5, near_ = rise(0.42, 0.80, t);
    vec3 g = lawn.rgb * by(vec3(1.0), vec3(1.08, 0.78, 1.06) * (1.0 - 0.35 * near_), vec3(1.0)) * (1.0 + 0.12 * wind);
    g = mix(g, by(vec3(1.0, 0.94, 0.955), vec3(0.17, 0.12, 0.31), vec3(0.02, 0.01, 0.03)), near_ * by(0.40, 0.35, 0.50));
    g += by(vec3(0.02, 0.12, 0.09), vec3(0.14, 0.09, 0.14), vec3(0.06, 0.03, 0.06)) * roll(on);
    return dim(mix(c, g, lawn.a));
}
//# THINGS
Thing thing(int i) {
    // Petals fall and turn over in the wind.
    Thing t; float s = dice(i, 1.0), r = floor(54.0 + 40.0 * dice(i, 2.0)), run = fract(u_phase * r + s), near = dice(i, 3.0); float x = dice(i, 4.0);
    t.at = vec3((x - 0.5) * (u_view.x + 0.5) + 0.60 * (run - 0.5) + 0.05 * sw(r * 4.0, s), 1.08 - 2.04 * run + 0.02 * sw(r * 5.0, s), -0.9 + 1.2 * near);
    // None of them right in front of the name.
    t.at.x += 0.30 * sign(t.at.x) * exp(-square(t.at.x / 0.45)) * rise(0.60, 0.25, t.at.y) * step(0.0, t.at.y);
    // A wave blows them away.
    t.at.xy += 0.10 * push(t.at.xy);
    t.turn = turn(TAU * fract(u_phase * r * 3.0 + s), 1.2 * sw(r * 2.0, s), TAU * s + 1.0 * sw(r * 2.0, 0.3)); t.size = vec3((0.030 + 0.020 * near) * by(1.0, 1.0, 1.0));
    t.one = by(mix(vec3(1.0, 0.72, 0.82), vec3(1.0, 0.86, 0.91), dice(i, 5.0)), vec3(0.95, 0.68, 0.84), vec3(0.75, 0.48, 0.62)); t.two = t.one; t.three = t.one; t.haze = 0.30 * (1.0 - near); t.gloss = 0.25; t.shown = 1.0; return t;
}
