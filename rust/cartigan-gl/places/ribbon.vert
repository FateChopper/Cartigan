#version 300 es
precision highp float;
precision highp int;
COMMON
out vec3 v_normal;
out vec3 v_along;
out vec3 v_color;
out vec3 v_at;   // along, across from -1 to 1, and how high on the screen
flat out vec2 v_look; // haze, and which one it is
const int LONG_ = 160, ACROSS = 10;
RIBBON
void main() {
    int quad = gl_VertexID / 6, k = gl_VertexID % 6; vec2 c = k == 0 ? vec2(0.0) : k == 1 || k == 3 ? vec2(1.0, 0.0) : k == 2 || k == 5 ? vec2(0.0, 1.0) : vec2(1.0);
    vec2 uv = (vec2(quad % LONG_, quad / LONG_) + c) / vec2(LONG_, ACROSS); vec3 at, n, along, col; float haze; int i = gl_InstanceID + int(u_view.z) + (u_view.y > 0.5 ? 3 : 0);
    // Three on the upper screen, two more on the lower one.
    if (i > 4) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); v_normal = v_along = v_color = v_at = vec3(0.0); v_look = vec2(0.0); return; }
    ribbon(i, uv, at, n, along, col, haze);
    v_normal = n; v_along = along; v_color = col; v_at = vec3(at.x, uv.y * 2.0 - 1.0, at.y); v_look = vec2(haze, float(i));
    float w = (5.0 - at.z) / 5.0; vec2 to = vec2(at.x, at.y - 0.5); if (u_view.y > 0.5) to = vec2(to.x, to.y + 0.5 * w) / LESS + vec2(0.0, 0.5 * w); gl_Position = vec4(to.x * 2.0 / u_view.x, to.y * 2.0, -at.z * 0.2 * w, w);
}
