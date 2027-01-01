#version 300 es
precision mediump float;
in highp vec2 v_at;
uniform highp vec4 u_view; uniform sampler2D u_half; uniform highp float u_shown; uniform vec3 u_tint;
out vec4 color;
void main() {
    highp float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4(texture(u_half, vec2(v_at.x / u_view.x + 0.5, v_at.y)).rgb + noise / 220.0, 1.0) * u_shown;
    color.rgb *= u_tint;
}
