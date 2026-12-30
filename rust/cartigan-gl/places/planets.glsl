//# AIR
vec3 air(float y) { return by(vec3(0.95, 0.93, 1.0), vec3(0.20, 0.18, 0.48), vec3(0.03, 0.03, 0.09)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.97, 0.96, 1.0), vec3(0.07, 0.06, 0.23), vec3(0.01, 0.01, 0.03)), by(0.45, 0.80, 0.60)); }
vec3 place(vec2 p) {
    vec2 at = sheet(p); float t = max(LINE + 0.02 - at.y, 0.02); vec2 on = vec2(at.x * LONG, LONG) / t;
    vec4 dust = land(at, u_view.y > 0.5 ? 0.0 : -0.5); vec3 c = air(0.0);
    if (u_view.y < 0.5) {
        c = heaven(p, by(vec3(0.70, 0.68, 1.0), vec3(0.03, 0.02, 0.14), vec3(0.0, 0.0, 0.02)), by(vec3(1.0, 0.93, 0.96), vec3(0.24, 0.17, 0.52), vec3(0.06, 0.04, 0.14)));
        // Far mist, rose and blue.
        float a = cloth(p * 0.42 + vec2(go(5.0) + 0.02 * u_walk.x, 0.1), 3.0), b = cloth(p.yx * 0.55 + vec2(0.4, go(7.0)), 3.0);
        c = mix(c, by(vec3(1.0, 0.86, 0.93), vec3(0.42, 0.16, 0.50), vec3(0.14, 0.04, 0.16)), rise(0.42, 0.85, a) * 0.55); c = mix(c, by(vec3(0.80, 0.90, 1.0), vec3(0.10, 0.26, 0.56), vec3(0.02, 0.07, 0.16)), rise(0.45, 0.85, b) * 0.55);
    }
    // Light from the planets wanders over the dust.
    float glow = cloth(vec2(on.x + u_walk.x, on.y) * 0.022 + vec2(go(15.0), go(8.0)), 3.0) - 0.5; vec3 g = dust.rgb * by(vec3(1.0), vec3(0.88, 0.76, 1.22) * (1.0 - 0.40 * rise(0.42, 0.80, t)), vec3(0.72)) * (1.0 + 0.16 * glow);
    g = mix(g, by(vec3(0.95, 0.94, 1.0), vec3(0.09, 0.09, 0.28), vec3(0.01, 0.01, 0.03)), rise(0.42, 0.80, t) * by(0.30, 0.35, 0.55));
    g += by(vec3(-0.12, -0.11, -0.03), vec3(0.15, 0.13, 0.22), vec3(0.06, 0.06, 0.11)) * roll(on);
    g *= shape(dust, on_plate(at), by(1.0, 1.0, 0.8));
    return dim(mix(c, g, dust.a));
}
//# MOTES
Mote mote(int i) {
    Mote m; m.roll = 0.0;
    if (i < 48) {
        float s = dice(i, 1.0), k = dice(i, 2.0), big = pow(k, 5.0); m.at = vec2((dice(i, 3.0) - 0.5) * max(u_view.x, 1.0), 0.50 + 0.50 * dice(i, 4.0)); m.size = vec2(big > 0.35 ? 0.010 + 0.014 * big : 0.0015 + 0.0016 * k); m.look = vec4(big > 0.35 ? 1.0 : 0.0, 0.3, 0.0, 0.0);
        m.color = vec4(1.0, 1.0, 1.0, (0.62 + 0.38 * sw(400.0 + 30.0 * float(i % 13), s)) * by(0.85, 0.85, 0.7) * (0.4 + 0.6 * k));
    } else {
        int k = i - 48; vec4 a = k == 0 ? vec4(0.605, 0.665, 0.145, 0.0) : k == 1 ? vec4(-0.62, 0.755, 0.066, 0.3) : vec4(-0.80, 0.545, 0.034, 0.6);
        a = aside(a); m.at = vec2(a.x * u_view.x * 0.5625, a.y + 0.010 * sw(110.0 + 40.0 * float(k), a.w)); m.size = vec2(a.z * 1.9 * slim()); m.roll = k == 0 ? -0.34 : 0.0; m.look = vec4(9.0, float(k), 0.0, 0.0);
        m.color = vec4(k == 0 ? by(vec3(1.0, 0.80, 0.62), vec3(1.0, 0.72, 0.56), vec3(0.72, 0.46, 0.34)) : k == 1 ? by(vec3(0.62, 0.85, 1.0), vec3(0.45, 0.76, 1.0), vec3(0.26, 0.48, 0.66)) : by(vec3(1.0, 0.72, 0.84), vec3(0.95, 0.60, 0.78), vec3(0.62, 0.34, 0.46)), 1.0);
    }
    m.at.x -= (i < 48 ? 0.012 : 0.030) * clamp(u_walk.y, -1.5, 1.5); if (i >= 48) m.at += 0.02 * push(m.at);
    return m;
}
//# EXTRA
vec4 extra(vec2 to, float d, float edge) {
    vec2 q = to * 1.9; float r = length(q), aa = 1.9 * edge; int k = int(v_look.y + 0.5); vec4 o = vec4(0.0);
    vec3 lamp = normalize(k == 0 ? vec3(-0.70, 0.45, 0.60) : vec3(-0.60, 0.55, 0.55));
    if (r < 1.0 + aa) {
        vec3 n = vec3(q, sqrt(max(1.0 - r * r, 0.0))); float lat = q.y + 0.18 * n.z, lon = atan(n.x, n.z) / TAU + go(k == 0 ? 25.0 : 40.0);
        float band = k == 0 ? texture(u_sea, vec2(lon * 1.0, lat * 0.9), 1.0).z * 0.35 + 0.5 + 0.35 * sin(lat * 13.0 + 1.4 * texture(u_sea, vec2(lon * 2.0, lat), 2.0).z) : rise(0.40, 0.62, texture(u_sea, vec2(lon * 2.0, lat * 0.8), 1.5).z);
        vec3 base = mix(v_color.rgb, k == 0 ? vec3(1.0, 0.94, 0.85) : vec3(0.97, 0.99, 1.0), 0.62 * band); base *= base;
        float l = rise(-0.30, 0.95, dot(n, lamp)); float rim = pow(1.0 - n.z, 3.0);
        vec3 c = base * (0.10 + by(0.32, 0.05, 0.02) + by(0.85, 1.05, 0.8) * l) + v_color.rgb * rim * (0.15 + 0.75 * l); vec3 h = normalize(lamp + vec3(0.0, 0.0, 1.0)); c += 0.22 * pow(max(dot(n, h), 0.0), 40.0);
        o = vec4(mix(sqrt(clamp(c, 0.0, 1.0)), air(0.7), by(0.18, 0.04, 0.0)), rise(1.0, 1.0 - 1.5 * aa, r));
    } else { float g = exp(-(r - 1.0) * 9.0) * by(0.22, 0.26, 0.16); o = vec4(mix(v_color.rgb, vec3(1.0), 0.4), g * rise(1.9, 1.5, r)); }
    if (k == 0) {
        // Rings of dust, and their shadow.
        vec2 e = vec2(q.x, q.y / 0.20); float s = length(e), w = 5.0 * aa; float ring = rise(1.28 - w, 1.28 + w, s) * rise(1.84 + w, 1.84 - w, s) * (0.55 + 0.45 * texture(u_sea, vec2(s * 1.3, 0.37), 0.0).z) * (1.0 - 0.75 * rise(0.05, 0.0, abs(s - 1.60)));
        if (q.y > 0.0 && r < 1.0) ring = 0.0;
        vec3 rc = mix(v_color.rgb, vec3(1.0, 0.96, 0.90), 0.55) * by(1.0, 0.85, 0.65); o = mix(o, vec4(rc, 1.0), ring * 0.92);
    }
    return o;
}
