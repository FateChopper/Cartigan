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
    // A scene in the frame: a sun that breathes, two soft clouds, and hills along its floor.
    float inside = rise(e, -e, d);
    vec2 sun = q - vec2(0.36, 0.17); float sd = length(sun);
    face += by(vec3(1.0, 0.93, 0.72), vec3(0.30, 0.36, 0.30), vec3(0.2)) * (0.55 * rise(0.052, 0.044, sd) + 0.16 * exp(-sd / 0.07) * (0.9 + 0.1 * sw(40.0, 0.0)));
    for (int i = 0; i < 2; i++) { float k = float(i); vec2 cl = q - vec2(-0.40 + 0.30 * k + 0.03 * sw(18.0 + 5.0 * k, 0.3 * k), 0.19 - 0.05 * k); float cd = length(cl * vec2(0.55, 1.6)); face = mix(face, by(vec3(1.0), vec3(0.20, 0.27, 0.32), vec3(0.08)), 0.55 * rise(0.075, 0.045, cd)); }
    float floor_ = -0.215; float h1 = floor_ + 0.075 + 0.035 * sin(q.x * 7.0 + 0.6); float h2 = floor_ + 0.045 + 0.03 * sin(q.x * 9.0 + 2.4);
    face = mix(face, by(vec3(0.70, 0.86, 0.80), vec3(0.10, 0.20, 0.19), vec3(0.03)), 0.8 * rise(e, -e, q.y - h1));
    face = mix(face, by(vec3(0.58, 0.79, 0.70), vec3(0.07, 0.16, 0.15), vec3(0.02)), 0.85 * rise(e, -e, q.y - h2));
    face = mix(face, by(vec3(0.86, 0.92, 0.90), vec3(0.12, 0.20, 0.21), vec3(0.03)), 0.7 * rise(e, -e, q.y - floor_));
    c = mix(c, face, inside); c = mix(c, by(vec3(0.72, 0.77, 0.80), vec3(0.32, 0.38, 0.43), vec3(0.2)), rise(0.0045 + e, 0.0045 - e, abs(d))); c = mix(c, blue, 0.9 * rise(0.0035 + e, 0.0035 - e, abs(d + 0.013)));
    float b = p.y - bar(p.x, wide, 0.207, 0.247); vec3 low = mix(by(vec3(0.835, 0.862, 0.882), vec3(0.075, 0.092, 0.110), vec3(0.0)), pale, rise(0.0, 0.22, p.y));
    c *= 1.0 - 0.08 * rise(0.04, 0.0, b); c = mix(c, low, rise(e, -e, b)); return mix(c, blue, rise(0.0040 + e, 0.0040 - e, abs(b)));
}
