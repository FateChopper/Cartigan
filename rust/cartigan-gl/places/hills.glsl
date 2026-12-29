//# AIR
vec3 air(float y) { return by(vec3(0.90, 0.97, 0.98), vec3(0.20, 0.33, 0.60), vec3(0.03, 0.07, 0.12)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.84, 0.97, 0.80), vec3(0.03, 0.10, 0.19), vec3(0.0, 0.015, 0.02)), by(0.62, 0.45, 0.45)); }
vec3 place(vec2 p) {
    // The wind goes over the grass, and shadows of clouds after it.
    float t = max(LINE + 0.02 - p.y, 0.02); vec2 on = vec2(p.x / t, LONG / t);
    if (u_view.y > 0.5) {
        vec3 g = plate(vec2(0.5 + 0.30 * p.x, 0.90 - 0.22 * p.y), 5.5).rgb; float w = cloth(vec2(p.x, p.y) * 0.32 + vec2(go(33.0), go(-21.0)), 3.0);
        g = mix(g, by(vec3(0.89, 0.98, 0.85), vec3(0.06, 0.15, 0.25), vec3(0.0, 0.025, 0.03)), by(0.76, 0.55, 0.55)); return dim(g) * (0.955 + 0.09 * w);
    }
    vec4 land = plate(on_plate(p), -0.5);
    vec3 c = heaven(p, by(vec3(0.42, 0.75, 0.97), vec3(0.03, 0.07, 0.24), vec3(0.0, 0.01, 0.04)), by(vec3(0.90, 0.97, 0.98), vec3(0.22, 0.36, 0.64), vec3(0.05, 0.11, 0.20)));
    vec4 cl = clouds(p, 5.0, 0.0); c = mix(c, by(mix(vec3(0.84, 0.93, 0.98), vec3(1.0), rise(0.40, 0.90, cl.r)), vec3(0.34, 0.45, 0.72) * (0.6 + 0.6 * cl.r), vec3(0.05, 0.09, 0.16)), rise(0.05, 0.75, cl.g) * cl.a * by(0.92, 0.55, 0.45));
    float far = exp(-max(on.y - 5.0, 0.0) * 0.035);
    float wind = cloth(on * 0.050 + vec2(go(130.0), go(47.0)), 1.0) - 0.5, shade = rise(0.35, 0.65, cloth(on * 0.012 + vec2(go(17.0), 0.3), 2.0));
    vec3 g = land.rgb * (1.0 + 0.26 * wind * far) * mix(by(0.86, 0.80, 0.80), 1.05, mix(0.75, shade, rise(34.0, 9.0, on.y)));
    return dim(mix(c, g, land.a));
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
    if (u_view.y > 0.5) m.color.a *= 0.0;
    return m;
}
