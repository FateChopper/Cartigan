//# AIR
vec3 air(float y) { return by(vec3(0.90, 0.97, 0.98), vec3(0.20, 0.33, 0.60), vec3(0.03, 0.07, 0.12)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.84, 0.97, 0.80), vec3(0.03, 0.10, 0.19), vec3(0.0, 0.015, 0.02)), by(0.50, 0.62, 0.45)); }
vec3 place(vec2 p) {
    // One lawn, from the hills on the upper screen down to the flowers under your fingers.
    vec2 at = sheet(p); float t = max(LINE + 0.02 - at.y, 0.02); vec2 on = vec2(at.x * LONG, LONG) / t;
    vec4 lawn = land(at, u_view.y > 0.5 ? 0.0 : -0.5); vec3 c = air(0.0);
    if (u_view.y < 0.5) {
        c = heaven(p, by(vec3(0.46, 0.78, 0.98), vec3(0.03, 0.07, 0.24), vec3(0.0, 0.01, 0.04)), by(vec3(0.92, 0.98, 0.99), vec3(0.22, 0.36, 0.64), vec3(0.05, 0.11, 0.20)));
        vec4 cl = clouds(vec2(p.x + 0.04 * u_walk.x, p.y), 5.0, 2.0); c = mix(c, by(vec3(1.0), vec3(0.30, 0.42, 0.70), vec3(0.05, 0.09, 0.16)), rise(0.15, 0.85, cl.g) * cl.a * by(0.80, 0.45, 0.40));
    }
    // The wind goes over the grass in long soft waves, and those of a finger run through it.
    float wind = cloth(vec2(on.x + u_walk.x, on.y) * 0.030 + vec2(go(60.0), go(27.0)), 2.0) - 0.5, near_ = rise(0.42, 0.80, t);
    vec3 g = lawn.rgb * by(vec3(1.0, 1.01, 0.95), vec3(0.46, 0.80, 0.98), vec3(0.50, 0.85, 0.90)) * (1.0 + 0.20 * wind);
    g = mix(g, by(vec3(0.87, 0.97, 0.81), vec3(0.05, 0.16, 0.24), vec3(0.0, 0.025, 0.03)), near_ * by(0.42, 0.60, 0.50));
    // At night the flowers catch what light there is.
    g += by(vec3(0.0), vec3(0.40, 0.42, 0.42), vec3(0.24, 0.26, 0.27)) * rise(0.40, 0.56, lawn.r) * (0.35 + 0.65 * u_view.y);
    g += by(vec3(0.16, 0.13, 0.12), vec3(0.08, 0.13, 0.13), vec3(0.03, 0.07, 0.07)) * roll(on);
    return dim(mix(c, g, lawn.a));
}
//# MOTES
Mote mote(int i) {
    // Seeds of dandelions by day, fireflies by night.
    Mote m; float s = dice(i, 1.0), fly = floor(24.0 + 22.0 * dice(i, 2.0)), run = fract(u_phase * fly + s), near = dice(i, 3.0);
    float side = dice(i, 4.0) < 0.5 ? -1.0 : 1.0; vec2 day = vec2((run - 0.5) * (u_view.x + 0.2), 0.34 + 0.42 * dice(i, 5.0) + 0.05 * sw(300.0 + 20.0 * float(i % 7), s));
    vec2 night = vec2(side * u_view.x * (0.27 + 0.20 * dice(i, 6.0)) + 0.05 * sw(170.0 + 10.0 * float(i % 5), s), 0.10 + 0.36 * dice(i, 7.0) + 0.03 * sw(230.0 + 10.0 * float(i % 6), 0.3 + s));
    m.at = mix(night, day, step(0.5, u_mood.x)); m.size = vec2(mix(0.010 + 0.008 * near, 0.0035 + 0.0035 * near, step(0.5, u_mood.x))); m.roll = 0.0;
    float blink = rise(-0.2, 0.7, sw(420.0 + 30.0 * float(i % 5), s)), in_ = rise(0.0, 0.06, run) * rise(1.0, 0.94, run);
    m.color = vec4(by(vec3(1.0), vec3(1.0, 0.93, 0.55), vec3(0.85, 0.80, 0.40)), by(0.85 * in_, blink, 0.8 * blink)); m.look = vec4(0.0, by(0.55, 0.0, 0.0), 0.0, 0.0);
    if (i % 3 == 0) m.at.y -= 0.80;
    m.at += 0.05 * push(m.at);
    return m;
}
