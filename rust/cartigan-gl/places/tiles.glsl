//# AIR
vec3 air(float y) { return by(vec3(0.93, 0.98, 1.0), vec3(0.11, 0.22, 0.40), vec3(0.01, 0.04, 0.05)); }
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.95, 0.99, 1.0), vec3(0.06, 0.14, 0.27), vec3(0.0, 0.015, 0.02)), by(0.40, 0.40, 0.40)); }
vec3 place(vec2 p) {
    // The wall behind the tiles, and a floor that shines like water without being any.
    vec3 wall = mix(by(vec3(0.74, 0.885, 0.93), vec3(0.045, 0.10, 0.22), vec3(0.0, 0.006, 0.010)), by(vec3(0.84, 0.945, 0.97), vec3(0.06, 0.15, 0.30), vec3(0.0, 0.010, 0.016)), clamp(p.y, 0.0, 1.0));
    vec3 ground = mix(by(vec3(0.90, 0.975, 0.985), vec3(0.075, 0.165, 0.31), vec3(0.0, 0.020, 0.026)), by(vec3(0.77, 0.905, 0.94), vec3(0.05, 0.115, 0.24), vec3(0.0, 0.010, 0.014)), rise(0.0, 0.40, p.y));
    return u_view.y > 0.5 ? mix(wall, by(vec3(0.90, 0.97, 0.985), vec3(0.07, 0.15, 0.29), vec3(0.0, 0.012, 0.018)), 0.75) : mix(ground, wall, rise(0.400, 0.407, p.y));
}
//# MOTES
Mote mote(int i) {
    // A wall of thick glass tiles over the floor, and the same tiles once more in the floor. A light walks over them.
    const float STEP = 0.222; bool below = i < 22; int k = below ? i : i - 22, col = k % 11, row = below ? 1 - k / 11 : k / 11; Mote m; bool under = u_view.y > 0.5;
    vec2 at = vec2((float(col) - 5.0) * STEP, 0.520 + float(row) * STEP); if (under) at = vec2((float(col) - 5.0) * STEP, 0.08 + float(k / 11) * STEP);
    float own = dice(col * 7 + row, 3.0), slow = 0.5 + 0.5 * sw(90.0 + 6.0 * float((col * 3 + row) % 5), own), walk = at.x * 0.50 + at.y * 0.38 - go(300.0), w = pow(0.5 + 0.5 * sin(TAU * walk), 5.0), dw = cos(TAU * walk) * pow(0.5 + 0.5 * sin(TAU * walk), 2.0);
    float high = clamp(0.15 + 0.55 * slow + 0.45 * w, 0.0, 1.0);
    // From mint over blue to rose, very pale by day and deep by night.
    float hue = clamp(0.5 + 0.55 * at.x + 0.16 * (at.y - 0.6) + 0.18 * sw(25.0, 0.0) + 0.16 * (own - 0.5), 0.0, 1.0);
    vec3 mint = by(vec3(0.62, 0.93, 0.90), vec3(0.08, 0.48, 0.54), vec3(0.02, 0.36, 0.38)), blue = by(vec3(0.66, 0.84, 0.99), vec3(0.13, 0.34, 0.68), vec3(0.03, 0.19, 0.46)), rose = by(vec3(0.92, 0.80, 0.97), vec3(0.38, 0.24, 0.62), vec3(0.30, 0.09, 0.44));
    vec3 c = hue < 0.5 ? mix(mint, blue, hue * 2.0) : mix(blue, rose, hue * 2.0 - 1.0); c = mix(c, by(vec3(0.97, 0.995, 1.0), vec3(0.09, 0.20, 0.38), vec3(0.012, 0.035, 0.05)), by(0.60, 0.45, 0.40) * (1.0 - 0.75 * w));
    c = mix(c, by(vec3(1.0), vec3(0.40, 0.76, 0.92), vec3(0.12, 0.72, 0.80)), by(0.35, 0.45, 0.70) * w);
    m.size = vec2(STEP * 0.5 * (0.90 + 0.10 * high) * 1.30); m.roll = 0.0; vec2 lean = vec2(0.50, 0.38) * -0.40 * dw + 0.05 * vec2(sw(200.0, own), sw(170.0, own + 0.3)); float a = 1.0;
    if (below) { at.y = 0.815 - at.y; lean.y = -lean.y; a = by(0.34, 0.40, 0.42) * (row == 0 ? 1.0 : 0.30); high = 0.0; }
    if (under) { a = below ? 0.0 : by(0.34, 0.34, 0.36); lean *= 0.8; }
    m.at = at; m.color = vec4(c, abs(at.x) < 0.5 * u_view.x + 0.13 ? a : 0.0); m.look = vec4(3.0, lean, high); return m;
}
