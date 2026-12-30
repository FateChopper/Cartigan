//# PLACE
vec4 quiet() { return vec4(0.0); }
// How far a place is from the edge of a frame with round corners, below 0 in it.
float frame(vec2 p, vec2 half_, float round_) { vec2 d = abs(p) - half_ + round_; return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - round_; }
// A bar below, with raised ends for two round keys.
float bar(float x, float wide, float low, float high) { return low + (high - low) * rise(0.52, 0.80, abs(x) / wide); }
vec3 place(vec2 p) {
    vec3 wall = by(vec3(0.945, 0.953, 0.961), vec3(0.118, 0.137, 0.157), vec3(0.0)), pale = by(vec3(1.0), vec3(0.157, 0.180, 0.204), vec3(0.035)), blue = vec3(0.208, 0.757, 0.933);
    float e = u_view.w, line = abs(fract(p.y * 90.0) - 0.5), wide = 0.5 * u_view.x; vec3 c = mix(wall, pale, rise(0.10, 0.40, line) * 0.75);
    if (u_view.y > 0.5) return c;
    // The frame of a channel that is open, with the light of a screen in it.
    vec2 q = p - vec2(0.0, 0.585); float d = frame(q, vec2(min(wide - 0.13, 0.62), 0.300), 0.075);
    c *= 1.0 - by(0.20, 0.45, 0.5) * rise(0.055, -0.02, frame(q + vec2(0.0, 0.016), vec2(min(wide - 0.13, 0.62), 0.300), 0.075));
    vec3 face = mix(by(vec3(0.80, 0.915, 0.965), vec3(0.110, 0.180, 0.220), vec3(0.02, 0.05, 0.065)), pale, rise(0.0, 0.62, length(q * vec2(0.75, 1.0)) - 0.02 + 0.06 * sw(60.0, 0.0)));
    // Rings that go out from the middle, now and then.
    float ring = length(q), way = go(420.0); face += (1.0 - way) * 0.05 * exp(-square((ring - 0.12 - 0.6 * way) / 0.035));
    c = mix(c, face, rise(e, -e, d)); c = mix(c, by(vec3(0.72, 0.77, 0.80), vec3(0.32, 0.38, 0.43), vec3(0.2)), rise(0.0045 + e, 0.0045 - e, abs(d))); c = mix(c, blue, 0.9 * rise(0.0035 + e, 0.0035 - e, abs(d + 0.013)));
    float b = p.y - bar(p.x, wide, 0.207, 0.247); vec3 low = mix(by(vec3(0.835, 0.862, 0.882), vec3(0.075, 0.092, 0.110), vec3(0.0)), pale, rise(0.0, 0.22, p.y));
    c *= 1.0 - 0.08 * rise(0.04, 0.0, b); c = mix(c, low, rise(e, -e, b)); return mix(c, blue, rise(0.0040 + e, 0.0040 - e, abs(b)));
}
