//# AIR
vec3 air(float y) { return by(vec3(0.98, 0.92, 0.94), vec3(0.24, 0.30, 0.62), vec3(0.03, 0.05, 0.12)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.97, 0.96, 1.0), vec3(0.07, 0.09, 0.27), vec3(0.01, 0.015, 0.04)), by(0.45, 0.86, 0.50)); }
vec3 place(vec2 p) {
    // One soft floor of clouds, from the horizon down to right below you.
    vec2 at = sheet(p), sway = 0.7 * (texture(u_sea, vec2(at.x + 0.10 * u_walk.x, at.y) * 0.4 + vec2(go(12.0), go(9.0)), 3.0).xy - 0.5); float t = max(LINE + 0.02 - at.y, 0.02); vec2 on = vec2(at.x * LONG, LONG) / t;
    vec4 floor_ = land(vec2(at.x, at.y) + 0.030 * sway, u_view.y > 0.5 ? 1.0 : 1.6); vec3 c = air(0.0);
    if (u_view.y < 0.5) {
        c = heaven(p, by(vec3(0.62, 0.68, 0.98), vec3(0.02, 0.03, 0.15), vec3(0.0, 0.0, 0.02)), by(vec3(1.0, 0.92, 0.93), vec3(0.27, 0.32, 0.68), vec3(0.06, 0.08, 0.20)));
        // The moon is behind the clouds on the right.
        vec2 to = p - vec2(0.62, 0.56); c += by(vec3(0.10, 0.07, 0.03), vec3(0.16, 0.20, 0.30), vec3(0.08, 0.10, 0.17)) * exp(-dot(to, to) * 9.0);
    }
    // By day they are white, with a tint where they lie in their own shade. A black theme gets only a hint of them.
    float near_ = rise(0.42, 0.80, t); vec3 day = mix(vec3(0.74, 0.70, 0.95), vec3(1.0), rise(0.30, 0.98, floor_.g - 0.24 * roll(on))), night = floor_.rgb * by(vec3(0.0), vec3(0.80, 0.84, 1.12) * (1.0 - 0.52 * near_), vec3(0.74)) + by(vec3(0.0), vec3(0.10, 0.12, 0.17), vec3(0.05, 0.06, 0.09)) * roll(on);
    vec3 g = mix(day * u_mood.x + night, by(vec3(0.95, 0.95, 1.0), vec3(0.08, 0.11, 0.29), vec3(0.0, 0.01, 0.03)), near_ * by(0.30, 0.40, 0.55));
    g *= shape(floor_, on_plate(at + 0.030 * sway), by(0.7, 1.4, 1.2));
    return dim(mix(c, g, floor_.a));
}
//# THINGS
Thing thing(int i) {
    // Five on the upper screen, three more on the lower one.
    if (u_view.y > 0.5) { i += 5; if (i > 7) return none(); }
    Thing t; float s = dice(i, 1.0); vec4 a = i == 0 ? vec4(-0.68, 0.60, 0.0, 0.062) : i == 1 ? vec4(0.70, 0.715, 0.0, 0.050) : i == 2 ? vec4(-0.50, 0.80, 0.0, 0.030) : i == 3 ? vec4(0.52, 0.50, 0.0, 0.026) : i == 4 ? vec4(-0.80, 0.37, 0.0, 0.028) : i == 5 ? vec4(0.385, -0.455, 0.0, 0.036) : i == 6 ? vec4(-0.415, -0.13, 0.0, 0.030) : vec4(-0.165, -0.735, 0.0, 0.030);
    a = aside(a); t.at = vec3(a.x * (i < 5 ? u_view.x * 0.5625 : 1.0), a.y + 0.012 * sw(410.0 + 30.0 * float(i), s), 0.0); t.turn = turn(0.12, 0.65 * sw(280.0 + 20.0 * float(i), s), 0.16 * sw(230.0 + 10.0 * float(i), 0.4 + s)); t.size = vec3(2.0 * a.w);
    t.one = by(vec3(1.0, 0.86, 0.46), vec3(1.0, 0.85, 0.47), vec3(0.92, 0.76, 0.38)); t.two = t.one; t.three = t.one; t.haze = i < 5 ? by(0.10, 0.06, 0.05) : by(0.25, 0.30, 0.30); t.gloss = 1.0; t.shown = 1.0;
    // They swing after the folders, and a wave makes them spin.
    vec2 o = push(t.at.xy); t.at.xy += 0.03 * o - vec2(0.020 * clamp(u_walk.y, -1.5, 1.5), 0.0); t.turn = turn(0.12, 0.65 * sw(280.0 + 20.0 * float(i), s) + 1.3 * length(o), 0.16 * sw(230.0 + 10.0 * float(i), 0.4 + s) - 0.25 * clamp(u_walk.y, -1.5, 1.5)); return t;
}
//# MOTES
Mote mote(int i) {
    Mote m; m.roll = 0.0;
    if (i < 8) { // light around the big ones
        vec4 a = i == 0 ? vec4(-0.68, 0.60, 0.0, 0.062) : i == 1 ? vec4(0.70, 0.715, 0.0, 0.050) : i == 2 ? vec4(-0.50, 0.80, 0.0, 0.030) : i == 3 ? vec4(0.52, 0.50, 0.0, 0.026) : i == 4 ? vec4(-0.80, 0.37, 0.0, 0.028) : i == 5 ? vec4(0.385, -0.455, 0.0, 0.036) : i == 6 ? vec4(-0.415, -0.13, 0.0, 0.030) : vec4(-0.165, -0.735, 0.0, 0.030);
        a = aside(a); m.at = vec2(a.x * (i < 5 ? u_view.x * 0.5625 : 1.0), a.y + 0.012 * sw(410.0 + 30.0 * float(i), dice(i, 1.0))); m.size = vec2(a.w * 3.6); m.color = vec4(by(vec3(1.0, 0.96, 0.80), vec3(1.0, 0.86, 0.55), vec3(1.0, 0.80, 0.45)), by(0.55, 0.20, 0.14)); m.look = vec4(0.0, -0.4, 0.0, 0.0);
    } else if (i == 8) { // now and then one falls
        float run = fract(u_phase * 200.0), n = floor(u_phase * 200.0), f = clamp(run * 15.0, 0.0, 1.0); vec2 from = vec2((dice(int(n), 3.0) - 0.5) * 1.1, 0.92 + 0.05 * dice(int(n), 4.0)), way = normalize(vec2(dice(int(n), 5.0) < 0.5 ? -1.0 : 1.0, -0.42));
        m.at = from + way * 0.55 * f; m.size = vec2(0.13, 0.010); m.roll = atan(way.y, way.x); m.color = vec4(1.0, 1.0, 1.0, sin(3.1416 * f) * by(0.7, 0.9, 0.8)); m.look = vec4(9.0, 0.0, 0.0, 0.0);
    } else {
        float s = dice(i, 1.0), k = dice(i, 2.0); m.at = vec2((dice(i, 3.0) - 0.5) * max(u_view.x, 1.0), 0.56 + 0.44 * pow(dice(i, 4.0), 0.8)); float big = pow(k, 5.0);
        m.size = vec2(big > 0.35 ? 0.012 + 0.014 * big : 0.0016 + 0.0016 * k); float tw = 0.62 + 0.38 * sw(500.0 + 40.0 * float(i % 13), s);
        m.color = vec4(mix(vec3(1.0), by(vec3(1.0, 0.95, 0.70), vec3(1.0, 0.88, 0.70), vec3(1.0, 0.88, 0.70)), step(0.7, s)), tw * by(0.75, 0.90, 0.75) * (0.4 + 0.6 * k)); m.look = vec4(big > 0.35 ? 1.0 : 0.0, 0.3, 0.0, 0.0);
    }
    m.at.x -= 0.020 * clamp(u_walk.y, -1.5, 1.5);
    return m;
}
//# EXTRA
vec4 extra(vec2 to, float d, float edge) { float x = 0.5 + 0.5 * to.x; return vec4(1.0, 1.0, 1.0, x * x * exp(-square(to.y / max(x, 0.05) * 2.4)) * rise(1.0, 0.94, x)); }
