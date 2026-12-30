//# PLACE
vec4 quiet() { return vec4(0.984, 0.965, 0.902, 0.75); }
float grain(vec2 at) { return fract(sin(dot(floor(at), vec2(12.9898, 78.233))) * 43758.547) - 0.5; }
// Ink from a pen, which is never quite even.
float ink(float d, float wide) { return rise(wide + 1.6 * u_view.w, wide - u_view.w, abs(d)); }
float star(vec2 p, float r) { float a = atan(p.x, p.y), k = TAU / 5.0; a = abs(mod(a + 0.5 * k, k) - 0.5 * k); vec2 q = length(p) * vec2(cos(a), sin(a)); vec2 from = vec2(r, 0.0), to = 0.45 * r * vec2(cos(0.5 * k), sin(0.5 * k)), l = to - from; return length(q - from - l * clamp(dot(q - from, l) / dot(l, l), 0.0, 1.0)); }
float bar(vec2 p, vec2 a, vec2 b) { vec2 l = b - a; return length(p - a - l * clamp(dot(p - a, l) / dot(l, l), 0.0, 1.0)); }
vec3 place(vec2 p) {
    vec3 c = vec3(0.984, 0.965, 0.902) + 0.012 * grain(p * 420.0) + 0.010 * grain(p * 130.0), blue = vec3(0.56, 0.69, 0.87), pen = vec3(0.16, 0.21, 0.42), red = vec3(0.89, 0.34, 0.31);
    // At night it is a blackboard, with chalk that somebody wiped away.
    if (u_view.y > 0.5) { float dust = 0.5 + 0.5 * sin(p.x * 3.1 + 1.7 * sin(p.y * 2.3 + 0.6)) * sin(p.y * 4.7 + 1.3 * sin(p.x * 2.9)); vec3 board = vec3(0.110, 0.205, 0.170) + 0.030 * dust + 0.014 * grain(p * 300.0); c = by(c, board, 0.3 * board); blue = by(blue, vec3(0.42, 0.56, 0.49), vec3(0.20, 0.27, 0.24)); vec2 g = abs(fract(p * 22.0) - 0.5) / 22.0; float l = max(rise(0.0010 + u_view.w, 0.0, 0.5 / 22.0 - g.x), rise(0.0010 + u_view.w, 0.0, 0.5 / 22.0 - g.y)); return mix(c, blue, 0.30 * l); }
    float row = abs(fract(p.y / 0.0625 + 0.2) - 0.5) * 0.0625; c = mix(c, blue, 0.75 * rise(0.0012 + u_view.w, 0.0002, row));
    float edge = -0.5 * u_view.x + 0.16; c = mix(c, red, 0.75 * rise(0.0014 + u_view.w, 0.0002, abs(p.x - edge)));
    // Three holes at the side.
    for (int i = 0; i < 3; i++) { vec2 d = p - vec2(edge - 0.095, 0.18 + 0.32 * float(i)); c = mix(c, vec3(0.80, 0.78, 0.72), rise(0.024, 0.021, length(d))); c = mix(c, vec3(0.62, 0.60, 0.56), rise(0.024, 0.017, length(d - vec2(0.0, 0.007))) * rise(0.020, 0.024, length(d))); }
    // The hand draws them again a few times in a second, and no two are the same.
    float beat = floor(mod(u_phase * 12000.0, 6.0)); vec2 w = p + 0.0022 * vec2(sin(p.y * 61.0 + beat * 2.1), sin(p.x * 57.0 + beat * 1.7)); float side = min(0.5 * u_view.x - 0.20, 0.70), l = 0.0;
    l = max(l, ink(star(w - vec2(-side + 0.05, 0.78), 0.075), 0.0026)); l = max(l, ink(star(w - vec2(-side + 0.17, 0.66), 0.036), 0.0022));
    // A pad, drawn in a boring lesson.
    vec2 q = w - vec2(side, 0.72); float d = length(max(abs(q) - vec2(0.085, 0.045), 0.0)) - 0.030; l = max(l, ink(d, 0.0026)); l = max(l, ink(bar(q, vec2(-0.085, 0.0), vec2(-0.035, 0.0)), 0.0026)); l = max(l, ink(bar(q, vec2(-0.06, -0.025), vec2(-0.06, 0.025)), 0.0026)); l = max(l, ink(length(q - vec2(0.040, -0.012)) - 0.013, 0.0022)); l = max(l, ink(length(q - vec2(0.075, 0.014)) - 0.013, 0.0022));
    // A spring, and an arrow to whatever stands in the middle.
    vec2 s = w - vec2(-side + 0.08, 0.36); l = max(l, rise(0.030, 0.020, abs(s.x) - 0.075) * ink((s.y - 0.028 * sin(s.x * 130.0)) * 0.30, 0.0016)); vec2 a = w - vec2(side - 0.02, 0.42); l = max(l, ink(bar(a, vec2(0.09, -0.05), vec2(-0.07, 0.01)), 0.0026)); l = max(l, ink(bar(a, vec2(-0.07, 0.01), vec2(-0.035, 0.032)), 0.0026)); l = max(l, ink(bar(a, vec2(-0.07, 0.01), vec2(-0.045, -0.030)), 0.0026));
    return mix(c, pen, 0.85 * l);
}
