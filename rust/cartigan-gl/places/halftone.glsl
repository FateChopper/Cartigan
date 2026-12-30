//# PLACE
vec4 quiet() { return vec4(1.0, 0.906, 0.408, 0.85); }
vec3 place(vec2 p) {
    vec3 yellow = vec3(1.0, 0.851, 0.122), pale = vec3(1.0, 0.906, 0.408), orange = vec3(1.0, 0.62, 0.11), pink = vec3(1.0, 0.31, 0.48);
    // Printed dots stand on lines that lean.
    const float GRID = 0.026; mat2 lean = mat2(0.866, -0.5, 0.5, 0.866); vec2 q = lean * p / GRID; float d = length(fract(q) - 0.5), e = u_view.w / GRID;
    if (u_view.y > 0.5) { float much = 0.36 * rise(0.75, -0.25, p.y + 0.35 * p.x + 0.04 * sw(120.0, 0.0)); return mix(by(pale, vec3(0.102, 0.078, 0.275), vec3(0.0)), by(vec3(1.0, 0.80, 0.20), vec3(0.200, 0.140, 0.480), vec3(0.090, 0.060, 0.220)), rise(much + e, much - e, d)); }
    vec2 s = p - vec2(0.0, 0.585); float a = atan(s.y, s.x) / TAU, r = length(s), wide = abs(fract(a * 16.0 + go(60.0)) - 0.5), edge = u_view.w * 16.0 / (TAU * max(r, 0.02));
    vec3 c = mix(yellow, orange, rise(0.25 - edge, 0.25 + edge, wide) * rise(0.10, 0.30, r));
    // A burst behind whatever stands in the middle.
    float n = 0.5 + 0.5 * cos(TAU * a * 14.0), out_ = 0.31 + 0.055 * n + 0.006 * sw(900.0, 0.0); c = mix(c, vec3(0.07), rise(out_ + 0.012 + u_view.w, out_ + 0.012 - u_view.w, r)); c = mix(c, vec3(1.0, 0.985, 0.93), rise(out_ + u_view.w, out_ - u_view.w, r));
    float much = 0.62 * rise(0.45, 1.05, abs(p.x) + 0.55 * abs(p.y - 0.55)); c = mix(c, pink, rise(much + e, much - e, d) * step(out_, r));
    return c;
}
