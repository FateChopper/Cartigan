#version 300 es
precision highp float;
precision highp int;
COMMON
out vec2 v_to;
out vec2 v_at;
flat out vec4 v_color; // and how visible
flat out vec4 v_look;  // what it is, and three numbers of its own
struct Mote { vec2 at, size; float roll; vec4 color, look; };
MOTES
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    Mote m = mote(gl_InstanceID + int(u_view.z));
    float s = sin(m.roll), c = cos(m.roll); vec2 to = corner * m.size; to = vec2(c * to.x - s * to.y, s * to.x + c * to.y);
    v_to = corner; v_color = m.color; v_look = m.look; v_at = m.at + to;
    gl_Position = m.color.a <= 0.0 ? vec4(2.0, 2.0, 2.0, 1.0) : vec4(v_at.x * 2.0 / u_view.x, v_at.y * 2.0 - 1.0, 0.0, 1.0);
}
