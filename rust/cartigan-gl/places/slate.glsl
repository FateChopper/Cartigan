//# PLACE
vec4 quiet() { return vec4(0.0); }
float grip(vec2 p, vec2 half_, float round_) { vec2 d = abs(p) - half_ + round_; return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - round_; }
vec3 place(vec2 p) {
    vec3 ground = by(vec3(0.922), vec3(0.176), vec3(0.0)); if (u_view.y > 0.5) return ground;
    float e = u_view.w, side = 0.5 * u_view.x, x = side - abs(p.x); vec3 own = p.x < 0.0 ? vec3(0.0, 0.706, 0.800) : vec3(0.933, 0.251, 0.208), c = ground * (1.0 - 0.03 * rise(0.35, 0.0, x));
    // Two rails that were slid on at the sides, with round corners outside.
    vec2 q = vec2(x - 0.058, p.y - 0.42); float d = grip(q + vec2(0.05, 0.0), vec2(0.108, 0.385), 0.095); float inside = rise(e, -e, d);
    c *= 1.0 - 0.22 * rise(0.028, 0.0, d) * (1.0 - inside); vec3 rail = own * (1.0 - 0.16 * rise(0.03, 0.0, abs(x - 0.108))); 
    // A stick and four round buttons on each, the other way around on the other side.
    float up = p.x < 0.0 ? 0.60 : 0.34, low = p.x < 0.0 ? 0.34 : 0.60; vec2 s = vec2(x - 0.054, p.y - up); float r = length(s);
    rail *= 1.0 - 0.35 * rise(0.050, 0.036, length(s + vec2(0.0, 0.006))); rail = mix(rail, vec3(0.145), rise(0.038 + e, 0.038 - e, r)); rail = mix(rail, vec3(0.235), rise(0.029 + e, 0.029 - e, r)); rail = mix(rail, vec3(0.185), rise(0.021 + e, 0.021 - e, r));
    vec2 b = abs(vec2(x - 0.054, p.y - low)); b = b.x > b.y ? b - vec2(0.0285, 0.0) : b - vec2(0.0, 0.0285); rail = mix(rail, vec3(0.165), rise(0.0125 + e, 0.0125 - e, length(b)));
    vec2 k = vec2(x - 0.080, p.y - 0.735); float sign_ = min(grip(k, vec2(0.0115, 0.0030), 0.002), p.x < 0.0 ? 1.0 : grip(k, vec2(0.0030, 0.0115), 0.002)); rail = mix(rail, vec3(0.165), rise(e, -e, sign_));
    return mix(c, rail, inside);
}
