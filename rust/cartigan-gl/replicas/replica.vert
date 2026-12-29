#version 300 es
precision highp float;
layout(location=0) in vec3 a_at;
layout(location=1) in vec2 a_way;
layout(location=2) in vec2 a_kind; // material, and how open it lies
uniform vec2 u_size;
uniform vec4 u_part[3];
uniform vec4 u_eye;
uniform vec4 u_order;
uniform vec2 u_flip;
uniform float u_reach;
uniform float u_world_;
uniform sampler2D u_world;
out vec3 v_at;     // on the screen, in units
out vec3 v_own;    // on the machine
out vec3 v_normal;
out vec3 v_out;    // the same on the machine
out float v_open;
flat out int v_kind;
out vec3 v_sky;
flat out float day; // how bright the wallpaper is
LITE
void main() {
    vec3 own = a_at * u_reach;
    vec3 n = vec3(a_way, 1.0 - abs(a_way.x) - abs(a_way.y));
    if (n.z < 0.0) n.xy = (1.0 - abs(n.yx)) * vec2(n.x >= 0.0 ? 1.0 : -1.0, n.y >= 0.0 ? 1.0 : -1.0);
    n = normalize(n);
    vec3 p = vec3(dot(u_part[0], vec4(own, 1.0)), dot(u_part[1], vec4(own, 1.0)), dot(u_part[2], vec4(own, 1.0)));
    v_normal = vec3(dot(u_part[0].xyz, n), dot(u_part[1].xyz, n), dot(u_part[2].xyz, n));
    v_at = p; v_own = own; v_out = n; v_open = a_kind.y / 255.0; v_kind = int(a_kind.x + 0.5);
    day = 1.0;
    if (u_world_ > 0.0) day = smoothstep(0.10, 0.62, dot(textureLod(u_world, vec2(0.5, 0.6), 7.0).rgb, vec3(0.3, 0.5, 0.2)));
    v_sky = LITE && u_world_ > 0.0 ? textureLod(u_world, vec2(0.5, 0.5 - 0.42 * v_normal.y), 5.0).rgb : vec3(0.0);
    // The mirror image is the machine itself, upside down below the ground.
    if (u_flip.x > 0.5) p.y = 2.0 * u_flip.y - p.y;
    vec2 s = 2.0 * u_eye.w / u_size;
    float w = max((u_eye.z - p.z) / u_eye.z, 0.05);
    gl_Position = vec4((p.x - u_eye.x + u_eye.x * w) * s.x - w, w - (p.y - u_eye.y + u_eye.y * w) * s.y, 0.0, w);
    float near = clamp(p.z / u_order.z, -0.9, 0.9);
    gl_Position.z = u_order.x * w - u_order.y * (near + u_order.w * w);
}
