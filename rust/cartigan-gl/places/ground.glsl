//# PLACE
vec4 quiet() { return vec4(0.0); }
vec3 place(vec2 p) {
    float e = u_view.w; vec3 high = by(vec3(0.720, 0.890, 0.965), vec3(0.075, 0.150, 0.215), vec3(0.0)), low = by(vec3(0.965, 0.985, 0.992), vec3(0.120, 0.200, 0.262), vec3(0.03)), line = by(vec3(0.560, 0.830, 0.930), vec3(0.220, 0.430, 0.540), vec3(0.10, 0.22, 0.28));
    if (u_view.y > 0.5) {
        // Fine squares, and a light that walks over them.
        vec2 g = abs(fract(p * 15.0) - 0.5); vec3 c = mix(low, high, 0.30 * rise(0.2, 1.0, p.y)); float l = rise(0.5 - 15.0 * (0.0010 + e), 0.5, max(g.x, g.y)), run = exp(-square((p.x + p.y - 2.6 * go(90.0) + 0.8) / 0.25));
        return mix(c, line, l * (0.16 + 0.30 * run));
    }
    vec3 c = mix(low, high, rise(0.36, 1.05, p.y)); c = mix(c, vec3(1.0), by(0.55, 0.04, 0.0) * exp(-square(p.x / 0.50) - square((p.y - 0.62) / 0.26)));
    // Soft clouds that drift, and small lights that rise slowly from the floor.
    for (int i = 0; i < 3; i++) { float k = float(i); float cx = fract(0.23 * k + go(140.0 + 30.0 * k)) * 2.4 - 1.2; vec2 cl = vec2(p.x - cx, p.y - 0.80 - 0.07 * k); float cd = length(cl * vec2(0.5, 1.8)); c = mix(c, vec3(1.0), by(0.42, 0.05, 0.0) * rise(0.11, 0.05, cd) * rise(0.42, 0.55, p.y)); }
    vec2 m = vec2(p.x, p.y - 0.25 * go(60.0)) * vec2(9.0, 7.0); vec2 mc = floor(m); vec3 mq = fract(vec3(mc.xyx) * 0.1031); mq += dot(mq, mq.yzx + 33.33); float md = fract((mq.x + mq.y) * mq.z);
    float mote = rise(0.16, 0.0, length(fract(m) - 0.5)) * step(0.86, md) * (0.5 + 0.5 * sin(TAU * (go(50.0) + md * 7.0)));
    c = mix(c, vec3(1.0), by(0.5, 0.35, 0.2) * mote * rise(0.30, 0.55, p.y) * rise(1.0, 0.85, p.y));
    // A round floor, seen a little from above.
    const float HORIZON = 0.375; if (p.y < HORIZON + 0.0) {
        vec2 f = vec2(p.x, (p.y - 0.175) * 2.9); float r = length(f); vec3 floor_ = mix(low, high, 0.25);
        float ring = abs(r - 0.52), thin = min(abs(r - 0.66), abs(r - 0.36)), px = e * 2.0; c = mix(c, floor_, 0.6 * rise(0.72 + px, 0.72 - px, r)); c = mix(c, line, 0.75 * rise(0.012 + px, 0.012 - px, ring)); c = mix(c, line, 0.45 * rise(0.0035 + px, 0.0035 - px, thin));
        float a = atan(f.y, f.x) / TAU; float run = exp(-square((fract(a - go(75.0)) - 0.5) / 0.09)); c += by(0.20, 0.25, 0.25) * run * rise(0.014 + px, 0.0, ring);
        // Faint tiles on the floor, smaller toward the horizon, and a soft shine across it.
        float rad = fract(a * 24.0); float rings = fract(r * 9.0); float grid = max(rise(0.5 - 9.0 * (0.004 + px), 0.5, max(abs(rad - 0.5) * r * 0.6, 0.0)), rise(0.5 - 9.0 * (0.004 + px), 0.5, abs(rings - 0.5)));
        c = mix(c, line, 0.10 * (1.0 - grid) * rise(0.72 + px, 0.72 - px, r) * rise(0.12, 0.5, r));
        float shine = exp(-square((p.x - 1.4 * go(110.0) + 0.7) / 0.22)); c = mix(c, vec3(1.0), by(0.16, 0.10, 0.06) * shine * rise(0.72 + px, 0.72 - px, r));
    }
    return c;
}
