//# AIR
vec3 air(float y) { return by(vec3(0.96, 0.98, 1.0), vec3(0.16, 0.24, 0.48), vec3(0.02, 0.04, 0.09)); }
//# GARDEN
vec3 far_(vec2 p, float blur) {
    // The meadow, far out of focus, in the first light of the day.
    float k = max(1.0, 0.505 * u_view.x); vec2 at = vec2(0.5 + 0.42 * p.x / k, 0.70 - 0.66 * (p.y - 0.33) / k);  vec4 g = vec4(0.0);
    if (u_mood.x > 0.0) g += u_mood.x * textureLod(u_day, at, blur + log2(float(textureSize(u_day, 0).x) / 1920.0)); if (u_mood.x < 1.0) g += (1.0 - u_mood.x) * textureLod(u_night, at, blur + log2(float(textureSize(u_night, 0).x) / 1920.0));
    float up = clamp((p.y - 0.35) / 0.65, 0.0, 1.0); vec3 c = mix(by(vec3(1.0, 0.945, 0.95), vec3(0.32, 0.30, 0.60), vec3(0.07, 0.06, 0.15)), by(vec3(0.70, 0.87, 1.0), vec3(0.05, 0.08, 0.27), vec3(0.0, 0.0, 0.03)), up);
    vec3 land = mix(g.rgb, by(vec3(0.88, 0.97, 0.95), vec3(0.07, 0.19, 0.40), vec3(0.01, 0.04, 0.07)), by(0.28, 0.62, 0.55)); return mix(c, land, rise(0.1, 0.9, g.a));
}
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.90, 0.985, 0.95), vec3(0.05, 0.12, 0.24), vec3(0.0, 0.015, 0.025)), by(0.50, 0.45, 0.45)); }
vec3 place(vec2 p) {
    vec3 c = far_(p, 4.6);
    if (u_view.y > 0.5) return dim(mix(far_(vec2(p.x, 0.30 * p.y), 6.0), by(vec3(0.94, 0.985, 0.985), vec3(0.07, 0.15, 0.29), vec3(0.0, 0.015, 0.025)), by(0.72, 0.65, 0.65)));
    // Round lights, as a lens makes them of the sun between leaves.
    for (int i = 0; i < 6; i++) {
        vec3 o = i == 0 ? vec3(-0.72, 0.86, 0.060) : i == 1 ? vec3(-0.52, 0.70, 0.085) : i == 2 ? vec3(0.66, 0.88, 0.075) : i == 3 ? vec3(0.44, 0.74, 0.050) : i == 4 ? vec3(0.86, 0.60, 0.090) : vec3(-0.90, 0.52, 0.070); float s = float(i) * 0.17;
        vec2 to = p - vec2(o.x * u_view.x * 0.5625 + 0.03 * sw(30.0 + float(i) * 5.0, s), o.y + 0.01 * sw(50.0, s)); float d = length(to);
        c += by(vec3(0.13, 0.10, 0.07), vec3(0.09, 0.10, 0.16), vec3(0.035, 0.045, 0.07)) * rise(o.z, o.z - 0.012, d) * (0.6 + 0.4 * rise(0.3 * o.z, o.z, d)) * (0.60 + 0.40 * sw(110.0 + 10.0 * float(i), s));
    }
    return dim(c);
}
//# MOTES
Mote mote(int i) {
    Mote m; float s = dice(i, 1.0), size = i == 0 ? 0.135 : i == 1 ? 0.105 : i == 2 ? 0.072 : i == 3 ? 0.060 : 0.022 + 0.022 * dice(i, 2.0); float x = i == 0 ? -0.70 : i == 1 ? 0.735 : i == 2 ? 0.50 : i == 3 ? -0.47 : 2.0 * dice(i, 3.0) - 1.0; if (i > 3) x = sign(x) * (0.42 + 0.55 * abs(x));
    float rounds = i == 0 ? 60.0 : i == 1 ? 50.0 : floor(64.0 + 36.0 * dice(i, 4.0)), run = fract(u_phase * rounds + (i == 0 ? 0.55 : i == 1 ? 0.18 : i == 2 ? 0.80 : i == 3 ? 0.27 : s));
    m.at = vec2(x * u_view.x * 0.5625 + 0.035 * sw(rounds * 3.0, s) + 0.015 * sw(rounds * 7.0, 0.3 + s), -0.16 + 1.34 * run); float wob = 0.022 * sw(rounds * 17.0, s); m.size = size * vec2(1.0 + wob, 1.0 - wob); m.roll = 0.0;
    m.color = vec4(1.0, 1.0, 1.0, (u_view.y > 0.5 ? (i > 3 && i < 7 ? 0.45 : 0.0) : 1.0)); m.look = vec4(9.0, s, size, 0.0); return m;
}
//# EXTRA
vec4 extra(vec2 to, float d, float edge) {
    if (d >= 1.0) discard;
    float z = sqrt(1.0 - d * d), rim = 1.0 - z; vec3 n = vec3(to, z);
    // The garden stands in it twice: upright on the front, upside down on the wall behind.
    vec2 near = v_at + vec2(0.0, 0.10) + to * (0.35 + 1.1 * rim); vec3 front = far_(vec2(near.x * 0.8 + 0.7 * to.x, 0.36 + 0.50 * to.y + 0.25 * rim * to.y), 3.0), back = far_(vec2(-0.8 * to.x, 0.36 - 0.42 * to.y), 3.0);
    // A skin of soap: its colors swim, run down and change with its thickness.
    vec2 swim = to * 0.16 / (0.35 + 0.65 * z) + vec2(v_look.y + go(75.0), v_look.y * 3.0 - go(55.0)); float thick = 1.05 - 0.42 * to.y + 0.85 * (texture(u_sea, swim, 1.0).z - 0.5) + 0.55 * rim;
    vec3 film = 0.5 + 0.5 * cos(TAU * (thick * vec3(1.0, 1.22, 1.48) + vec3(0.0, 0.10, 0.28))); film = mix(vec3(1.0), film, 0.80);
    vec3 c = mix(back, front, 0.55) * mix(vec3(1.0), 0.45 + 0.85 * film, rise(0.0, 0.75, rim) * 0.9 + 0.15) + by(vec3(0.03), vec3(0.10), vec3(0.05)) * film * (0.4 + rim);
    float f = rim * rim; float a = 0.12 + 0.95 * f + 0.10 * rim;
    // Two windows of light, one above and its small twin below.
    vec2 w = mat2(0.78, 0.62, -0.62, 0.78) * (to - vec2(-0.46, 0.52)), w2 = mat2(0.78, 0.62, -0.62, 0.78) * (to - vec2(0.47, -0.55));
    float shine = rise(1.0, 0.35, length(w / vec2(0.24, 0.085))) + 0.45 * rise(1.0, 0.3, length(w2 / vec2(0.15, 0.045)));
    float line = rise(0.90, 0.985, d) * (0.5 + 0.5 * dot(normalize(to), normalize(vec2(-0.5, 0.8)))); c = mix(c, vec3(1.0), clamp(shine + 0.65 * line, 0.0, 1.0)); a = mix(a, by(0.95, 0.85, 0.6), clamp(shine + 0.55 * line, 0.0, 1.0));
    return vec4(c, a * rise(1.0, 1.0 - 1.8 * edge, d));
}
