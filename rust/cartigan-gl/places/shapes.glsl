//# PLACE
vec4 quiet() { return vec4(0.953, 0.945, 0.925, 0.0); }
float grain(vec2 at) { return fract(sin(dot(floor(at), vec2(12.9898, 78.233))) * 43758.547) - 0.5; }
float soft(float d, float wide) { return rise(wide, -wide, d); }
// A piece of thick paper, with its shadow on the wall.
void lay(inout vec3 c, float d, float shade, vec3 own) { c *= 1.0 - 0.16 * soft(shade, 0.022); c = mix(c, own, soft(d, u_view.w)); }
float box(vec2 p, vec2 half_) { vec2 d = abs(p) - half_; return max(d.x, d.y); }
float quarter(vec2 p, float r) { return max(length(p) - r, max(-p.x, -p.y)); }
vec3 place(vec2 p) {
    vec3 wall = vec3(0.953, 0.945, 0.925), red = vec3(0.898, 0.224, 0.122), blue = vec3(0.122, 0.286, 0.788), black = vec3(0.067), sand = vec3(0.905, 0.780, 0.560); vec2 down = vec2(-0.008, 0.012);
    vec3 c = wall * (1.0 + 0.010 * grain(p * 380.0)); c *= 0.985 + 0.03 * exp(-square(p.x / 0.6) - square((p.y - 0.8) / 0.5));
    if (u_view.y > 0.5) { vec2 at = p - vec2(0.42 + 0.02 * sw(50.0, 0.0), 0.88); c = by(c, 0.082 * c, vec3(0.0)); return mix(c, by(wall * 0.965, vec3(0.115, 0.112, 0.107), vec3(0.05)), soft(length(at) - 0.42, u_view.w)); }
    float side = min(0.5 * u_view.x, 0.95), slow = 0.012 * sw(80.0, 0.0), other = 0.012 * sw(60.0, 0.4);
    vec2 a = p - vec2(side - 0.16, 0.80 + slow); lay(c, length(a) - 0.235, length(a + down) - 0.235, red);
    vec2 b = p - vec2(-side - 0.01, 0.26 + other); lay(c, quarter(b, 0.36), quarter(b + down, 0.36), blue);
    vec2 d = p - vec2(-side + 0.33, 0.86 - slow); lay(c, box(d, vec2(0.17, 0.020)), box(d + down, vec2(0.17, 0.020)), black);
    vec2 e = p - vec2(side - 0.13, 0.30 - other); lay(c, box(e, vec2(0.13, 0.085)), box(e + down, vec2(0.13, 0.085)), sand); vec2 f = e - vec2(-0.10, 0.10); lay(c, length(f) - 0.045, length(f + down) - 0.045, black);
    // The floor of the room.
    return mix(c, vec3(0.915, 0.900, 0.868), soft(p.y - 0.055, u_view.w));
}
