#version 300 es
precision highp float;
precision highp int;
COMMON
in vec2 v_to;
in vec2 v_at;
flat in vec4 v_color;
flat in vec4 v_look;
out vec4 color;
KINDS
vec2 cap(vec3 n) {
    vec2 at = 0.5 + 0.485 * vec2(n.x, -n.y); at.x *= 0.5;
    vec2 c = u_mood.x > 0.0 ? u_mood.x * texture(u_caps, at).rg : vec2(0.0);
    if (u_mood.x < 1.0) c += (1.0 - u_mood.x) * texture(u_caps, at + vec2(0.5, 0.0)).rg;
    return c * c * 1.6;
}
void main() {
    float d = length(v_to), k = v_look.x, a = v_color.a; vec3 c = v_color.rgb;
    float edge = fwidth(d);
    if (k < 0.5) { a *= rise(1.0, v_look.y, d); }                                  // a soft dot
    else if (k < 1.5) {                                                                   // a glint with four rays
        vec2 q = abs(v_to); float ray = max(0.0, 1.0 - d);
        a *= clamp(exp(-d * d * 60.0) + 0.55 * ray * ray * (exp(-q.x * 38.0) + exp(-q.y * 38.0)), 0.0, 1.0);
    }
#ifdef PEARL
    else if (k < 2.5) {                                                                   // a pearl
        if (d >= 1.0) discard;
        vec3 n = vec3(v_to, sqrt(1.0 - d * d)); vec2 l = cap(n);
        vec3 base = c * c; c = base * l.r * by(1.42, 2.4, 1.8) + base * base * v_look.y + l.g * v_look.z * by(1.15, 0.85, 0.55);
        c = mix(sqrt(clamp(c, 0.0, 1.0)), air(v_at.y), v_look.w); a *= rise(1.0, 1.0 - 1.5 * edge, d);
    }
#endif
#ifdef TILE
    else if (k < 3.5) {                                                                   // a soft tile that leans a little, and its shadow
        vec2 to = v_to * 1.30, q = abs(to) - 0.56; float out_ = length(max(q, 0.0)) - 0.42, aa = 1.5 * fwidth(out_), high = v_look.w;
        vec2 u = abs(to - vec2(0.05, -0.10) * high) - 0.50; float dark = rise(0.42 + 0.30 * high, 0.10, length(max(u, 0.0))) * by(0.34, 0.50, 0.7) * (0.35 + 0.65 * high);
        float in_ = clamp(1.0 + out_ / 0.30, 0.0, 1.0); vec2 way = max(q, 0.0); way = length(way) > 1e-4 ? normalize(way) * sign(to) : vec2(0.0);
        // Round at its edge, and a little full in the middle.
        vec3 n = normalize(vec3(way * in_ * in_ * 1.35 + to * 0.20 + v_look.yz, 1.0)); vec2 l = cap(n);
        vec3 base = c * c; c = base * l.r * by(1.42, 2.5, 2.2) + l.g * by(1.0, 0.85, 0.65) + base * base * by(0.10, 0.35, 0.35);
        // Light from inside gathers at the lower edge, as in thick glass.
        c += base * by(0.10, 0.30, 0.35) * rise(0.35, -0.95, to.y + 0.25 * to.x);
        float body = rise(0.0, -aa, out_); c = sqrt(clamp(c, 0.0, 1.0)); a *= mix(dark, 1.0, body); c = mix(by(vec3(0.36, 0.60, 0.74), vec3(0.0, 0.02, 0.09), vec3(0.0)), c, body);
    }
#endif
#ifdef EXTRA
    else { vec4 e = extra(v_to, d, edge); c = e.rgb; a *= e.a; }
#endif
    color = vec4(clamp(u_dye * c, 0.0, 1.0), 1.0) * clamp(a, 0.0, 1.0) * u_shown;
    color.rgb *= u_tint;
}
