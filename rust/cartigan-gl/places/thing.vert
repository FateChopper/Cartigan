#version 300 es
precision highp float;
precision highp int;
layout(location=0) in vec4 a_at;     // place from -1 to 1, and which color
layout(location=1) in vec4 a_normal; // and how open it lies
COMMON
out vec3 v_normal;
out vec2 v_open;
flat out vec3 v_color;
flat out vec3 v_look; // haze, gloss, shown
const float FAR = 5.0;
struct Thing { vec3 at; vec4 turn; vec3 size, one, two, three; float haze, gloss, shown; };
vec4 turn(float pitch, float yaw, float roll) {
    vec3 s = sin(0.5 * vec3(pitch, yaw, roll)), c = cos(0.5 * vec3(pitch, yaw, roll));
    vec4 a = vec4(-s.z * s.y, c.z * s.y, s.z * c.y, c.z * c.y);
    return vec4(a.w * s.x + a.x * c.x, a.y * c.x + a.z * s.x, a.z * c.x - a.y * s.x, a.w * c.x - a.x * s.x);
}
vec3 turned(vec4 q, vec3 v) { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
// One that this screen doesn't show.
Thing none() { return Thing(vec3(0.0), vec4(0.0, 0.0, 0.0, 1.0), vec3(1.0), vec3(0.0), vec3(0.0), vec3(0.0), 0.0, 0.0, 0.0); }
THINGS
void main() {
    Thing t = thing(gl_InstanceID + int(u_view.z));
    vec3 at = turned(t.turn, a_at.xyz * t.size) + t.at;
    v_normal = turned(t.turn, a_normal.xyz / max(t.size, 1e-4));
    int tint = int(a_at.w * 8.0 + 0.5);
    v_color = tint == 0 ? t.one : tint == 1 ? t.two : tint == 3 ? mix(t.one, vec3(1.0), 0.72) : t.three;
    v_open = vec2(a_normal.w, at.y); v_look = vec3(t.haze, t.gloss, t.shown);
    float w = (FAR - at.z) / FAR; vec2 to = vec2(at.x, at.y - 0.5);
    if (u_view.y > 0.5) to = vec2(to.x, to.y + 0.5 * w) / LESS + vec2(0.0, 0.5 * w);
    gl_Position = t.shown <= 0.0 ? vec4(2.0, 2.0, 2.0, 1.0) : vec4(to.x * 2.0 / u_view.x, to.y * 2.0, -at.z * 0.2 * w, w);
}
