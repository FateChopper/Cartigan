// One sheet of still water. It begins far away on the upper screen and runs down through the lower one.
//# AIR
vec3 air(float y) { return by(vec3(0.930, 0.982, 0.986), vec3(0.086, 0.290, 0.400), vec3(0.008, 0.063, 0.078)); }
//# SKY
vec3 light() { return by(vec3(1.0), vec3(0.62, 0.93, 0.98), vec3(0.42, 0.80, 0.84)); }
vec3 aloft(vec2 at, float up) {
    // Nothing but air: pale where it meets the water, and one soft light on the horizon.
    vec3 c = mix(air(0.0), by(vec3(0.470, 0.800, 0.930), vec3(0.022, 0.058, 0.170), vec3(0.0)), 1.0 - exp(-up * by(2.7, 5.2, 6.0)));
    float glow = exp(-square(at.x * 1.25) - up * 6.0);
    return mix(c, light(), glow * by(0.75, 0.30, 0.16));
}
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.80, 0.96, 0.97), vec3(0.04, 0.10, 0.25), vec3(0.0)), by(0.36, 0.74, 0.55)); }
vec2 wave(vec2 on, vec2 way, float run, float much) { return way * (much * cos(dot(on, way) + TAU * run)); }
// How much the water leans. They all come from about one side, so their crests are
// long and calm. Small ones can only be seen close by.
vec2 swell(vec2 on) {
    vec2 to = on + 0.50 * vec2(sin(on.y * 0.55 + TAU * go(41.0)), sin(on.x * 0.62 - TAU * go(33.0)));
    vec2 s = wave(to, vec2(0.62, 1.55), go(211.0), 0.20) + wave(to, vec2(-0.72, 1.20), go(163.0), 0.12) + wave(to, vec2(1.55, 2.45), go(-271.0), 0.075);
    float close_ = 1.0 / (1.0 + square(on.y / 3.2));
    return s * (1.0 - 0.55 * close_) + close_ * (wave(to, vec2(1.7, 3.9), go(389.0), 0.110) + wave(to, vec2(0.7, 5.6), go(-431.0), 0.045) + wave(to, vec2(-1.6, 3.1), go(467.0), 0.050));
}
vec3 place(vec2 p) {
    vec2 at = sheet(p); float up = at.y - LINE; if (up > 0.0) return aloft(at, up);
    float t = max(-up, 0.0012); vec2 on = vec2(at.x * LONG, LONG) / t;
    vec2 s = swell(vec2(on.x + u_walk.x, on.y));
    vec2 lean = s / (1.0 + square(on.y / 7.0));
    // What a finger started runs away over it, wider and weaker the farther it gets.
    float crest = roll(on);
    // From pale far away to deep close by.
    float deep = 1.0 - exp(-t * 1.9);
    // Where the names of the folders lie on it, all of it is closer to one brightness.
    float still = 1.0 - rise(0.42, 0.80, t) * by(0.42, 0.30, 0.15);
    vec3 c = mix(air(0.0), mix(by(vec3(0.500, 0.862, 0.910), vec3(0.020, 0.070, 0.185), vec3(0.0)), by(vec3(0.330, 0.790, 0.865), vec3(0.020, 0.085, 0.215), vec3(0.0)), still), deep);
    // Each swell is lit on its far side, and clear on the near one.
    float face = lean.y * 1.5 + lean.x * 0.5; face *= 1.55 / (0.75 + abs(face));
    c = mix(c, light(), max(face, 0.0) * by(0.74, 0.27, 0.16) * still);
    c = mix(c, by(vec3(0.20, 0.69, 0.81), vec3(0.012, 0.045, 0.13), vec3(0.0)), max(-face, 0.0) * by(0.50, 0.75, 0.9) * still);
    c = mix(c, light(), clamp(crest, 0.0, 1.0) * by(0.90, 0.44, 0.38) * mix(1.0, still, u_mood.y)); c *= 1.0 + 0.30 * still * min(crest, 0.0);
    // A fine edge of light runs along the crests.
    c = mix(c, light(), exp(-square((face - 0.42) / 0.11)) * by(0.34, 0.13, 0.10) * still / (1.0 + square(on.y / 6.0)));
    // The light of the horizon comes down over it, broken by the swells.
    float mid = at.x + lean.x * 0.16 * min(t * 3.0, 1.0);
    float path = exp(-square(mid / (0.13 + 0.42 * t))) * exp(-t * 1.1);
    c = mix(c, light(), path * by(0.55, 0.26, 0.17) * (0.35 + 0.65 * rise(-0.6, 0.6, face)));
    return mix(c, aloft(at, 0.0), exp(-t * 30.0));
}
