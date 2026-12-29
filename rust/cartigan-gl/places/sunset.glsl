//# PLACE
vec4 quiet() { return vec4(0.04, 0.01, 0.10, 0.55); }
// Lines on a plane, as thin as the screen can show them. `wide` is how much of a tile a pixel takes.
float lines(vec2 at, vec2 wide) { vec2 d = abs(fract(at) - 0.5); vec2 l = vec2(rise(0.46 - wide.x, 0.5, d.x), rise(0.46 - wide.y, 0.5, d.y)); return max(l.x * rise(0.9, 0.2, wide.x), l.y * rise(0.9, 0.2, wide.y)); }
vec3 place(vec2 p) {
    const float FLOOR = 0.40;
    if (u_view.y > 0.5) {
        // Seen from above, in the dark, with a light that runs along the street.
        vec2 at = vec2(p.x, p.y + go(60.0)) * 8.0; float l = lines(at, vec2(u_view.w * 8.0)), run = exp(-square((p.y - 1.6 * go(150.0) + 0.3) / 0.16));
        return mix(vec3(0.050, 0.016, 0.105), vec3(0.085, 0.020, 0.165), p.y) + l * (vec3(0.17, 0.05, 0.30) + run * vec3(0.30, 0.05, 0.32));
    }
    if (p.y < FLOOR) {
        float t = max(FLOOR - p.y, 0.0005), far = 0.16 / t; vec2 at = vec2(p.x * far * 5.0, far * 2.2 + go(600.0)); float px = u_view.w;
        float l = lines(at, vec2(px * far * 5.0, px * far * 2.2 / t)); vec3 c = mix(vec3(0.05, 0.012, 0.11), vec3(0.20, 0.03, 0.26), exp(-t * 11.0));
        return c + l * mix(vec3(0.95, 0.20, 0.75), vec3(0.15, 0.75, 1.0), rise(0.05, 0.40, t)) * (0.35 + 0.65 * rise(0.0, 0.10, t)) + vec3(0.9, 0.25, 0.6) * exp(-t * 60.0) * 0.6;
    }
    float y = p.y - FLOOR; vec3 c = mix(vec3(0.62, 0.10, 0.48), vec3(0.17, 0.035, 0.36), rise(0.0, 0.24, y)); c = mix(c, vec3(0.045, 0.012, 0.13), rise(0.18, 0.60, y));
    // The sun, cut into bands that get wider toward the street.
    vec2 s = p - vec2(0.0, 0.62); float r = length(s), low = clamp((0.70 - p.y) / 0.30, 0.0, 1.0), band = fract((p.y + 0.045 * go(120.0)) / 0.045), open = low * 0.62;
    float disc = rise(0.262, 0.262 - 2.5 * u_view.w, r) * rise(open - 0.06, open + 0.06, low > 0.0 ? band : 1.0); c += vec3(0.85, 0.16, 0.55) * 0.42 * exp(-square(max(r - 0.24, 0.0) / 0.16));
    c = mix(c, mix(vec3(1.0, 0.22, 0.58), vec3(1.0, 0.82, 0.36), rise(0.44, 0.86, p.y)), disc);
    // Stars, and hills as a line of light.
    vec2 g = floor(p * 34.0); float d = fract(sin(dot(g, vec2(12.9898, 78.233))) * 43758.547); vec2 to = fract(p * 34.0) - 0.5;
    c += (1.0 - disc) * step(0.955, d) * rise(0.10, 0.02, length(to)) * (0.55 + 0.45 * sin(TAU * (go(300.0) + d * 40.0))) * rise(0.10, 0.35, y);
    float x = abs(p.x), h = rise(0.26, 0.75, x) * (0.075 + 0.055 * abs(fract(x * 5.0) - 0.5) + 0.05 * abs(fract(x * 11.3 + 0.3) - 0.5)), edge = y - h;
    c = mix(c, vec3(0.045, 0.012, 0.12), rise(u_view.w, -u_view.w, edge)); c += vec3(0.15, 0.75, 1.0) * rise(3.0 * u_view.w, 0.0, abs(edge)) * rise(0.26, 0.34, x);
    return c;
}
