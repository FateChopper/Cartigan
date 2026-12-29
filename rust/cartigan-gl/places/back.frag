#version 300 es
precision highp float;
in vec2 v_at;
out vec4 color;
COMMON
const float LINE = 0.485, LONG = 1.8;
// The picture from Blender. It is twice as wide as high. A wider screen sees less of its height.
vec2 on_plate(vec2 p) { float k = max(1.0, 0.505 * u_view.x); return vec2(0.5 + 0.5 * p.x / k, 1.0 - 0.33 - (p.y - 0.33) / k); }
vec4 plate(vec2 at, float blur) {
    vec4 c = vec4(0.0);
    if (u_mood.x > 0.0) c += u_mood.x * texture(u_day, at, blur);
    if (u_mood.x < 1.0) c += (1.0 - u_mood.x) * texture(u_night, at, blur);
    return c;
}
// Black is the night with nearly all of its light taken away, so that the screen can rest.
vec3 dim(vec3 c) { return mix(c, c * c * 0.85, u_mood.z); }
vec3 heaven(vec2 p, vec3 top, vec3 low) { return mix(low, top, pow(clamp((p.y - LINE) / 0.55, 0.0, 1.0), 0.75)); }
// Clouds from Blender. They sail by, how fast in rounds.
vec4 clouds(vec2 p, float rounds, float blur) {
    float up = max(atan(p.y - LINE, LONG), 0.0), around = atan(p.x, LONG) / TAU;
    return texture(u_sky, vec2(around * 2.0 + go(rounds), 1.0 - min(up * 2.0 + 0.03, 0.97)), blur) * vec4(1.0, rise(0.0, 0.10, up), 1.0, 1.0);
}
float cloth(vec2 at, float blur) { return texture(u_sea, at, blur).z; }
PLACE
void main() {
    vec3 c = place(v_at);
    // Quiet behind the name of what stands in the middle.
    float rest = exp(-square(v_at.x / 0.52) - square((v_at.y - 0.115) / 0.11)) * (1.0 - u_view.y);
    vec4 q = quiet();
    c = mix(c, q.rgb, q.a * rest);
    c = clamp(u_dye * c, 0.0, 1.0);
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4(c + noise / 220.0, 1.0) * u_shown;
}
