//# AIR
vec3 air(float y) { return mix(u_shade, by(vec3(1.0), vec3(0.03, 0.05, 0.12), vec3(0.0)), by(0.62, 0.62, 0.86)); }
//# PLACE
vec4 quiet() { return vec4(mix(u_shade, by(vec3(1.0), vec3(0.03, 0.05, 0.12), vec3(0.0)), by(0.80, 0.74, 0.90)), by(0.45, 0.55, 0.45)); }
vec3 place(vec2 p) {
    // A room of round shapes in the color of the avatar. The picture only knows how bright each place is.
    float k = max(1.0, 0.505 * u_view.x); vec2 at = vec2(0.5 + 0.5 * p.x / k, 1.0 - 0.33 - (p.y - 0.33) / k); if (u_view.y > 0.5) at = vec2(0.5 + 0.30 * p.x, 0.93 - 0.25 * p.y);
    float l = texture(u_day, at, u_view.y > 0.5 ? 5.0 : -0.5).r;
    // A soft light wanders through it, like the sun when clouds go by.
    float t = max(LINE + 0.02 - p.y, 0.02), sun = rise(0.35, 0.68, cloth(vec2(p.x * 0.30 + 0.16 * p.y + go(20.0), 0.3 + go(9.0)), 3.0)); l *= 0.93 + 0.11 * sun;
    vec3 deep = u_shade * u_shade * mix(u_shade, vec3(1.0), 0.25), full = u_shade, pale = mix(u_shade, vec3(1.0), 0.82);
    vec3 day = l < 0.62 ? mix(deep, full, rise(0.10, 0.62, l)) : mix(full, pale, rise(0.62, 0.97, l));
    vec3 night = mix(vec3(0.03, 0.05, 0.12), mix(u_shade, vec3(0.05, 0.10, 0.24), 0.60), rise(0.25, 1.0, l) ); vec3 c = by(day, night, night * night * 0.9 + vec3(0.0));
    if (u_view.y > 0.5) c = mix(c, quiet().rgb, 0.6);
    return c;
}
//# THINGS
Thing thing(int i) {
    Thing t; float s = float(i) * 0.31; vec4 a = i == 0 ? vec4(-0.50, 0.80, 0.0, 0.105) : i == 1 ? vec4(0.55, 0.775, 0.0, 0.110) : i == 2 ? vec4(0.80, 0.53, 0.0, 0.085) : vec4(-0.83, 0.62, 0.0, 0.080);
    t.at = vec3(a.x * u_view.x * 0.5625 + 0.012 * sw(210.0 + 20.0 * float(i), s), a.y + 0.020 * sw(430.0 + 35.0 * float(i), s), 0.0); t.turn = turn(0.20 + 0.25 * sw(260.0, s), 0.55 * sw(210.0 + 10.0 * float(i), s), 0.25 * sw(180.0 + 20.0 * float(i), s)); t.size = vec3(a.w);
    t.one = i % 2 == 0 ? by(vec3(1.0), mix(u_shade, vec3(1.0), 0.55), u_shade) : mix(u_shade, vec3(1.0), by(0.30, 0.15, 0.0)); t.two = t.one; t.three = t.one; t.haze = 0.05; t.gloss = 1.0; t.shown = 1.0 - u_view.y; return t;
}
//# MOTES
Mote mote(int i) {
    // Balls drift up slowly, big ones and small ones.
    Mote m; float s = dice(i, 1.0), rounds = floor(70.0 + 50.0 * dice(i, 2.0)), run = fract(u_phase * rounds + s), size = 0.014 + 0.026 * dice(i, 3.0), side = i % 2 == 0 ? -1.0 : 1.0;
    m.at = vec2(side * (0.34 + 0.50 * dice(i, 4.0)) * u_view.x * 0.5625 + 0.03 * sw(rounds * 2.0, s), 0.20 + 0.90 * run); m.size = vec2(size * rise(0.0, 0.12, run)); m.roll = 0.0;
    m.color = vec4(dice(i, 5.0) < 0.5 ? by(vec3(1.0), mix(u_shade, vec3(1.0), 0.5), u_shade) : mix(u_shade, vec3(1.0), by(0.45, 0.2, 0.0)), 1.0 - u_view.y); m.look = vec4(2.0, 0.15, 1.0, 0.12); return m;
}
