#version 300 es
precision highp float;
uniform vec4 u_place;
uniform vec4 u_much; // of the mirror image and of the shade, and where that is: its middle and half its width
uniform sampler2D u_image;
in vec2 v_uv;
out vec4 color;
const float TAU = 6.2831853;
void main() {
    // How far under the edge of the ground, in units. Waves look larger where they are closer.
    float down = (u_place.x - v_uv.y) / u_place.z;
    float x = v_uv.x * u_place.y / u_place.z;
    vec2 e = vec2((x - u_much.z) / u_much.w, down / 15.0);
    float round_ = dot(e, e);
    float shade = u_much.y * (0.27 * exp(-1.9 * round_) + 0.14 * exp(-0.55 * round_));
    vec4 c = vec4(vec3(0.0, 0.07, 0.11), 1.0) * shade;
    if (u_much.x > 0.0 && down > 0.0) {
        float t = u_place.w * TAU, far = 1.0 + down * 0.035;
        float wave = sin(down * 0.30 / far + x * 0.021 + 40.0 * t) + 0.6 * sin(down * 0.47 / far - x * 0.034 + 63.0 * t) + 0.35 * sin(x * 0.06 + down * 0.17 - 51.0 * t);
        float by = (0.5 + 0.05 * down) * wave;
        vec2 at = v_uv + vec2(by * 0.8 / u_place.y, by) * u_place.z;
        float soft = (2.4 + 0.035 * down) * u_place.z;
        vec4 m = 0.32 * texture(u_image, at) + 0.22 * (texture(u_image, at + vec2(0.0, soft)) + texture(u_image, at - vec2(0.0, soft)))
               + 0.12 * (texture(u_image, at + vec2(soft / u_place.y, 0.0)) + texture(u_image, at - vec2(soft / u_place.y, 0.0)));
        m *= u_much.x * exp(-down * 0.0105) * smoothstep(0.0, 4.0, down) * (0.90 + 0.10 * wave);
        c = m + c * (1.0 - m.a);
    }
    color = c;
}
