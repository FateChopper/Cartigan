//# AIR
vec3 air(float y) { return by(vec3(0.98, 0.92, 0.94), vec3(0.24, 0.30, 0.62), vec3(0.03, 0.05, 0.12)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.97, 0.96, 1.0), vec3(0.07, 0.09, 0.27), vec3(0.01, 0.015, 0.04)), by(0.45, 0.72, 0.50)); }
vec3 place(vec2 p) {
    vec2 at = on_plate(p); vec2 sway = 0.7 * (texture(u_sea, at * 0.8 + vec2(go(12.0), go(9.0)), 3.0).xy - 0.5);
    if (u_view.y > 0.5) {
        vec3 g = plate(vec2(0.5 + 0.30 * p.x, 0.93 - 0.25 * p.y) + 0.05 * sway, 5.0).rgb;
        return dim(mix(g, by(vec3(0.95, 0.95, 1.0), vec3(0.08, 0.11, 0.29), vec3(0.0, 0.01, 0.03)), by(0.84, 0.60, 0.60)));
    }
    vec4 land = plate(at + 0.010 * sway, -0.5);
    vec3 c = heaven(p, by(vec3(0.62, 0.68, 0.98), vec3(0.02, 0.03, 0.15), vec3(0.0, 0.0, 0.02)), by(vec3(1.0, 0.90, 0.90), vec3(0.27, 0.32, 0.68), vec3(0.06, 0.08, 0.20)));
    // A pale way of stars across the night.
    float way = (p.y - 0.80 - 0.35 * p.x) * 3.2, milk = exp(-way * way) * (0.5 + cloth(p * 0.7, 1.0)); c += by(vec3(0.0), vec3(0.10, 0.10, 0.20), vec3(0.05, 0.05, 0.11)) * milk;
    // The moon is behind the clouds on the right.
    vec2 to = p - vec2(0.62, 0.56); c += by(vec3(0.10, 0.07, 0.03), vec3(0.22, 0.26, 0.38), vec3(0.08, 0.10, 0.17)) * exp(-dot(to, to) * 9.0);
    // By day the clouds are white, with lilac where they lie in their own shade. A black theme gets only a hint of them.
    float high = land.g; vec3 day = mix(vec3(0.68, 0.64, 0.91), vec3(1.0, 0.975, 0.985), rise(0.28, 0.98, high));
    return dim(mix(c, day * u_mood.x + land.rgb * by(0.0, 1.0, 0.74), land.a));
}
//# THINGS
Thing thing(int i) {
    Thing t; float s = dice(i, 1.0); vec4 a = i == 0 ? vec4(-0.68, 0.60, 0.0, 0.062) : i == 1 ? vec4(0.70, 0.715, 0.0, 0.050) : i == 2 ? vec4(-0.50, 0.80, 0.0, 0.030) : i == 3 ? vec4(0.52, 0.50, 0.0, 0.026) : vec4(-0.80, 0.37, 0.0, 0.028);
    t.at = vec3(a.x * u_view.x * 0.5625, a.y + 0.012 * sw(410.0 + 30.0 * float(i), s), 0.0); t.turn = turn(0.12, 0.65 * sw(280.0 + 20.0 * float(i), s), 0.16 * sw(230.0 + 10.0 * float(i), 0.4 + s)); t.size = vec3(2.0 * a.w);
    t.one = by(vec3(1.0, 0.86, 0.46), vec3(1.0, 0.85, 0.47), vec3(0.92, 0.76, 0.38)); t.two = t.one; t.three = t.one; t.haze = by(0.10, 0.06, 0.05); t.gloss = 1.0; t.shown = 1.0 - u_view.y; return t;
}
//# MOTES
Mote mote(int i) {
    Mote m; m.roll = 0.0;
    if (i < 5) { // light around the big ones
        vec4 a = i == 0 ? vec4(-0.68, 0.60, 0.0, 0.062) : i == 1 ? vec4(0.70, 0.715, 0.0, 0.050) : i == 2 ? vec4(-0.50, 0.80, 0.0, 0.030) : i == 3 ? vec4(0.52, 0.50, 0.0, 0.026) : vec4(-0.80, 0.37, 0.0, 0.028);
        m.at = vec2(a.x * u_view.x * 0.5625, a.y + 0.012 * sw(410.0 + 30.0 * float(i), dice(i, 1.0))); m.size = vec2(a.w * 3.6); m.color = vec4(by(vec3(1.0, 0.96, 0.80), vec3(1.0, 0.86, 0.55), vec3(1.0, 0.80, 0.45)), by(0.55, 0.20, 0.14)); m.look = vec4(0.0, -0.4, 0.0, 0.0);
    } else if (i == 5) { // now and then one falls
        float run = fract(u_phase * 200.0), n = floor(u_phase * 200.0), f = clamp(run * 15.0, 0.0, 1.0); vec2 from = vec2((dice(int(n), 3.0) - 0.5) * 1.1, 0.92 + 0.05 * dice(int(n), 4.0)), way = normalize(vec2(dice(int(n), 5.0) < 0.5 ? -1.0 : 1.0, -0.42));
        m.at = from + way * 0.55 * f; m.size = vec2(0.13, 0.010); m.roll = atan(way.y, way.x); m.color = vec4(1.0, 1.0, 1.0, sin(3.1416 * f) * by(0.7, 0.9, 0.8)); m.look = vec4(9.0, 0.0, 0.0, 0.0);
    } else {
        float s = dice(i, 1.0), k = dice(i, 2.0); m.at = vec2((dice(i, 3.0) - 0.5) * max(u_view.x, 1.0), 0.56 + 0.44 * pow(dice(i, 4.0), 0.8)); float big = pow(k, 5.0);
        m.size = vec2(big > 0.35 ? 0.012 + 0.014 * big : 0.0016 + 0.0016 * k); float tw = 0.62 + 0.38 * sw(500.0 + 40.0 * float(i % 13), s);
        m.color = vec4(mix(vec3(1.0), by(vec3(1.0, 0.95, 0.70), vec3(1.0, 0.88, 0.70), vec3(1.0, 0.88, 0.70)), step(0.7, s)), tw * by(0.75, 0.90, 0.75) * (0.4 + 0.6 * k)); m.look = vec4(big > 0.35 ? 1.0 : 0.0, 0.3, 0.0, 0.0);
    }
    if (u_view.y > 0.5) m.color.a = 0.0;
    return m;
}
//# EXTRA
vec4 extra(vec2 to, float d, float edge) { float x = 0.5 + 0.5 * to.x; return vec4(1.0, 1.0, 1.0, x * x * exp(-square(to.y / max(x, 0.05) * 2.4)) * rise(1.0, 0.94, x)); }
