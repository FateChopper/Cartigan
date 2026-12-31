#version 300 es
precision highp float;
layout(location=0) in vec4 a_corner0;
layout(location=1) in vec4 a_corner1;
layout(location=2) in vec4 a_corner2;
layout(location=3) in vec4 a_corner3;
layout(location=4) in vec4 a_uv;
layout(location=5) in vec4 a_tint;
layout(location=6) in vec4 a_to;
layout(location=7) in vec4 a_info;
layout(location=8) in vec4 a_size;
layout(location=9) in vec4 a_face;
layout(location=10) in vec4 a_eye;
layout(location=11) in vec4 a_well;
layout(location=12) in vec4 a_across;
uniform vec2 u_size;
uniform vec2 u_flip;
out highp vec3 v_eye;
flat out highp vec4 v_well;
flat out highp vec4 v_edge;
flat out highp vec4 v_face;
flat out highp vec2 v_hole;
// Edges cross pixels whose middle is outside of the plane, so stay inside for the picture.
centroid out vec2 v_uv;
centroid out float v_across;
out vec2 v_smooth;
out vec2 v_local;
flat out vec4 v_tint;
flat out vec4 v_to;
flat out vec4 v_info;
flat out vec2 v_half;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_uv = mix(a_uv.xy, a_uv.zw, corner);
    v_smooth = v_uv;
    v_across = corner.x;
    v_half = a_size.xy * 0.5;
    v_local = (corner * 2.0 - 1.0) * v_half;
    v_tint = a_tint;
    v_to = a_to;
    v_info = a_info;
    vec4 top = corner.x == 0.0 ? a_corner0 : a_corner1;
    vec4 bottom = corner.x == 0.0 ? a_corner2 : a_corner3;
    gl_Position = corner.y == 0.0 ? top : bottom;
    v_face = a_face;
    v_well = a_well;
    v_edge = a_across;
    v_hole = a_size.zw;
    if (a_eye.z > 0.0) {
        // Back from the screen to the place in space.
        float w = gl_Position.w;
        vec2 q = vec2(gl_Position.x + w, w - gl_Position.y) * u_size / (2.0 * a_eye.w);
        v_eye = a_eye.xyz - vec3(q + a_eye.xy * (1.0 - w), a_eye.z * (1.0 - w));
    } else {
        v_eye = vec3(0.0, 0.0, 1.0);
    }
    if (u_flip.x > 0.5) {
        // Upside down below the ground.
        float w = gl_Position.w, unit = 2.0 * a_eye.w / u_size.y;
        gl_Position.y = 2.0 * w - gl_Position.y + 2.0 * unit * (a_eye.y - u_flip.y - a_eye.y * w);
    }
}
