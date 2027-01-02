#version 300 es
precision highp float;
COMMON
in vec3 v_normal;
in vec3 v_along;
in vec3 v_color;
in vec3 v_at;
flat in vec2 v_look;
out vec4 color;
AIR
void main() {
    vec3 n = normalize(v_normal), t = normalize(v_along); if (n.z < 0.0) n = -n;
    // Silk lies in long soft folds, that open and close along it.
    float v = v_at.y, f = v * 5.2 + 1.9 * v_look.y + 0.9 * sin(TAU * (v_at.x * 0.35 - go(40.0)) + v_look.y), fold = cos(f) * (0.55 + 0.45 * sin(TAU * (v_at.x * 0.27 + go(30.0)) + 1.7 * v_look.y)) * (1.0 - v * v * v * v);
    vec3 across = normalize(cross(t, n)); n = normalize(n + across * 0.55 * fold); n.z = abs(n.z);
    const vec3 lamp = vec3(-0.36, 0.72, 0.59); vec3 h = normalize(lamp + vec3(0.0, 0.0, 1.0));
    float wrap = clamp(dot(n, lamp) * 0.55 + 0.45, 0.0, 1.0), th = dot(t, h), sheen = sqrt(max(1.0 - th * th, 0.0)) * max(dot(n, h), 0.0);
    vec3 base = v_color * v_color, c = base * mix(by(0.66, 0.24, 0.15), by(1.12, 1.25, 1.0), wrap * wrap * (1.5 - 0.5 * wrap)); vec3 pale = mix(v_color, vec3(1.0), 0.55);
    c += pale * pale * (by(0.42, 0.50, 0.42) * pow(sheen, 14.0) + by(0.22, 0.45, 0.45) * pow(sheen, 60.0));
    float edge = 1.0 - max(n.z, 0.0); c += base * edge * edge * by(0.35, 0.8, 0.7);            // light comes through where it turns away
    c += pale * pale * by(0.10, 0.0, 0.0); c = sqrt(clamp(c, 0.0, 1.0)); c = mix(c, air(v_at.z), v_look.x);
    color = vec4(clamp(u_dye * c, 0.0, 1.0), 1.0) * u_shown;
    color.rgb *= u_tint;
}
