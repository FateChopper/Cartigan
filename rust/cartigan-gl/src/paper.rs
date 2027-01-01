//! The shaders of the player's own picture.

pub const VERTEX: &str = r"#version 300 es
precision highp float;
// How much of the picture is on the screen, and its upper left corner.
uniform vec4 u_place;
out vec2 v_at;
out float v_down;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_down = 1.0 - corner.y;
    v_at = u_place.zw + vec2(corner.x, v_down) * u_place.xy;
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

pub const FRAGMENT: &str = r"#version 300 es
precision highp float;
in vec2 v_at;
in float v_down;
uniform sampler2D u_picture;
// Over the picture, at the top and at the bottom.
uniform vec3 u_sky[2];
// How much of that, and how far the picture has come in.
uniform vec2 u_look;
// The darkest and the brightest grey that letters are readable on.
uniform vec2 u_limits;
// The hour of the day-night cycle, or white.
uniform vec3 u_tint;
out vec4 color;
void main() {
    vec4 own = texture(u_picture, v_at);
    vec3 sky = mix(u_sky[0], u_sky[1], v_down);
    vec3 c = mix(sky, own.rgb, own.a * (1.0 - u_look.x));
    // What the haze took from the colors comes back, at the same brightness.
    float bright = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = clamp(mix(vec3(bright), c, 1.0 + 1.6 * u_look.x), 0.0, 1.0);
    // The hour comes first, so that the readability limits hold for the color that is shown.
    c *= u_tint;
    float grey = sqrt(dot(c * c, vec3(0.2126, 0.7152, 0.0722)));
    c *= min(1.0, u_limits.y / max(grey, 0.001));
    c = mix(c, vec3(1.0), max(0.0, (u_limits.x - grey) / max(1.0 - grey, 0.001)));
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4((c + noise / 250.0) * u_look.y, u_look.y);
}";
