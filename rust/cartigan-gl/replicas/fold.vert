#version 300 es
precision highp float;
layout(location=0) in vec3 a_at;
layout(location=1) in vec2 a_way;
layout(location=2) in vec2 a_kind; // what it is made of, and how open it lies
layout(location=3) in vec4 a_row0;
layout(location=4) in vec4 a_row1;
layout(location=5) in vec4 a_row2;
layout(location=6) in vec4 a_eye;
layout(location=7) in vec4 a_size;
layout(location=8) in vec4 a_form;
layout(location=9) in vec4 a_color;
layout(location=10) in vec4 a_order;
layout(location=11) in vec4 a_look;
layout(location=12) in vec4 a_game0;
layout(location=13) in vec4 a_game1;
layout(location=14) in vec4 a_game2;
layout(location=15) in vec4 a_turns;
uniform vec2 u_size;
uniform vec2 u_flip;
// At most 15 of these, because some chips have no room for more.
out vec4 v_own;    // on the folder, and how open it lies
out vec3 v_normal;
out vec3 v_out;    // the same on the folder
out vec3 v_eye;
flat out vec4 v_color;
flat out vec4 v_look;
flat out vec4 v_games[3];
flat out vec4 v_turns;
flat out vec3 v_lamp;   // see below, and what it is made of
flat out mat3 v_turned; // from the folder to the screen
void main() {
    vec3 own = a_at * 160.0;
    vec3 n = vec3(a_way, 1.0 - abs(a_way.x) - abs(a_way.y));
    if (n.z < 0.0) n.xy = (1.0 - abs(n.yx)) * vec2(n.x >= 0.0 ? 1.0 : -1.0, n.y >= 0.0 ? 1.0 : -1.0);
    n = normalize(n);
    vec3 p = vec3(dot(a_row0, vec4(own, 1.0)), dot(a_row1, vec4(own, 1.0)), dot(a_row2, vec4(own, 1.0)));
    v_normal = vec3(dot(a_row0.xyz, n), dot(a_row1.xyz, n), dot(a_row2.xyz, n));
    v_own = vec4(own, a_kind.y / 255.0); v_out = n;
    v_eye = a_eye.xyz - p;
    v_turned = transpose(mat3(a_row0.xyz, a_row1.xyz, a_row2.xyz));
    v_color = a_color; v_look = a_look;
    // The water blurs what is finer than that.
    if (u_flip.x > 0.5) v_look.z = 1.0;
    v_games = vec4[3](a_game0, a_game1, a_game2); v_turns = a_turns;
    // Where shade falls on the folder, for each unit that something is in front of it.
    vec3 lamp = vec3(-0.40, -0.66, 0.636);
    vec3 l = vec3(dot(lamp, vec3(a_row0.x, a_row1.x, a_row2.x)), dot(lamp, vec3(a_row0.y, a_row1.y, a_row2.y)), dot(lamp, vec3(a_row0.z, a_row1.z, a_row2.z)));
    v_lamp = vec3(-l.xy / max(l.z, 0.3 * length(l)), a_kind.x);
    // The mirror image is the folder itself, upside down below the ground.
    if (u_flip.x > 0.5) p.y = 2.0 * u_flip.y - p.y;
    vec2 s = 2.0 * a_eye.w / u_size;
    float w = max((a_eye.z - p.z) / a_eye.z, 0.05);
    gl_Position = vec4((p.x - a_eye.x + a_eye.x * w) * s.x - w, w - (p.y - a_eye.y + a_eye.y * w) * s.y, 0.0, w);
    float near = clamp(p.z / a_order.z, -0.9, 0.9);
    gl_Position.z = a_order.x * w - a_order.y * (near + a_order.w * w);
}
