#version 300 es
precision highp float;
uniform vec2 u_span;  // where it begins and ends
uniform vec4 u_place; // height of the ground, width to height, units, and how far the water is
out vec2 v_uv;
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_uv = vec2(mix(u_span.x, u_span.y, at.x), at.y * (u_place.x + 36.0 * u_place.z));
    gl_Position = vec4(v_uv * 2.0 - 1.0, 0.0, 1.0);
}
