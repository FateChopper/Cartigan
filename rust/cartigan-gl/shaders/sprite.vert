#version 300 es
precision highp float;
layout(location=0) in vec4 a_rect;
layout(location=1) in vec4 a_uv;
layout(location=2) in vec4 a_top;
layout(location=3) in vec4 a_bottom;
layout(location=4) in vec4 a_shape;
layout(location=5) in vec4 a_clip;
uniform vec2 u_size;
out vec2 v_local;
out vec2 v_uv;
out vec4 v_color;
flat out vec2 v_half;
flat out vec3 v_shape;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    // Room for antialiasing, or for the blur of a soft shape.
    float grow = a_shape.w == 0.0 ? a_shape.y + 1.0 : (a_shape.w == 3.0 || a_shape.w >= 8.0 ? 1.0 : 0.0);
    vec2 local = corner * (a_rect.zw + grow);
    float s = sin(a_shape.z), c = cos(a_shape.z);
    vec2 pixel = a_rect.xy + vec2(c * local.x - s * local.y, s * local.x + c * local.y);
    if (a_shape.z == 0.0) {
        // Cut to the clip rectangle here, so clipping costs nothing per pixel.
        pixel = clamp(pixel, a_clip.xy, a_clip.zw);
        local = pixel - a_rect.xy;
    }
    vec2 t = local / max(a_rect.zw, vec2(0.0001)) * 0.5 + 0.5;
    v_local = local;
    v_uv = mix(a_uv.xy, a_uv.zw, t);
    v_color = mix(a_top, a_bottom, clamp(t.y, 0.0, 1.0));
    v_half = a_rect.zw;
    v_shape = vec3(a_shape.w == 6.0 ? a_shape.x : min(a_shape.x, min(a_rect.z, a_rect.w)), a_shape.yw);
    gl_Position = vec4(pixel / u_size * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
}
