#version 300 es
precision highp float;
uniform vec4 u_view;
out vec2 v_at;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    // One unit is the height of the screen, up is up, and 0 is the middle.
    v_at = vec2((corner.x - 0.5) * u_view.x, corner.y);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
