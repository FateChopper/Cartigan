#version 300 es
precision highp float;
in vec2 v_at;
out vec4 color;
COMMON
DOME
void main() { color = vec4(dome(vec2(v_at.x / u_view.x + 0.5, v_at.y)) * 0.5, 1.0); }
