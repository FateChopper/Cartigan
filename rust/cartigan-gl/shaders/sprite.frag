#version 300 es
precision mediump float;
in highp vec2 v_local;
in highp vec2 v_uv;
in vec4 v_color;
flat in highp vec2 v_half;
flat in highp vec3 v_shape;
uniform highp vec2 u_size;
uniform sampler2D u_glyphs;
uniform sampler2D u_art;
uniform sampler2D u_page;
uniform sampler2D u_skin;
out vec4 color;
// A glossy ball of thin colored glass, lit from the upper left. `calm` takes its lights away.
vec4 bubble(highp vec2 p, vec4 tint, float calm) {
    float r = length(p);
    float z = sqrt(max(1.0 - r * r, 0.0));
    // Seen at a slant it catches the sky, so its edge is bright all around.
    float rim = pow(1.0 - z, 2.4);
    vec3 pale = mix(tint.rgb, vec3(1.0), 0.62);
    vec3 c = mix(tint.rgb, pale, 0.22 - 0.2 * p.y);
    // The light that went through gathers on the other side.
    float through = max(dot(p, vec2(0.28, 0.96)), 0.0);
    c = mix(c, pale, 0.85 * calm * through * through * (1.0 - smoothstep(0.7, 1.02, r)));
    // Its skin breaks light into colors, most where it is seen at a slant.
    vec3 film = 0.5 + 0.5 * cos(6.2832 * (vec3(0.0, 0.33, 0.67) + 1.5 * r + 0.35 * p.x - 0.3 * p.y));
    c += (film - 0.36) * 0.3 * calm * smoothstep(0.5, 0.95, r);
    c = mix(c, vec3(1.0), 0.72 * rim);
    // A wide window in the upper half, bent by the ball.
    float window = smoothstep(0.0, 0.05, 0.85 - length(p - vec2(0.0, -0.05)));
    float sill = p.y - 0.42 * p.x * p.x + 0.16;
    window *= (1.0 - smoothstep(-0.03, 0.03, sill)) * (0.2 + 0.62 * (1.0 - smoothstep(-0.75, -0.1, p.y)));
    c = mix(c, vec3(1.0), window * calm);
    // The lamp itself, and its echo at the bottom.
    vec2 lamp = p - vec2(-0.46, -0.54);
    lamp = vec2(0.78 * lamp.x - 0.63 * lamp.y, 0.63 * lamp.x + 0.78 * lamp.y) / vec2(0.21, 0.095);
    vec2 echo = (p - vec2(0.5, 0.58)) / 0.075;
    float spark = 1.0 - smoothstep(0.75, 1.25, length(lamp));
    spark += 0.75 - 0.75 * smoothstep(0.5, 1.4, length(echo));
    c = mix(c, vec3(1.0), min(spark, 1.0) * calm);
    float solid = max(mix(0.86, 1.0, rim), max(window, spark));
    return vec4(clamp(c, 0.0, 1.0), min(solid, 1.0) * tint.a);
}
// A long piece of the same glass. `d` is how far inside its edge a place is, below 0, and `round` how
// wide the edge bends. The light stays above and below the words.
vec4 plate(highp vec2 local, highp vec2 half_size, highp float d, highp float round, vec4 tint, float calm) {
    highp vec2 p = local / half_size;
    float e = clamp(1.0 + d / round, 0.0, 1.0);
    float rim = pow(1.0 - sqrt(max(1.0 - e * e, 0.0)), 2.4);
    vec3 pale = mix(tint.rgb, vec3(1.0), 0.62);
    vec3 c = mix(tint.rgb, pale, calm * (0.05 - 0.09 * p.y));
    c = mix(c, pale, 0.5 * calm * max(p.y, 0.0) * smoothstep(0.4, 1.0, e));
    vec3 film = 0.5 + 0.5 * cos(6.2832 * (vec3(0.0, 0.33, 0.67) + 1.5 * e + 0.35 * p.x - 0.3 * p.y));
    c += (film - 0.4) * 0.12 * calm * smoothstep(0.6, 0.97, e);
    c = mix(c, vec3(1.0), rim * (0.6 - 0.12 * p.y));
    float sheen = smoothstep(0.0, 0.08, 0.86 - e) * (1.0 - smoothstep(-0.86, -0.3, p.y));
    c = mix(c, mix(pale, vec3(1.0), 0.4), 0.3 * calm * sheen);
    // The lamp and its echo, where the ends of the piece bend like a ball.
    highp vec2 corner = half_size - round;
    highp vec2 lamp = (local + corner) / round - vec2(-0.46, -0.54);
    lamp = vec2(0.78 * lamp.x - 0.63 * lamp.y, 0.63 * lamp.x + 0.78 * lamp.y) / vec2(0.19, 0.07);
    highp vec2 echo = ((local - corner) / round - vec2(0.52, 0.56)) / 0.065;
    float spark = 0.9 - 0.9 * smoothstep(0.7, 1.3, length(lamp));
    spark += 0.6 - 0.6 * smoothstep(0.5, 1.4, length(echo));
    c = mix(c, vec3(1.0), spark * calm);
    float solid = max(max(0.8 * rim, 0.3 * sheen * calm), spark * calm);
    return vec4(clamp(c, 0.0, 1.0), mix(tint.a, 1.0, solid));
}
highp float dots(highp vec2 p) { p = fract(p * vec2(0.1031, 0.1030)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.x); }
highp float cloth(highp vec2 p) {
    highp vec2 i = floor(p), f = p - i; f = f * f * (3.0 - 2.0 * f);
    return mix(mix(dots(i), dots(i + vec2(1.0, 0.0)), f.x), mix(dots(i + vec2(0.0, 1.0)), dots(i + vec2(1.0)), f.x), f.y);
}
// A sheet of colored paper that scissors cut. A sticker has a pale edge all around.
vec4 sheet(vec4 tint, highp float thick, bool seal) {
    // Corners are a few straight cuts, and no cut is quite straight.
    highp vec2 q = abs(v_local) - v_half + v_shape.x, m = max(q, 0.0);
    highp float around = max(max(m.x, m.y), max(0.9239 * m.x + 0.3827 * m.y, 0.3827 * m.x + 0.9239 * m.y));
    highp float d = around + min(max(q.x, q.y), 0.0) - v_shape.x;
    highp vec2 at = v_local + v_half;
    highp float unit = max(u_size.y / 1080.0, 0.5);
    d += (cloth(at / (58.0 * unit)) - 0.5) * 0.9 * thick;
    highp vec2 up = vec2(dFdx(d), dFdy(d));
    vec3 c = tint.rgb;
    float light = dot(c, vec3(0.3, 0.6, 0.1));
    if (seal) {
        highp float rim = 0.085 * v_half.x * 2.0;
        float pale = clamp(d + rim + 0.5, 0.0, 1.0);
        // The colored paper lies on the pale one, so its edge has a shadow.
        float fall = pale * exp(-max(d + rim, 0.0) / (0.45 * rim)) * clamp(v_local.y / v_half.y + 0.6, 0.0, 1.0);
        c = mix(c, vec3(1.0, 0.975, 0.93) * (1.0 - 0.34 * fall), pale);
        c += 0.10 * (1.0 - pale) * exp(-abs(d + rim + thick) / thick) * clamp(-v_local.y / v_half.y, 0.0, 1.0);
    }
    // Fibers, and the light on the upper edge of the sheet.
    float fiber = cloth(at / vec2(1.4, 4.6) / unit + 7.0) + cloth(at.yx / vec2(1.7, 5.3) / unit) - 1.0;
    float pulp = cloth(at / (64.0 * unit)) - 0.5;
    c *= 1.0 + (0.014 + 0.026 * (1.0 - light)) * fiber + 0.030 * pulp;
    float edge = clamp(1.0 + d / (1.6 * thick), 0.0, 1.0) * dot(normalize(up + 1e-5), vec2(-0.45, 0.89));
    c += edge * (edge > 0.0 ? 0.22 : 0.10) * mix(1.0, 0.5, light);
    return vec4(clamp(c, 0.0, 1.0), tint.a * clamp(0.5 - d, 0.0, 1.0));
}
// How far a place is from the edge of the rounded shape, below 0 inside.
highp float edge() {
    highp vec2 q = abs(v_local) - v_half + v_shape.x;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - v_shape.x;
}
// Light times its cover. A pinch of noise hides banding in dark gradients.
vec4 grain(vec3 c, float a) {
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    return vec4(c * a + noise / 255.0 * a, a);
}
void main() {
    if (v_shape.z == 8.0) {
        float cover = clamp(v_half.x - length(v_local) + 0.5, 0.0, 1.0);
        vec4 c = bubble(v_local / v_half.x, v_color, v_shape.y);
        c.a *= cover;
        color = vec4(c.rgb * c.a, c.a);
        return;
    }
    if (v_shape.z == 9.0) {
        // On its own way out, so that nothing else pays for it.
        highp float d = edge();
        vec4 c = plate(v_local, v_half, d, v_shape.x, v_color, v_shape.y);
        color = grain(c.rgb, c.a * clamp(0.5 - d, 0.0, 1.0));
        return;
    }
    if (v_shape.z >= 10.0) {
        vec4 c = sheet(v_color, v_shape.y, v_shape.z > 10.5);
        color = grain(c.rgb, c.a);
        return;
    }
    if (v_shape.z >= 5.0) {
        highp vec2 size = vec2(textureSize(u_skin, 0));
        // Between two steps, the sharper one counts more.
        vec4 c = texture(u_skin, v_uv / size, -0.5);
        if (v_shape.z == 6.0) {
            // The light of the part, and as much of its color as shows.
            float outline = texture(u_skin, (v_uv + vec2(0.0, v_shape.x)) / size, -0.5).a;
            c = vec4(c.rgb + v_color.rgb * c.a, outline);
        } else {
            c = v_shape.z == 7.0 ? vec4(v_color.rgb * c.a, c.a) : vec4(c.rgb * v_color.rgb, c.a);
        }
        color = c * v_color.a;
        return;
    }
    if (v_shape.z == 1.0) {
        color = v_color * texture(u_glyphs, v_uv).r;
        color.rgb = v_color.rgb * color.a;
        return;
    }
    highp float d = edge();
    vec4 c = v_color;
    float cover;
    if (v_shape.z == 3.0) {
        cover = clamp(0.5 - abs(d + v_shape.y * 0.5) + v_shape.y * 0.5, 0.0, 1.0);
    } else if (v_shape.y > 0.0) {
        // GLSL leaves it open what a step from the larger edge to the smaller one is.
        cover = 1.0 - smoothstep(-v_shape.y, v_shape.y, d);
        cover *= cover;
    } else {
        cover = clamp(0.5 - d, 0.0, 1.0);
    }
    if (v_shape.z == 2.0) c *= texture(u_art, v_uv, -0.5);
    if (v_shape.z == 4.0) c *= texture(u_page, v_uv);
    color = grain(c.rgb, c.a * cover);
}
