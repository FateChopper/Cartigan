//# PLACE
vec4 quiet() { return vec4(0.020, 0.035, 0.016, 0.55); }
vec3 place(vec2 p) {
    vec3 green = vec3(0.608, 0.886, 0.176), deep = vec3(0.140, 0.330, 0.045), ground = vec3(0.022, 0.034, 0.020); float e = u_view.w; bool under = u_view.y > 0.5;
    vec2 q = p - (under ? vec2(0.0, 0.52) : vec2(0.0, 0.56)); float r = length(q), a = atan(q.y, q.x) / TAU;
    vec3 c = ground + deep * exp(-r * r / (under ? 0.35 : 0.16)) * (0.90 + 0.10 * sw(360.0, 0.0)) * (under ? 0.35 : 0.95); 
    if (under) { float ring = abs(fract(r * 7.0 - go(120.0)) - 0.5); return c + deep * 0.16 * rise(0.03 + 7.0 * e, 0.0, 0.5 - ring); }
    // Rings of a machine around its core: some whole, some cut into pieces that turn.
    for (int i = 0; i < 5; i++) {
        float k = float(i), at = 0.345 + 0.075 * k + 0.010 * k * k, thick = mod(k, 2.0) < 0.5 ? 0.0030 : 0.0100, way = mod(k, 2.0) < 0.5 ? 1.0 : -1.0;
        float cut = rise(0.0, 0.02, abs(fract(a * (3.0 + k) + way * go(20.0 + 6.0 * k)) - 0.5) - 0.10 - 0.02 * k), line = rise(thick + e, thick - e, abs(r - at));
        c = mix(c, mix(deep, green, 0.55 - 0.09 * k), line * (mod(k, 2.0) < 0.5 ? 0.75 : 0.55 * cut)); c += green * 0.045 * exp(-square((r - at) / 0.022)) / (1.0 + k);
    }
    // Brushed sheets of light across the core, and a slow sweep over them.
    float sheet = abs(fract((p.x * 0.55 + p.y) * 2.4) - 0.5);
    c += green * 0.045 * rise(0.18, 0.48, sheet) * rise(0.95, 0.25, r);
    float sweep = exp(-square((p.x * 0.8 + p.y * 0.35 - 1.8 * go(80.0) + 0.9) / 0.34));
    c += mix(deep, green, 0.6) * 0.16 * sweep * rise(1.05, 0.2, r);
    // Ribs like on the lid of a heavy box, left and right.
    float x = abs(p.x) - 0.5 * u_view.x + 0.20, rib = abs(fract((x + 0.10 * square(p.y - 0.5)) * 24.0) - 0.5);
    c = mix(c, vec3(0.050, 0.075, 0.043) + deep * 0.10 * rise(0.25, 0.05, rib), 0.85 * rise(0.0, 0.004, x + 0.55 * square(p.y - 0.5) - 0.02)); c += green * 0.5 * rise(0.003 + e, 0.0, abs(x + 0.55 * square(p.y - 0.5) - 0.02));
    return c;
}
