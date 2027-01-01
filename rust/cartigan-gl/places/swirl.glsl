//# PLACE
vec4 quiet() { return vec4(0.055, 0.260, 0.500, 0.30); }
vec3 place(vec2 p) {
    bool under = u_view.y > 0.5; float s = under ? 0.5 : 1.0;
    vec3 c = mix(vec3(0.045, 0.300, 0.560), vec3(0.330, 0.250, 0.740), rise(-0.7, 0.9, p.x + 0.55 * (p.y - 0.5))); c = mix(c, vec3(0.110, 0.660, 0.780), 0.75 * rise(0.55, 0.0, length(p - vec2(-0.55 + 0.05 * sw(30.0, 0.0), 0.95))));
    // Large sheets that lie over each other, brighter along their edge.
    for (int i = 0; i < 4; i++) {
        float k = float(i), line = 0.78 - 0.20 * k + 0.12 * sin(p.x * (1.5 + 0.4 * k) + 1.9 * k + TAU * go(20.0 + 5.0 * k)) + 0.05 * sin(p.x * 3.4 - 1.3 * k + 0.6 * sw(35.0, 0.2 * k)), d = line - p.y;
        vec3 own = i == 0 ? vec3(0.16, 0.62, 0.86) : i == 1 ? vec3(0.42, 0.36, 0.86) : i == 2 ? vec3(0.10, 0.48, 0.80) : vec3(0.06, 0.28, 0.60);
        c = mix(c, own, s * 0.42 * rise(-u_view.w, u_view.w, d) * (0.45 + 0.55 * exp(-max(d, 0.0) / 0.16))); c += s * vec3(0.35, 0.50, 0.55) * 0.30 * exp(-abs(d) / 0.006) * step(0.0, d);
    }
    // Round lights that rise slowly.
    for (int i = 0; i < 9; i++) {
        float k = float(i), t = fract(go(28.0 + 7.0 * mod(k, 4.0)) + dice(i, 1.0)), r = 0.025 + 0.065 * dice(i, 2.0); vec2 at = vec2((dice(i, 3.0) - 0.5) * u_view.x * 1.05 + 0.03 * sw(60.0, dice(i, 4.0)), -0.1 + 1.2 * t); float d = length(p - at) - r;
        c += s * sin(3.14159 * t) * (0.07 * rise(0.006, -0.006, d) + 0.16 * rise(0.005, 0.0, abs(d)));
    }
    return under ? mix(c, vec3(0.050, 0.235, 0.460), 0.55) : c;
}
