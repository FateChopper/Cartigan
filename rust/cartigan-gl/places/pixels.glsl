//# PLACE
vec4 quiet() { return vec4(0.576, 0.867, 0.424, 0.0); }
float cell(vec2 at) { return fract(sin(dot(at, vec2(12.9898, 78.233))) * 43758.547); }
// A cloud of blocks: three rows of different length.
float cloud(vec2 q, vec2 at, float wide) { vec2 d = q - at; float row = d.y; float w = row < 0.0 || row >= 9.0 ? -1.0 : row < 3.0 ? wide : row < 6.0 ? wide * 0.72 : wide * 0.36; return abs(d.x + (row < 6.0 ? 0.0 : wide * 0.12)) < w ? 1.0 : 0.0; }
vec3 place(vec2 p) {
    // One large pixel is an eighth of a Thor's: 135 of them are the height of the screen.
    vec2 q = floor(p * 135.0);
    if (u_view.y > 0.5) {
        // Tiles that wander, one step of a pixel at a time.
        vec2 t = q + floor(go(180.0) * 32.0); float even = mod(floor(t.x / 16.0) + floor(t.y / 16.0), 2.0); vec3 c = by(mix(vec3(0.745, 0.910, 1.0), vec3(0.690, 0.880, 1.0), even), mix(vec3(0.075, 0.090, 0.205), vec3(0.055, 0.068, 0.165), even), mix(vec3(0.030, 0.036, 0.085), vec3(0.0), even));
        vec2 in_ = mod(t, 16.0); return in_.x < 2.0 && in_.y < 2.0 ? c + 0.045 : c;
    }
    // Bands of sky, with a checked step between two of them.
    float y = q.y + 6.0 * mod(q.x + q.y, 2.0), sky = floor(clamp((y - 40.0) / 19.0, 0.0, 4.0)); vec3 c = mix(vec3(0.80, 0.945, 1.0), vec3(0.435, 0.765, 0.985), sky / 4.0);
    // A square sun.
    vec2 s = abs(q - vec2(84.0, 108.0)); if (max(s.x, s.y) < 9.0 && s.x + s.y < 15.0) c = vec3(1.0, 0.87, 0.36);
    float half_ = 0.5 * u_view.x * 135.0 + 30.0, long_ = 2.0 * half_;
    for (int i = 0; i < 6; i++) { float k = float(i), x = floor(mod(k * 57.0 + go(6.0 + 3.0 * mod(k, 2.0)) * long_, long_) - half_); vec2 at = vec2(x, 78.0 + mod(k * 23.0, 46.0)); if (cloud(q, at - vec2(0.0, 2.0), 13.0 + 3.0 * mod(k, 3.0)) > 0.5) c = mix(c, vec3(0.74, 0.90, 0.98), 0.9); if (cloud(q, at, 13.0 + 3.0 * mod(k, 3.0)) > 0.5) c = vec3(1.0); }
    // Two rows of hills in steps, and the ground.
    float a = 52.0 + 5.0 * floor(3.2 * sin(q.x * 0.045 + 1.0)), b = 40.0 + 4.0 * floor(3.0 * sin(q.x * 0.06 + 4.0));
    if (q.y < a) c = q.y > a - 4.0 ? vec3(0.53, 0.86, 0.72) : vec3(0.40, 0.76, 0.66);
    if (q.y < b) c = q.y > b - 3.0 ? vec3(0.44, 0.80, 0.36) : mod(q.x + floor(q.y / 3.0) * 7.0, 14.0) < 2.0 ? vec3(0.25, 0.62, 0.34) : vec3(0.30, 0.69, 0.36);
    if (q.y < 25.0) c = q.y > 22.0 ? vec3(0.70, 0.94, 0.50) : cell(floor(q / 2.0)) > 0.965 ? vec3(0.50, 0.80, 0.36) : vec3(0.576, 0.867, 0.424);
    // Blocks to jump on, left and right.
    vec2 r = vec2(abs(q.x) - 78.0, q.y - 58.0); if (r.x >= -20.0 && r.x < 20.0 && r.y >= 0.0 && r.y < 10.0) { vec2 m = vec2(mod(r.x + 20.0, 10.0), r.y); c = m.x < 1.0 || m.y < 1.0 ? vec3(0.36, 0.16, 0.12) : m.x > 8.0 || m.y < 2.0 ? vec3(0.68, 0.33, 0.18) : m.y > 8.0 ? vec3(1.0, 0.78, 0.50) : vec3(0.88, 0.50, 0.25); }
    return c;
}
