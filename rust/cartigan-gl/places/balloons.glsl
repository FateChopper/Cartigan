//# AIR
vec3 air(float y) { return by(vec3(0.90, 0.96, 1.0), vec3(0.24, 0.34, 0.62), vec3(0.03, 0.06, 0.12)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.95, 0.98, 1.0), vec3(0.05, 0.10, 0.27), vec3(0.0, 0.015, 0.04)), by(0.45, 0.86, 0.50)); }
vec3 place(vec2 p) {
    // One soft floor of clouds, from the horizon down to right below you.
    vec2 at = sheet(p), sway = 0.7 * (texture(u_sea, vec2(at.x + 0.10 * u_walk.x, at.y) * 0.4 + vec2(go(12.0), go(9.0)), 3.0).xy - 0.5); float t = max(LINE + 0.02 - at.y, 0.02); vec2 on = vec2(at.x * LONG, LONG) / t;
    vec2 on_ = on_plate(at + 0.030 * sway + vec2(0.030 * clamp(u_walk.y, -1.0, 1.0), 0.0) - 0.012 * push(at)); vec4 floor_ = plate(vec2(1.0 - on_.x, on_.y), u_view.y > 0.5 ? 1.0 : 1.6); vec3 c = air(0.0);
    if (u_view.y < 0.5) {
        c = heaven(p, by(vec3(0.38, 0.71, 0.98), vec3(0.03, 0.07, 0.25), vec3(0.0, 0.0, 0.03)), by(vec3(0.92, 0.98, 1.0), vec3(0.27, 0.38, 0.68), vec3(0.05, 0.08, 0.18)));
        vec4 cl = clouds(vec2(p.x + 0.04 * u_walk.x, p.y), 6.0, 2.0); c = mix(c, by(vec3(1.0), vec3(0.42, 0.50, 0.78), vec3(0.06, 0.08, 0.16)), rise(0.15, 0.85, cl.g) * cl.a * by(0.60, 0.30, 0.3));
    }
    // By day they are white, with a tint where they lie in their own shade. A black theme gets only a hint of them.
    float near_ = rise(0.42, 0.80, t); vec3 day = mix(vec3(0.60, 0.79, 0.96), vec3(1.0), rise(0.30, 0.98, floor_.g - 0.24 * roll(on))), night = floor_.rgb * by(vec3(0.0), vec3(0.72, 0.88, 1.14) * (1.0 - 0.52 * near_), vec3(0.74)) + by(vec3(0.0), vec3(0.10, 0.12, 0.17), vec3(0.05, 0.06, 0.09)) * roll(on);
    vec3 g = mix(day * u_mood.x + night, by(vec3(0.92, 0.97, 1.0), vec3(0.07, 0.14, 0.31), vec3(0.0, 0.015, 0.035)), near_ * by(0.30, 0.40, 0.55));
    g *= shape(floor_, vec2(1.0 - on_.x, on_.y), by(0.7, 1.4, 1.2));
    return dim(mix(c, g, floor_.a));
}
//# THINGS
Thing thing(int i) {
    // Five on the upper screen, two more on the lower one.
    if (u_view.y > 0.5) { i += 5; if (i > 6) return none(); }
    Thing t; float s = dice(i, 1.0); vec4 a = i == 0 ? vec4(-0.60, 0.61, 0.0, 0.29) : i == 1 ? vec4(0.66, 0.53, -0.3, 0.23) : i == 2 ? vec4(0.46, 0.76, -1.2, 0.15) : i == 3 ? vec4(-0.84, 0.76, -1.6, 0.12) : i == 4 ? vec4(-0.36, 0.83, -2.2, 0.09) : i == 5 ? vec4(0.50, -0.27, -1.3, 0.22) : vec4(-0.50, -0.62, -1.3, 0.19);
    a = aside(a); float far = -a.z / 2.2; t.at = vec3(a.x * (i < 5 ? u_view.x * 0.5625 : 1.0) + 0.030 * sw(60.0 + 11.0 * float(i), s), a.y + 0.020 * sw(180.0 + 25.0 * float(i), 0.21 * float(i)), 0.0); t.turn = turn(0.10, TAU * go(20.0 + 5.0 * float(i)) + s, 0.035 * sw(260.0 + 20.0 * float(i), s)); t.size = vec3(a.w * (i < 5 ? slim() : 1.0));
    vec3 k = i == 0 ? vec3(1.0, 0.52, 0.47) : i == 1 ? vec3(1.0, 0.80, 0.36) : i == 2 ? vec3(0.42, 0.80, 0.76) : i == 3 ? vec3(0.66, 0.60, 0.98) : i == 5 ? vec3(0.45, 0.78, 1.0) : vec3(1.0, 0.62, 0.74);
    t.one = k; t.two = vec3(1.0, 0.985, 0.96); t.three = vec3(0.80, 0.58, 0.40); t.haze = by(0.04, 0.12, 0.30) + far * by(0.46, 0.45, 0.45); t.gloss = 0.35; t.shown = 1.0;
    // The wind of going through the folders, and of a finger, takes them along.
    vec2 puff = 0.05 * push(t.at.xy) - vec2(0.05 / (1.0 + far) * clamp(u_walk.y, -1.5, 1.5), 0.0); t.at.xy += puff; t.turn = turn(0.10, TAU * go(20.0 + 5.0 * float(i)) + s, 0.035 * sw(260.0 + 20.0 * float(i), s) - 2.4 * puff.x); return t;
}
