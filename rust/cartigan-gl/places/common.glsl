uniform vec4 u_view;  // width, 1 below, first copy, pixel
uniform vec3 u_mood;  // how much it is light, dark and black
uniform vec3 u_shade; // the color of the folder, or of the avatar
uniform mat3 u_dye;   // turns the colors when the theme isn't mint
uniform float u_phase;
uniform float u_shown; // less than 1 while it comes or goes
uniform float u_beside; // 1 where the name stands at the left, beside the folder
uniform vec2 u_walk;  // how far going through the folders carried it to the side, and how fast that goes
uniform vec4 u_rings[6]; // the waves that fingers started: where on the sheet, how old, how strong
uniform float u_ring_count; // how many of them move now; 0 skips all of them
uniform vec3 u_tint; // the hour of the day-night cycle, or white
uniform sampler2D u_sea, u_sky, u_day, u_night, u_caps;
const float TAU = 6.2831853;
vec3 by(vec3 a, vec3 b, vec3 c) { return a * u_mood.x + b * u_mood.y + c * u_mood.z; }
float by(float a, float b, float c) { return a * u_mood.x + b * u_mood.y + c * u_mood.z; }
// For what may be below zero, where every chip does something else in `pow`.
float square(float x) { return x * x; }
// A soft step that may also go down. What `smoothstep` does then is up to the graphics chip.
float rise(float from, float to, float x) { x = clamp((x - from) / (to - from), 0.0, 1.0); return x * x * (3.0 - 2.0 * x); }
// On a narrow screen what floats at the sides is a little smaller, so that nothing meets.
float slim() { return min(1.0, 0.45 + 0.31 * u_view.x); }
// Everything goes round a whole number of times in 3000 seconds, so nothing ever jumps.
float go(float rounds) { return fract(u_phase * rounds); }
float sw(float rounds, float start) { return sin(TAU * (fract(u_phase * rounds) + start)); }
// Whole numbers of 16 bits, which are exact on mediump too. Cheaper than a sine.
float dice(int i, float k) {
    mediump uint a = uint(i);
    mediump uint b = uint(int(k));
    mediump uint x = (a + b * 1031u) & 65535u;
    x ^= x >> 3u; x = (x * 405u) & 65535u; x ^= x >> 8u;
    x ^= x >> 3u; x = (x * 405u) & 65535u; x ^= x >> 8u;
    return float(x >> 6u) / 1024.0;
}
// Where the ground meets the sky, and how far away the eye is.
const float LINE = 0.485, LONG = 1.8;
// Both screens are one sheet: the upper one from 1 down to 0, and the lower one goes on below. It is a
// little smaller in the hand, so it shows a little less.
const float LESS = 0.874;
// What floats where the name stands goes to the middle on such a screen.
vec4 aside(vec4 a) { return u_beside > 0.5 && a.x < -0.30 && a.y > 0.50 && a.y < 0.78 ? vec4(a.x + 0.44, a.yzw) : a; }
vec2 sheet(vec2 p) { return u_view.y > 0.5 ? vec2(p.x, p.y - 1.0) * LESS : p; }
// How high the waves of the fingers stand there, on something flat.
float stir(vec2 at) {
    if (u_ring_count < 0.5) return 0.0;
    float crest = 0.0;
    for (int i = 0; i < 6; i++) {
        vec4 r = u_rings[i]; if (r.w <= 0.0) continue;
        float x = (length(at - r.xy) - 0.02 - 0.62 * r.z) / (0.045 + 0.035 * r.z); crest += r.w * exp(-x * x) * cos(x * 2.4);
    }
    return crest;
}
// The same on the ground. Wider and weaker the farther they get.
float roll(vec2 on) {
    if (u_ring_count < 0.5) return 0.0;
    float crest = 0.0;
    for (int i = 0; i < 6; i++) {
        vec4 r = u_rings[i]; if (r.w <= 0.0 || r.y > LINE - 0.04) continue;
        float wide = 0.06 + 2.5 * r.z, x = (length(on - vec2(r.x * LONG, LONG) / (LINE - r.y)) - wide) / (0.13 + 0.085 * wide); crest += r.w * exp(-x * x) * cos(x * 2.4);
    }
    return crest;
}
// Where a wave pushes what floats.
vec2 push(vec2 at) {
    if (u_ring_count < 0.5) return vec2(0.0);
    vec2 o = vec2(0.0);
    for (int i = 0; i < 6; i++) {
        vec4 r = u_rings[i]; if (r.w <= 0.0) continue;
        vec2 to = at - r.xy; float d = max(length(to), 0.03), x = (d - 0.02 - 0.62 * r.z) / 0.16; o += to / d * r.w * exp(-x * x);
    }
    return o;
}
