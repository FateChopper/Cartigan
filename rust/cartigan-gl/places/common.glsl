uniform vec4 u_view;  // width, 1 below, first copy, pixel
uniform vec3 u_mood;  // how much it is light, dark and black
uniform vec3 u_shade; // the color of the folder, or of the avatar
uniform mat3 u_dye;   // turns the colors when the theme isn't mint
uniform float u_phase;
uniform float u_shown; // less than 1 while it comes or goes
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
float dice(int i, float k) { return fract(sin(float(i) * 12.9898 + k * 78.233) * 43758.547); }
