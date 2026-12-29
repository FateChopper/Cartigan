//# AIR
vec3 air(float y) { return by(vec3(0.90, 0.96, 1.0), vec3(0.24, 0.34, 0.62), vec3(0.03, 0.06, 0.12)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.95, 0.98, 1.0), vec3(0.05, 0.10, 0.27), vec3(0.0, 0.015, 0.04)), by(0.45, 0.72, 0.50)); }
vec3 place(vec2 p) {
    vec2 at = on_plate(vec2(-p.x, p.y)); vec2 sway = 0.7 * (texture(u_sea, at * 0.8 + vec2(go(14.0), go(11.0)), 3.0).xy - 0.5);
    if (u_view.y > 0.5) {
        vec3 g = plate(vec2(0.5 + 0.30 * p.x, 0.93 - 0.25 * p.y) + 0.05 * sway, 5.0).rgb;
        return dim(mix(g, by(vec3(0.90, 0.965, 1.0), vec3(0.07, 0.14, 0.31), vec3(0.0, 0.015, 0.035)), by(0.84, 0.65, 0.65)));
    }
    vec4 land = plate(at + 0.010 * sway, -0.5);
    vec3 c = heaven(p, by(vec3(0.33, 0.68, 0.98), vec3(0.03, 0.07, 0.25), vec3(0.0, 0.0, 0.03)), by(vec3(0.88, 0.96, 1.0), vec3(0.27, 0.38, 0.68), vec3(0.05, 0.08, 0.18)));
    vec4 cl = clouds(p, 6.0, 0.0); c = mix(c, by(vec3(1.0), vec3(0.42, 0.50, 0.78), vec3(0.06, 0.08, 0.16)), rise(0.05, 0.75, cl.g) * cl.a * by(0.70, 0.35, 0.3));
    // By day the clouds are white, with blue where they lie in their own shade. A black theme gets only a hint of them.
    vec3 day = mix(vec3(0.52, 0.72, 0.93), vec3(1.0), rise(0.26, 1.0, land.g));
    return dim(mix(c, day * u_mood.x + land.rgb * by(0.0, 1.0, 0.74), land.a));
}
//# THINGS
Thing thing(int i) {
    Thing t; float s = dice(i, 1.0); vec4 a = i == 0 ? vec4(-0.60, 0.61, 0.0, 0.29) : i == 1 ? vec4(0.66, 0.53, -0.3, 0.23) : i == 2 ? vec4(0.46, 0.76, -1.2, 0.15) : i == 3 ? vec4(-0.84, 0.76, -1.6, 0.12) : vec4(-0.36, 0.83, -2.2, 0.09);
    float far = -a.z / 2.2; t.at = vec3(a.x * u_view.x * 0.5625 + 0.030 * sw(60.0 + 11.0 * float(i), s), a.y + 0.020 * sw(180.0 + 25.0 * float(i), 0.21 * float(i)), 0.0); t.turn = turn(0.10, TAU * go(20.0 + 5.0 * float(i)) + s, 0.035 * sw(260.0 + 20.0 * float(i), s)); t.size = vec3(a.w);
    vec3 k = i == 0 ? vec3(1.0, 0.52, 0.47) : i == 1 ? vec3(1.0, 0.80, 0.36) : i == 2 ? vec3(0.42, 0.80, 0.76) : i == 3 ? vec3(0.66, 0.60, 0.98) : vec3(1.0, 0.62, 0.74);
    t.one = k; t.two = vec3(1.0, 0.985, 0.96); t.three = vec3(0.80, 0.58, 0.40); t.haze = by(0.04, 0.12, 0.30) + far * by(0.46, 0.45, 0.45); t.gloss = 0.35; t.shown = 1.0 - u_view.y; return t;
}
