//# AIR
vec3 air(float y) { return by(vec3(1.0, 0.92, 0.94), vec3(0.38, 0.24, 0.52), vec3(0.07, 0.03, 0.10)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(1.0, 0.94, 0.95), vec3(0.17, 0.10, 0.30), vec3(0.03, 0.01, 0.05)), by(0.50, 0.82, 0.50)); }
vec3 place(vec2 p) {
    // Ribbons of jelly in cream. They run from the horizon down through both screens.
    vec2 at = sheet(p); float t = max(LINE + 0.02 - at.y, 0.02); vec2 on = vec2(at.x * LONG, LONG) / t; float crest = roll(on);
    vec4 sweet = land(at, u_view.y > 0.5 ? 0.0 : -0.5); vec3 c = air(0.0);
    if (u_view.y < 0.5) {
        c = heaven(p, by(vec3(1.0, 0.79, 0.88), vec3(0.09, 0.06, 0.26), vec3(0.01, 0.0, 0.04)), by(vec3(1.0, 0.97, 0.97), vec3(0.42, 0.26, 0.56), vec3(0.14, 0.06, 0.20)));
        vec4 cl = clouds(vec2(p.x + 0.04 * u_walk.x, p.y), 4.0, 2.0); c = mix(c, by(vec3(1.0, 0.96, 0.98), vec3(0.55, 0.36, 0.68), vec3(0.13, 0.06, 0.18)), rise(0.15, 0.85, cl.g) * cl.a * by(0.80, 0.40, 0.4));
    }
    // A long light glides over the jelly, on by itself and with the folders.
    float glide = fract((on.x + 1.5 * u_walk.x) * 0.16 + on.y * 0.05 - go(150.0)) - 0.5;
    vec3 g = sweet.rgb * by(1.0, 1.0, 0.82) * (1.0 + 0.10 * exp(-glide * glide * 46.0) * exp(-on.y * 0.12));
    g = mix(g, by(vec3(1.0, 0.945, 0.955), vec3(0.19, 0.12, 0.33), vec3(0.03, 0.01, 0.05)), rise(0.40, 0.80, t) * by(0.52, 0.66, 0.55));
    g += by(vec3(0.06, 0.14, 0.12), vec3(0.16, 0.10, 0.18), vec3(0.07, 0.03, 0.08)) * crest;
    return dim(mix(c, g, sweet.a));
}
//# THINGS
Thing thing(int i) {
    // A few wrapped sweets float beside it all.
    Thing t; float s = dice(i, 1.0); vec4 a = i == 0 ? vec4(-0.46, 0.745, 0.0, 0.115) : i == 1 ? vec4(0.60, 0.60, 0.0, 0.125) : i == 2 ? vec4(0.40, 0.83, -0.4, 0.080) : vec4(-0.62, 0.49, -0.3, 0.085);
    a = aside(a); t.at = vec3(a.x * u_view.x * 0.5625 + 0.010 * sw(210.0 + 10.0 * float(i), s), a.y + 0.020 * sw(400.0 + 30.0 * float(i), 0.3 * float(i)), a.z); t.turn = turn(0.35 * sw(250.0 + 20.0 * float(i), s), 0.6 * sw(190.0 + 20.0 * float(i), s), 0.45 - 0.9 * s + 0.20 * sw(330.0, s)); t.size = vec3(a.w * 1.25 * slim());
    vec3 k = i == 0 ? vec3(0.62, 0.86, 1.0) : i == 1 ? vec3(1.0, 0.86, 0.50) : i == 2 ? vec3(0.62, 0.92, 0.82) : vec3(1.0, 0.66, 0.78);
    t.one = k; t.two = vec3(1.0, 0.98, 0.97); t.three = mix(k, vec3(1.0), 0.45); t.haze = by(0.04, 0.10, 0.25) - 0.25 * a.z; t.gloss = 1.0; t.shown = 1.0; t.at.xy += 0.05 * push(t.at.xy) - vec2(0.025 * clamp(u_walk.y, -1.5, 1.5), 0.0); return t;
}
//# MOTES
Mote mote(int i) {
    // Grains of sugar catch the light.
    Mote m; float n = floor(u_phase * 750.0 + dice(i, 2.0)), run = fract(u_phase * 750.0 + dice(i, 2.0)); int k = i * 31 + int(mod(n, 25.0)); float side = dice(k, 1.0) < 0.5 ? -1.0 : 1.0;
    m.at = vec2(side * (0.42 + 0.44 * dice(k, 3.0)), 0.16 + 0.30 * dice(k, 4.0)); m.size = vec2(0.020 + 0.022 * dice(k, 5.0)) * sin(3.1416 * run); m.roll = 0.4 * run; m.color = vec4(1.0, 1.0, 1.0, sin(3.1416 * run) * by(0.95, 0.75, 0.6)); m.look = vec4(1.0, 0.0, 0.0, 0.0); return m;
}
