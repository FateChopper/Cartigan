//# AIR
vec3 air(float y) { return by(vec3(0.93, 0.965, 1.0), vec3(0.11, 0.18, 0.42), vec3(0.01, 0.03, 0.06)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.965, 0.985, 1.0), vec3(0.05, 0.10, 0.27), vec3(0.0, 0.010, 0.025)), by(0.45, 0.45, 0.45)); }
vec3 place(vec2 p) {
    vec3 top = by(vec3(0.76, 0.87, 0.99), vec3(0.05, 0.08, 0.24), vec3(0.0)), low = by(vec3(0.97, 0.985, 1.0), vec3(0.09, 0.20, 0.42), vec3(0.0, 0.020, 0.040));
    p = sheet(p); vec3 c = mix(low, top, rise(0.15, 1.1, p.y + 0.12 * p.x)); c = mix(c, top, 0.45 * rise(0.0, -0.9, p.y)); vec2 to = (p - vec2(0.45 * sw(17.0, 0.0), 0.62)) * vec2(0.8, 1.0); c += by(vec3(0.07, 0.05, 0.03), vec3(0.05, 0.11, 0.17), vec3(0.01, 0.03, 0.04)) * exp(-dot(to, to) * 5.0);
    return c + by(vec3(0.02), vec3(0.04, 0.07, 0.11), vec3(0.01, 0.04, 0.05)) * stir(p);
}
//# RIBBON
// Where a band runs, how wide it is there and how it is turned.
vec3 run(int i, float x) {
    float n = float(i), a = sin(TAU * ((x + 0.30 * u_walk.x) * (0.33 + 0.05 * n) - go(100.0 + 20.0 * n) + 0.29 * n)), b = sin(TAU * ((x + 0.30 * u_walk.x) * (0.61 - 0.07 * n) + go(70.0 + 10.0 * n) + 0.47 * n));
    float y = i == 0 ? 0.70 : i == 1 ? 0.54 : i == 2 ? 0.385 : i == 3 ? -0.20 : -0.62; y += 0.060 * a + 0.028 * b;
    // A wave of a finger runs along them.
    return vec3(x, y + 0.045 * stir(vec2(x, y)), -0.25 * n + 0.10 * sin(TAU * (x * 0.4 + 0.2 * n - go(60.0))));
}
void ribbon(int i, vec2 uv, out vec3 at, out vec3 n, out vec3 along, out vec3 c, out float haze) {
    float x = (uv.x - 0.5) * (u_view.x + 0.3), k = float(i), t = 0.90 * sin(TAU * ((x + 0.30 * u_walk.x) * (0.42 + 0.06 * k) - go(90.0 + 15.0 * k) + 0.31 * k)) + 0.24 * k, w = (i == 1 || i == 3 ? 0.155 : 0.110) * (0.85 + 0.25 * sin(TAU * (x * 0.3 + go(50.0) + 0.4 * k)));
    vec3 a = run(i, x), b = run(i, x + 0.01), across = normalize(vec3(0.0, cos(t), sin(t))); along = normalize(b - a); float v = uv.y * 2.0 - 1.0; at = a + across * v * w; n = normalize(cross(along, across) + 0.35 * v * across);
    vec3 one = by(vec3(0.42, 0.88, 0.90), vec3(0.12, 0.62, 0.74), vec3(0.03, 0.42, 0.46)), two = by(vec3(0.55, 0.74, 1.0), vec3(0.26, 0.42, 0.92), vec3(0.10, 0.20, 0.54)), three = by(vec3(0.95, 0.72, 0.94), vec3(0.66, 0.36, 0.84), vec3(0.36, 0.14, 0.46));
    c = i == 0 ? mix(one, two, 0.5 + 0.5 * sin(x * 1.6)) : i == 1 ? mix(two, one, 0.5 + 0.5 * sin(x * 1.3 + 1.0)) : i == 3 ? mix(one, two, 0.5 + 0.5 * sin(x * 2.2 + 1.5)) : mix(three, two, 0.5 + 0.5 * sin(x * 1.5 + 2.0)); haze = by(0.04, 0.04, 0.08) + 0.10 * (k == 1.0 ? 0.0 : 1.0); if (i > 2) haze = by(0.50, 0.60, 0.50);
}
