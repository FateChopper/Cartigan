#version 300 es
precision highp float;
precision highp int;
centroid in highp vec2 v_uv;
centroid in highp float v_across;
in highp vec2 v_smooth;
in highp vec2 v_local;
flat in highp vec4 v_tint;
flat in highp vec4 v_to;
flat in highp vec4 v_info;
flat in highp vec2 v_half;
in highp vec3 v_eye;
flat in highp vec4 v_face;
flat in highp vec2 v_hole;
flat in highp vec4 v_well;
flat in highp vec4 v_edge;
SAMPLERS
out vec4 color;
highp vec2 dx, dy;
vec4 look(int layer, highp vec2 uv) {
    SAMPLE
    return vec4(0.0);
}
// How many pixels a large picture has.
highp vec2 extent(int layer) {
    SIZES
    return vec2(1.0);
}
// A picture that is shown larger than it is. The curve through its pixels keeps edges sharper than
// straight lines from one to the next.
vec4 enlarged(int layer, highp vec2 uv, highp vec2 size) {
    highp vec2 at = uv * size, middle = floor(at - 0.5) + 0.5, t = at - middle;
    highp vec2 w0 = t * (-0.5 + t * (1.0 - 0.5 * t));
    highp vec2 w1 = 1.0 + t * t * (-2.5 + 1.5 * t);
    highp vec2 w2 = t * (0.5 + t * (2.0 - 1.5 * t));
    highp vec2 w3 = t * t * (-0.5 + 0.5 * t);
    highp vec2 w12 = w1 + w2;
    highp vec2 p0 = (middle - 1.0) / size, p3 = (middle + 2.0) / size;
    highp vec2 p12 = (middle + w2 / w12) / size;
    vec4 c = look(layer, vec2(p12.x, p0.y)) * w12.x * w0.y
           + look(layer, vec2(p0.x, p12.y)) * w0.x * w12.y
           + look(layer, p12) * w12.x * w12.y
           + look(layer, vec2(p3.x, p12.y)) * w3.x * w12.y
           + look(layer, vec2(p12.x, p3.y)) * w12.x * w3.y;
    highp float all = w12.x * w0.y + w12.y * (w0.x + w12.x + w3.x) + w12.x * w3.y;
    return clamp(c / all, 0.0, 1.0);
}
uniform highp sampler2D u_grain;
LIGHT
void main() {
    highp vec3 lean = vec3(0.0);
    int layer = int(v_info.x + 0.5);
    dx = dFdx(v_smooth);
    dy = dFdy(v_smooth);
    highp float soft = max(fwidth(v_local.x) + fwidth(v_local.y), 0.0001) * 0.5;
    vec4 c;
    float outline = 1.0;
    if (layer == FILL) {
        c = mix(v_tint, v_to, v_across);
        c.rgb *= c.a;
    } else if (layer == GLYPHS) {
        c = vec4(v_tint.rgb, 1.0) * look(layer, v_uv).r;
    } else {
        highp vec2 uv = v_uv;
        highp float down = v_info.y > 0.0 ? v_info.y : 0.0;
        bool grown = false;
        highp vec2 size;
        if (layer > ART) {
            size = extent(layer);
            grown = max(dot(dx * size, dx * size), dot(dy * size, dy * size)) < 0.8;
        }
        c = grown ? enlarged(layer, uv, size) : look(layer, uv);
        if (v_info.y < -2.5) {
            // Out of focus.
            dx *= 7.0; dy *= 7.0;
            c = 0.4 * look(layer, uv) + 0.15 * (look(layer, uv + 0.6 * dx) + look(layer, uv - 0.6 * dx) + look(layer, uv + 0.6 * dy) + look(layer, uv - 0.6 * dy));
        } else if (v_info.y < -1.5) {
            // Which way its round edges face.
            highp vec2 to = vec2(1.3 * v_to.x, 0.0);
            dx *= 1.6; dy *= 1.6;
            highp vec2 g = vec2(look(layer, uv + to).a - look(layer, uv - to).a, look(layer, uv + to.yx).a - look(layer, uv - to.yx).a);
            lean = -0.95 * (v_edge.xyz * g.x + cross(v_face.xyz, v_edge.xyz) * g.y);
        }
        if (down > 0.0) outline = look(layer, uv + vec2(0.0, down)).a;
        if (down > 0.0) {
            c = vec4(c.rgb + v_tint.rgb * c.a, outline);
        } else if (v_info.y < 0.0) {
            c = vec4(v_tint.rgb * c.a, c.a);
        } else {
            c.rgb *= layer >= ART ? v_tint.rgb * c.a : v_tint.rgb;
        }
    }
    if (v_info.z > 0.0) {
        highp vec2 q = abs(v_local) - v_half + v_info.z;
        highp float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - v_info.z;
        c *= clamp(0.5 - d / soft, 0.0, 1.0);
        if (v_hole.x > 0.0) c *= clamp(0.5 + (length(v_local) - v_hole.x) / soft, 0.0, 1.0);
    }
    // How much of the window's light and of the light around it gets here.
    highp float sun = 1.0, air = v_info.y < -1.5 && v_info.y > -2.5 ? 1.3 : 1.0;
    if (v_edge.w > 0.0 && c.a > 0.004) {
        // Paper on the ground of a recess. The opening is above it, so its edge hides some of it.
        highp vec3 n = v_face.xyz, v = normalize(v_eye);
        highp vec3 low = cross(n, v_edge.xyz);
        highp vec2 p = v_local - v_well.xy, half_ = v_well.zw;
        highp float round_ = v_edge.w;
        highp float paper = box(p, half_ - GAP, round_ - GAP);
        highp vec2 slant = vec2(dot(v, v_edge.xyz), dot(v, low)) / max(dot(v, n), 0.04);
        highp float mouth = box(p + slant * WELL, half_, round_);
        // It was cut out of a white sheet.
        highp float cut_ = smoothstep(-0.9 - soft, -0.9 + soft, paper);
        c.rgb = mix(c.rgb, vec3(0.93) * c.a, 0.8 * cut_);
        c *= clamp(0.5 - paper / soft, 0.0, 1.0)
           * clamp(0.5 - mouth / soft, 0.0, 1.0);
        slant = vec2(dot(LAMP, v_edge.xyz), dot(LAMP, low)) / max(dot(LAMP, n), 0.2);
        sun = smoothstep(1.0, -1.0, box(p + slant * WELL, half_, round_));
        air = mix(0.66, 1.0, smoothstep(0.0, 5.0, -box(p, half_, round_)));
    }
    if (v_face.w > 0.0 && c.a > 0.004) {
        // Paper or film on a solid part, in the same light.
        highp vec3 n = normalize(v_face.xyz + lean), v = normalize(v_eye);
        highp vec3 even = c.rgb / c.a;
        // White paper throws back more light than plastic of any color.
        even = even * even * air * 1.36 * (ambient(n) + sun * u_studio[2] * key(n));
        highp float f = fresnel(max(dot(n, v), 0.0)) * v_face.w;
        // Not quite flat, like the front under it.
        highp vec3 bent = normalize(n + vec3(0.1 * v_local / v_half, 0.0));
        if (v_edge.w > 0.0) {
            // Coated paper has fibers, which only the light on it shows.
            highp vec2 bump = texture(u_grain, v_local / 70.0).xy * 2.0 - 1.0;
            bent = normalize(bent + 0.05 * vec3(bump, 0.0));
        }
        even = even * (1.0 - f) + f * air * around(reflect(-v, bent), 0.08);
        c.rgb = vec3(film(even)) * c.a;
    }
    c *= v_info.w;
    // What can't be seen must not hide the planes behind it.
    if (c.a < 0.012) discard;
    color = c;
}
