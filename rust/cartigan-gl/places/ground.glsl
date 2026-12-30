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
    // A round floor, seen a little from above.
    const float HORIZON = 0.375; if (p.y < HORIZON + 0.0) {
        vec2 f = vec2(p.x, (p.y - 0.175) * 2.9); float r = length(f); vec3 floor_ = mix(low, high, 0.25);
        float ring = abs(r - 0.52), thin = min(abs(r - 0.66), abs(r - 0.36)), px = e * 2.0; c = mix(c, floor_, 0.6 * rise(0.72 + px, 0.72 - px, r)); c = mix(c, line, 0.75 * rise(0.012 + px, 0.012 - px, ring)); c = mix(c, line, 0.45 * rise(0.0035 + px, 0.0035 - px, thin));
        float a = atan(f.y, f.x) / TAU; float run = exp(-square((fract(a - go(75.0)) - 0.5) / 0.09)); c += by(0.20, 0.25, 0.25) * run * rise(0.014 + px, 0.0, ring);
    }
    return c;
}
