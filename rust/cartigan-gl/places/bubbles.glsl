//# AIR
vec3 air(float y) { return by(vec3(0.96, 0.98, 1.0), vec3(0.16, 0.24, 0.48), vec3(0.02, 0.04, 0.09)); }
//# GARDEN
vec3 far_(vec2 at, float blur) {
    // The meadow, far out of focus, in the first light of the day.
    float k = max(1.0, 0.505 * u_view.x); vec2 q = vec2(0.5 + 0.42 * at.x / k, 0.37 - 0.35 * (at.y - 0.33) / k); if (u_view.y > 0.5) q = (vec2(q.x, max(q.y, 0.52)) - vec2(0.08, 0.50)) / vec2(0.84, 0.50); else q.y /= 0.56; vec4 g = vec4(0.0);
    if (u_mood.x > 0.0) g += u_mood.x * textureLod(u_day, q, blur + log2(float(textureSize(u_day, 0).x) / 1920.0)); if (u_mood.x < 1.0) g += (1.0 - u_mood.x) * textureLod(u_night, q, blur + log2(float(textureSize(u_night, 0).x) / 1920.0));
    float up = clamp((at.y - 0.35) / 0.65, 0.0, 1.0); vec3 c = mix(by(vec3(1.0, 0.95, 0.96), vec3(0.32, 0.30, 0.60), vec3(0.07, 0.06, 0.15)), by(vec3(0.70, 0.88, 1.0), vec3(0.05, 0.08, 0.27), vec3(0.0, 0.0, 0.03)), up);
    // Below it is morning mist, mint and rose.
    vec3 mist = mix(by(vec3(0.83, 0.97, 0.94), vec3(0.06, 0.20, 0.36), vec3(0.01, 0.045, 0.07)), by(vec3(0.98, 0.92, 0.97), vec3(0.17, 0.14, 0.38), vec3(0.04, 0.02, 0.07)), rise(-0.6, 0.9, 0.7 * sin(at.x * 2.3 + 1.0 + TAU * go(15.0)) + 0.9 * sin(at.y * 3.1 + 0.6)));
    vec3 land = mix(g.rgb, mist, by(0.62, 0.72, 0.70)); land = mix(land, mist, rise(0.25, -0.05, at.y)); return mix(c, land, max(rise(0.1, 0.9, g.a), rise(0.30, 0.20, at.y)));
}
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.94, 0.99, 0.975), vec3(0.05, 0.12, 0.24), vec3(0.0, 0.015, 0.025)), by(0.40, 0.40, 0.45)); }
vec3 place(vec2 p) {
    vec2 at = sheet(p); vec3 c = far_(at, 5.4);
    // Round lights, as a lens makes them of the sun between leaves.
    for (int i = 0; i < 6; i++) {
        vec3 o = i == 0 ? vec3(-0.72, 0.86, 0.090) : i == 1 ? vec3(-0.52, 0.66, 0.120) : i == 2 ? vec3(0.62, 0.84, 0.110) : i == 3 ? vec3(0.80, 0.52, 0.080) : i == 4 ? vec3(0.38, -0.22, 0.150) : vec3(-0.34, -0.62, 0.180); float s = float(i) * 0.17;
        vec2 to = at - vec2(o.x * (i < 4 ? u_view.x * 0.5625 : 1.0) + 0.03 * sw(30.0 + float(i) * 5.0, s) - 0.04 * clamp(u_walk.y, -1.5, 1.5), o.y + 0.01 * sw(50.0, s)); float d = length(to);
        c += by(vec3(0.09, 0.07, 0.06), vec3(0.07, 0.08, 0.13), vec3(0.025, 0.032, 0.05)) * rise(o.z, o.z - 0.02, d) * (0.6 + 0.4 * rise(0.3 * o.z, o.z, d)) * (0.60 + 0.40 * sw(110.0 + 10.0 * float(i), s));
    }
    return dim(c + by(vec3(0.05), vec3(0.06, 0.10, 0.13), vec3(0.03, 0.05, 0.07)) * stir(at));
}
//# MOTES
Mote mote(int i) {
    // They rise from the lower screen up into the upper one.
    Mote m; float s = dice(i, 1.0), size = i == 0 ? 0.130 : i == 1 ? 0.105 : i == 2 ? 0.072 : i == 3 ? 0.060 : 0.024 + 0.026 * dice(i, 2.0); float x = i == 0 ? -0.70 : i == 1 ? 0.735 : i == 2 ? 0.50 : i == 3 ? -0.47 : 2.0 * dice(i, 3.0) - 1.0; if (i > 3) x = sign(x) * (0.42 + 0.55 * abs(x));
    float rounds = i == 0 ? 36.0 : i == 1 ? 30.0 : floor(38.0 + 22.0 * dice(i, 4.0)), run = fract(u_phase * rounds + (i == 0 ? 0.72 : i == 1 ? 0.52 : i == 2 ? 0.90 : i == 3 ? 0.60 : s)), alpha = 1.0; m.roll = 0.0;
    float y = -1.05 + 2.23 * run; x *= u_view.x * 0.5625; if (i < 14) x *= mix(u_view.y > 0.5 ? 0.62 / (u_view.x * 0.5625) : 1.0, 1.0, u_view.y > 0.5 ? 0.0 : 1.0);
    m.at = vec2(x + 0.035 * sw(rounds * 5.0, s) + 0.015 * sw(rounds * 11.0, 0.3 + s), y);
    if (i >= 14) {
        // A finger blows a new one.
        vec4 r = u_rings[i - 14]; float up = r.z; size = 0.052 * step(0.7, r.w + r.z) * (1.0 - exp(-up * 9.0)) * (0.8 + 0.4 * fract(r.x * 7.0)); alpha = rise(2.4, 1.7, up) * step(0.001, r.w); m.at = r.xy + vec2(0.03 * sin(up * 4.0), 0.03 + 0.16 * up);
    } else m.at += 0.06 * push(m.at) - vec2(0.05 * clamp(u_walk.y, -1.5, 1.5) * (0.4 + 5.0 * size), 0.0);
    float wob = 0.022 * sw(rounds * 27.0, s) + 0.10 * (i < 14 ? length(push(m.at)) : 0.8 * exp(-3.0 * u_rings[i - 14].z) * sin(18.0 * u_rings[i - 14].z)); m.size = size * vec2(1.0 + wob, 1.0 - wob);
    m.color = vec4(1.0, 1.0, 1.0, alpha * (u_view.y > 0.5 ? 0.85 : 1.0)); m.look = vec4(9.0, s, size, 0.0); return m;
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
    float line = rise(0.90, 0.985, d) * (0.5 + 0.5 * dot(to / max(d, 0.001), normalize(vec2(-0.5, 0.8)))); c = mix(c, vec3(1.0), clamp(shine + 0.65 * line, 0.0, 1.0)); a = mix(a, by(0.95, 0.85, 0.6), clamp(shine + 0.55 * line, 0.0, 1.0));
    return vec4(c, a * rise(1.0, 1.0 - 1.8 * edge, d));
}
