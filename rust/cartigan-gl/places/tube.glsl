//# PLACE
vec4 quiet() { return vec4(0.004, 0.030, 0.012, 0.9); }
float dust(vec2 at) { return fract(sin(dot(at, vec2(12.9898, 78.233))) * 43758.547); }
vec3 place(vec2 p) {
    vec3 c = vec3(0.004, 0.030, 0.012); bool under = u_view.y > 0.5;
    if (!under) {
        // Signs of five by seven dots that fall in columns.
        vec2 size = vec2(0.0350, 0.0540), at = p / size, in_ = floor(fract(at) * vec2(7.0, 9.0)); vec2 cell = floor(at); float col = dust(vec2(cell.x, 3.0)), fast = 60.0 + floor(col * 5.0) * 30.0;
        float head = fract(go(fast) + col * 7.0), way = fract(head + p.y * 0.55), tail = pow(1.0 - way, 4.0); float same = floor(mod(u_phase * 6000.0 + 40.0 * dust(cell), 40.0));
        float on = in_.x > 0.5 && in_.x < 6.5 && in_.y > 0.5 && in_.y < 8.5 ? step(0.52, dust(in_ + cell * 7.0 + same)) : 0.0; float calm = 0.25 + 0.75 * rise(0.22, 0.62, abs(p.x));
        c += on * calm * (vec3(0.05, 0.62, 0.22) * tail + vec3(0.45, 0.70, 0.50) * rise(0.94, 1.0, 1.0 - way)); c += vec3(0.0, 0.055, 0.020) * exp(-square(p.x / 0.5) - square((p.y - 0.55) / 0.35));
    }
    // The beam draws line by line, and a pale band walks down.
    float line = 0.5 + 0.5 * cos(TAU * p.y * 270.0); c *= mix(0.62, 1.0, line); c += vec3(0.0, 0.018, 0.007) * line; float band = fract(p.y + go(400.0)); c += vec3(0.0, 0.035, 0.014) * exp(-square((band - 0.5) / 0.05));
    vec2 v = vec2(p.x / u_view.x, p.y - 0.5) * 2.0; return c * (1.0 - 0.35 * dot(v * v, v * v));
}
