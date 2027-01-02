#version 300 es
precision highp float;
in vec2 v_at;
out vec4 color;
COMMON
// The picture from Blender reaches down through the lower screen. A wider screen sees less of its height.
vec2 on_plate(vec2 at) { float k = max(1.0, 0.505 * u_view.x); at = vec2(at.x, at.y - 0.33) / k + vec2(0.0, 0.33); at = vec2(0.5 + 0.5 * at.x, (1.0 - at.y) / 1.9);
    // Each screen only has its own part of the picture.
    return u_view.y > 0.5 ? (at - vec2(0.08, 0.50)) / vec2(0.84, 0.50) : at / vec2(1.0, 0.56);
}
vec4 plate(vec2 at, float blur) {
    vec4 c = vec4(0.0);
    if (u_mood.x > 0.0) c += u_mood.x * texture(u_day, at, blur);
    if (u_mood.x < 1.0) c += (1.0 - u_mood.x) * texture(u_night, at, blur);
    return c;
}
// The land in it, with the sky cut out. It leans a little as long as the folders go by, and a wave bends it.
vec4 land(vec2 at, float blur) { return plate(on_plate(at + vec2(0.030 * clamp(u_walk.y, -1.0, 1.0), 0.0) - 0.012 * push(at)), blur); }
// How much lighter or darker the ground is here than around here. Near you everything is close to one
// color so that words can be read, and this gives it back its shape.
float shape(vec4 ground, vec2 at, float much) {
    vec3 w = vec3(0.3, 0.5, 0.2); return u_view.y < 0.5 ? 1.0 : clamp(1.0 + much * (dot(ground.rgb, w) / max(dot(plate(at, 5.5).rgb, w), 0.05) - 1.0), 0.6, 1.5);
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
    color.rgb *= u_tint;
#ifdef LIGHT_PAPER
    // Clamp after tinting, before the wallpaper fades, so dark letters stay readable at every hour.
    float hour = clamp((1.0 - min(u_tint.r, min(u_tint.g, u_tint.b))) / 0.1, 0.0, 1.0) * u_mood.x;
    if (hour > 0.0) {
        vec3 tinted = clamp((c + noise / 220.0) * u_tint, 0.0, 1.0);
        float grey = sqrt(dot(tinted * tinted, vec3(0.2126, 0.7152, 0.0722)));
        float lift = max(0.0, (0.67 - grey) / max(1.0 - grey, 0.001));
        color = vec4(mix(tinted, vec3(1.0), lift * hour), 1.0) * u_shown;
    }
#endif
}
