//# AIR
vec3 air(float y) { return by(vec3(0.98, 0.93, 0.82), vec3(0.29, 0.26, 0.52), vec3(0.05, 0.04, 0.08)); }
//# PLACE
#define LIGHT_PAPER
vec4 quiet() { return vec4(0.0); }
// The next sheet in front of `c`. `d` is how far a place is from its cut edge, above 0 on the sheet. The lamp
// is at the upper left, so the sheet is a little closer there than its shadow says.
vec3 lay(vec3 c, vec3 own, float d, float high, float lit) {
    float aa = 0.75 * u_view.w;
    c *= 1.0 - by(0.34, 0.50, 0.55) * exp(min(d, 0.0) / (high * lit)) * step(d, aa);
    // The cut itself is pale, and catches the light where it looks up.
    float cut = rise(3.2 * aa, 0.6 * aa, abs(d - 1.6 * aa)); own += cut * by(0.13, 0.09, 0.05) * lit;
    return mix(c, own, rise(-aa, aa, d));
}
vec3 place(vec2 p) {
    float grain = cloth(p * 1.7, -0.5), pulp = cloth(p * 0.23 + 0.37, 1.0), tone = 0.95 + 0.045 * grain + 0.055 * pulp;
    vec3 ground = by(vec3(0.984, 0.937, 0.843), vec3(0.114, 0.137, 0.314), vec3(0.0)), warm = by(vec3(0.957, 0.788, 0.510), vec3(0.227, 0.220, 0.478), vec3(0.035, 0.030, 0.055));
    vec3 own = mix(by(vec3(0.40, 0.72, 0.65), vec3(0.42, 0.35, 0.62), vec3(0.09, 0.07, 0.14)), u_shade * by(1.0, 0.80, 0.22), by(0.34, 0.30, 0.30));
    if (u_view.y > 0.5) {
        // Below, the same sheets lie flat, close to each other, and leave the middle to the page.
        float x = p.x * 2.2, a = 0.90 + 0.030 * sin(x * 2.1 + 0.6 + 0.5 * sw(40.0, 0.0)) + 0.012 * sin(x * 5.3 + 0.4 * sw(55.0, 0.3)), b = 0.115 + 0.028 * sin(x * 1.9 + 2.0 + 0.5 * sw(45.0, 0.6)) + 0.012 * sin(x * 4.7 + 0.4 * sw(60.0, 0.1));
        vec3 c = ground, low = mix(ground, own, by(0.34, 0.42, 0.55)), deep = mix(ground, own, by(0.60, 0.70, 0.90));
        c = lay(c, mix(ground, warm, by(0.45, 0.45, 0.60)), p.y - a, 0.012, 0.6); c = lay(c, low, p.y - a - 0.045 - 0.012 * sin(x * 3.1 + 1.0), 0.012, 0.6);
        c = lay(c, mix(ground, warm, by(0.45, 0.45, 0.60)), b + 0.050 - p.y, 0.012, 1.0); c = lay(c, low, b - p.y, 0.012, 1.0); c = lay(c, deep, b - 0.052 - 0.010 * sin(x * 2.7) - p.y, 0.012, 1.0);
        return clamp(c * tone, 0.0, 1.0);
    }
    // A sky with a sun of paper, and hills in front of it.
    vec3 c = mix(by(vec3(0.984, 0.925, 0.800), vec3(0.330, 0.300, 0.590), vec3(0.060, 0.050, 0.095)), by(vec3(0.976, 0.840, 0.640), vec3(0.230, 0.220, 0.470), vec3(0.030, 0.025, 0.050)), rise(0.45, 1.0, p.y));
    // A tall window has its page in front of the lower part, so the table reaches further up there.
    float up = 0.43 * rise(0.90, 0.55, u_view.x); p.y -= up;
    // The table hides all that is behind it.
    if (p.y < 0.20) return clamp(ground * tone, 0.0, 1.0);
    float wide = u_view.x * 0.5; vec2 sun = vec2(0.40 * wide, 0.700 - 0.66 * up + 0.004 * sw(90.0, 0.0));
    vec2 to = p - sun; float far = length(to);
    // Rays that turn around it, very slowly.
    if (p.y > 0.31) {
    float ray = abs(fract(atan(to.y, to.x) / TAU * 14.0 + go(14.0)) - 0.5) - 0.26 + 0.05 * rise(0.12, 0.40, far);
    c = lay(c, mix(c, by(vec3(0.98, 0.80, 0.50), vec3(0.42, 0.38, 0.68), vec3(0.09, 0.07, 0.13)), 0.55), -ray * max(far, 0.05) * 0.44, 0.004, 0.6);
    }
    c = lay(c, by(vec3(0.945, 0.580, 0.250), vec3(1.0, 0.880, 0.610), vec3(0.86, 0.64, 0.28)), 0.135 - far, 0.016, 1.0);
    c = lay(c, by(vec3(0.965, 0.690, 0.330), vec3(1.0, 0.940, 0.760), vec3(0.94, 0.76, 0.42)), 0.105 - length(to - mix(vec2(-0.022, 0.014), vec2(-0.004, 0.006), u_mood.x)), 0.007, 0.8);
    float x = p.x + 0.03 * sw(30.0, 0.2);
    c = lay(c, mix(warm, own, 0.45), 0.405 + 0.055 * sin(x * 3.1 + 0.5) + 0.020 * sin(x * 7.3) - p.y, 0.020, 1.0);
    x = p.x - 0.04 * sw(25.0, 0.5);
    c = lay(c, own, 0.330 + 0.050 * sin(x * 3.7 + 2.6) + 0.016 * sin(x * 8.1 + 1.0) - p.y, 0.020, 1.0);
    // Sheets with a hole in them, one in front of the other, around all of it.
    vec2 q = vec2(p.x / max(wide, 0.35), (p.y + up - 0.52) * 1.75); float r = length(q), turn_ = atan(q.y, q.x), side = 0.62 + 0.38 * dot(q / max(r, 0.01), vec2(-0.45, 0.89)), scale = 0.55;
    // Not even their shadows reach the middle.
    if (r > 0.60) for (int i = 0; i < 4; i++) {
        float n = float(i), hole = 0.93 + 0.105 * n + 0.050 * sin(turn_ * 5.0 + n * 1.9 + 0.35 * sw(35.0 + 6.0 * n, 0.2 * n)) + 0.026 * sin(turn_ * 9.0 - n * 2.3 + 0.35 * sw(50.0 - 4.0 * n, 0.3 * n));
        vec3 sheet = i == 0 ? own : i == 1 ? by(vec3(0.165, 0.498, 0.525), vec3(0.212, 0.200, 0.440), vec3(0.055, 0.045, 0.090)) : i == 2 ? by(vec3(0.120, 0.400, 0.455), vec3(0.130, 0.140, 0.345), vec3(0.026, 0.022, 0.045)) : by(vec3(0.090, 0.300, 0.370), vec3(0.070, 0.082, 0.225), vec3(0.0));
        c = lay(c, sheet, (r - hole) * scale, 0.026, side);
    }
    // The table that everything stands on, with a strip behind it.
    c = lay(c, warm, 0.262 + 0.012 * sin(p.x * 4.1 + 0.6 * sw(28.0, 0.7)) + 0.006 * sin(p.x * 9.0) - p.y, 0.018, 1.0);
    c = lay(c, ground, 0.232 + 0.010 * sin(p.x * 3.3 + 1.7 + 0.6 * sw(33.0, 0.4)) + 0.005 * sin(p.x * 7.7) - p.y, 0.012, 1.0);
    return clamp(c * tone, 0.0, 1.0);
}
//# MOTES
// Clouds and stars that hang from threads and sway a little.
vec4 hung(int i) { return i == 0 ? vec4(-0.46, 0.800, 0.105, 1.0) : i == 1 ? vec4(-0.28, 0.880, 0.075, 2.0) : i == 2 ? vec4(0.70, 0.545, 0.105, 1.0) : i == 3 ? vec4(-0.80, 0.470, 0.070, 2.0) : vec4(0.24, 0.905, 0.075, 2.0); }
Mote mote(int i) {
    Mote m; int k = i / 2; vec4 a = hung(k); float s = dice(k, 1.0), way = 0.045 * sw(220.0 + 25.0 * float(k), s);
    a.z *= slim(); vec2 top = vec2(a.x * u_view.x * 0.5, 1.03), hang = vec2(sin(way), -cos(way)); float down = top.y - a.y;
    m.roll = way; m.color = vec4(by(vec3(1.0, 0.985, 0.95), vec3(0.80, 0.79, 0.94), vec3(0.42, 0.38, 0.46)), 1.0);
    // By day only the clouds are up, and by night there are stars beside them.
    float star = step(1.5, a.w), shown = mix(1.0, 1.0 - u_mood.x, star);
    if (i % 2 == 0) { m.at = top + hang * down * 0.5; m.size = vec2(0.0016, down * 0.5); m.color.rgb = by(vec3(1.0, 0.97, 0.90), vec3(0.62, 0.60, 0.82), vec3(0.30, 0.27, 0.34)); m.color.a = 0.85 * shown; m.look = vec4(9.0, 0.0, 0.0, 0.0); }
    else { m.at = top + hang * down; m.size = a.z * mix(vec2(1.0, 0.62), vec2(0.62), star); m.look = vec4(9.0, 1.0 + star, 0.0, 0.0); m.color = vec4(mix(m.color.rgb, by(vec3(1.0), vec3(1.0, 0.86, 0.56), vec3(0.90, 0.68, 0.32)), star), shown); }
    if (u_view.y > 0.5) m.color.a = 0.0;
    return m;
}
//# EXTRA
float cloud(vec2 p) {
    float d = length(p - vec2(-0.46, -0.16)) - 0.30; d = min(d, length(p - vec2(-0.10, 0.14)) - 0.40); d = min(d, length(p - vec2(0.36, -0.06)) - 0.34); d = min(d, length(p - vec2(0.66, -0.22)) - 0.22);
    vec2 q = abs(p - vec2(0.09, -0.31)) - vec2(0.62, 0.15); return min(d, max(q.x, q.y));
}
float star(vec2 p) {
    // Five straight points.
    float a = atan(p.x, p.y) / TAU * 5.0; a = (abs(fract(a + 0.5) - 0.5)) * TAU / 5.0; vec2 q = length(p) * vec2(sin(a), cos(a)); vec2 e = vec2(0.2351 * 1.12, 0.3236 * 1.12) - vec2(0.0, 0.86), to = q - vec2(0.0, 0.86);
    return (to.x * -e.y + to.y * e.x) / length(e);
}
vec4 extra(vec2 to, float d, float edge) {
    if (v_look.y < 0.5) return vec4(v_color.rgb, 1.0);
    vec2 p = v_look.y < 1.5 ? vec2(to.x, to.y * 0.62) * 1.12 : to * 1.10, low = p + vec2(-0.045, 0.085);
    float own = v_look.y < 1.5 ? cloud(p) : star(p), under = v_look.y < 1.5 ? cloud(low) : star(low), aa = 0.8 * fwidth(p.x) + 1e-4;
    float body = rise(aa, -aa, own), shade = rise(0.09, -0.07, under) * by(0.32, 0.55, 0.6);
    float cut = rise(3.0 * aa, 0.0, abs(own + 1.5 * aa)); vec3 c = v_color.rgb * (0.95 + 0.06 * texture(u_sea, v_at * 1.7, -0.5).z) + cut * 0.06;
    // A second, smaller sheet lies on it.
    float inner = rise(aa, -aa, own + 0.10), near = rise(0.05, -0.02, (v_look.y < 1.5 ? cloud(low * 1.02) : star(low)) + 0.10); c *= 1.0 - 0.10 * near * (1.0 - inner); c = mix(c, c * by(1.02, 1.08, 1.1), inner);
    return vec4(mix(by(vec3(0.16, 0.10, 0.12), vec3(0.03, 0.03, 0.12), vec3(0.0)), c, body), max(body, shade));
}
