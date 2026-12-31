//# PLACE
vec4 quiet() { return vec4(0.035, 0.115, 0.215, 0.35); }
vec3 place(vec2 p) {
    bool under = u_view.y > 0.5; float dark = by(1.0, 1.0, 0.25);
    vec3 top = vec3(0.028, 0.085, 0.180), mid = vec3(0.085, 0.300, 0.540), low = vec3(0.030, 0.100, 0.205); float y = p.y;
    vec3 c = mix(low, mid, rise(0.0, 0.50, y)); c = mix(c, top, rise(0.42, 1.05, y)); c += vec3(0.05, 0.13, 0.20) * exp(-square((p.x + 0.45) / 0.55) - square((y - 0.45) / 0.30));
    if (under) c = mix(c, vec3(0.040, 0.125, 0.235), 0.55);
    // Sheets of silk, each a bright edge with a veil that hangs from it.
    float at = under ? 0.24 : 0.47, much = under ? 0.45 : 1.0;
    for (int i = 0; i < 6; i++) {
        float k = float(i), s = k * 0.173, wave = 0.085 * sin(p.x * (1.55 + 0.16 * k) + TAU * (go(26.0 + 4.0 * k) + s)) + 0.034 * sin(p.x * (3.3 + 0.35 * k) - TAU * (go(41.0 + 5.0 * k) + 2.0 * s));
        float d = y - at - wave * (1.0 + 0.10 * k) - 0.012 * (k - 2.5), glint = 0.45 + 0.55 * sin(p.x * 2.1 + k * 1.3 + TAU * go(33.0));
        c += much * (vec3(0.30, 0.55, 0.78) * (0.10 + 0.13 * glint) * exp(-abs(d) / 0.0045) + vec3(0.16, 0.36, 0.58) * 0.085 * exp(-abs(d) / 0.05) + step(d, 0.0) * vec3(0.10, 0.24, 0.40) * 0.12 * exp(d / 0.09));
    }
    // Dust in the light.
    vec2 g = vec2(p.x + 0.4 * go(12.0), y) * 26.0, cell = floor(g), to = fract(g) - 0.5; vec3 q = fract(vec3(cell.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); float d = fract((q.x + q.y) * q.z);
    c += much * step(0.93, d) * rise(0.11, 0.0, length(to - 0.3 * vec2(sin(d * 90.0), cos(d * 70.0)))) * (0.5 + 0.5 * sin(TAU * (go(240.0) + d * 40.0))) * 0.45 * exp(-square((y - at) / 0.22));
    return c * dark;
}
