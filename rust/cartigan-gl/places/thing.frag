#version 300 es
precision highp float;
COMMON
in vec3 v_normal;
in vec2 v_open;
flat in vec3 v_color;
flat in vec3 v_look;
out vec4 color;
AIR
void main() {
    vec3 n = normalize(v_normal);
    if (!gl_FrontFacing) n = -n;
    // How a studio lights a round, glossy thing, rendered in Blender by day and by night.
    vec2 at = 0.5 + 0.485 * vec2(n.x, -n.y); at.x *= 0.5;
    vec2 cap = u_mood.x > 0.0 ? u_mood.x * texture(u_caps, at).rg : vec2(0.0);
    if (u_mood.x < 1.0) cap += (1.0 - u_mood.x) * texture(u_caps, at + vec2(0.5, 0.0)).rg;
    cap *= cap * 1.6;
    vec3 base = v_color * v_color, sky = air(v_open.y);
    float open = mix(0.45, 1.0, v_open.x);
    vec3 c = base * (cap.r * by(1.42, 3.0, 2.5) + 0.10 * sky * sky) * open;
    // Light that went a little way through it keeps its color strong in the shade.
    c += base * base * 0.16 * (1.0 - cap.r) * by(1.0, 0.5, 0.2);
    c += cap.g * v_look.y * by(1.15, 0.90, 0.70) * open;
    c = sqrt(clamp(c, 0.0, 1.0));
    c = mix(c, sky, v_look.x);
    color = vec4(clamp(u_dye * c, 0.0, 1.0), 1.0) * v_look.z * u_shown;
}
