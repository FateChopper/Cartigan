#version 300 es
precision highp float;
precision highp int;
in vec3 v_at;
in vec3 v_own;
in vec3 v_normal;
in vec3 v_out;
in float v_open;
flat in int v_kind;
uniform vec4 u_eye;
uniform vec2 u_flip;
uniform vec3 u_paint[24];
uniform vec4 u_feel[24];
uniform vec3 u_lid[3];
uniform vec3 u_hides;       // the color of that plate
uniform vec4 u_lamp;        // where the lamp is, and how bright
uniform vec3 u_glow;
uniform vec3 u_panes[6];
uniform vec4 u_uv[2];
uniform vec4 u_lit;        // both screens, the lamp, and whether there is a picture (1, or 2 if it fills the lower one)
uniform vec3 u_plain[2];
uniform float u_world_;
uniform float u_which;
uniform sampler2D u_grain;
uniform sampler2D u_world;
uniform sampler2D u_page;
out vec4 color;
LIGHT
LITE
const int GLASS_ = 5, LAMP_ = 9, UPPER = 10, LOWER = 11;
// How bright the wallpaper is.
flat in float day;
in vec3 v_sky;     // the wallpaper that a surface turned this way is lit by, when `LITE`
float rise(float a, float b, float x) { x = clamp((x - a) / (b - a), 0.0, 1.0); return x * x * (3.0 - 2.0 * x); }
// What a shell sees in a direction: the wallpaper, and the two windows of the studio.
vec3 seen(vec3 d, float rough) {
    if (LITE) {
        // Only the page, the wallpaper and the window above.
        float up = 0.5 - 0.5 * d.y;
        vec3 plain = mix(u_studio[1] * 0.42, u_studio[0] * 0.62, up), c = plain;
        if (u_world_ > 0.0) {
            vec3 w = textureLod(u_world, vec2(0.5 + 0.40 * d.x, 0.5 - 0.46 * d.y), 0.6 + 4.6 * rough).rgb;
            c = 1.05 * w * w + 0.10 * plain;
        }
        float front = dot(d, LAMP);
        if (front > 0.05) c += u_studio[2] * (9.0 / (1.0 + 5.0 * rough)) * pane(vec2(dot(d, LAMP_X), dot(d, LAMP_Y)) / front, vec2(0.46, 0.30), 0.05 + 0.9 * rough);
        return c;
    }
    vec3 c = around(d, rough);
    if (u_world_ > 0.0) {
        // The wallpaper is behind the machine. What is before it looks the same.
        vec3 w = textureLod(u_world, vec2(0.5 + 0.40 * d.x, 0.5 - 0.46 * d.y), 0.6 + 4.6 * rough).rgb;
        float up = 0.5 - 0.5 * d.y;
        vec3 plain = mix(u_studio[1] * 0.42, u_studio[0] * 0.62, smoothstep(0.2, 0.85, up));
        c = max(c - plain, 0.0) + 1.05 * w * w + 0.10 * plain;
    }
    // A long soft light above it, which slides over a shell that turns.
    const vec3 ROOF = vec3(-0.12, -0.955, 0.271), ROOF_Y = vec3(0.0, 0.273, 0.962);
    float over = dot(d, ROOF);
    if (over > 0.1) {
        vec2 p = vec2(d.x + 0.12, dot(d, ROOF_Y)) / over;
        float edge = 0.035 + 0.8 * rough;
        c += mix(0.42, 1.0, day) * u_studio[2] * (3.4 / (1.0 + 3.0 * rough)) * pane(p + vec2(0.0, 0.05), vec2(0.62, 0.15), edge) * (0.55 + 0.45 * rise(0.2, -0.2, p.y));
    }
    return c;
}
// The game's picture on a screen, from -1 to 1 on both axes. Blurred by lod.
vec3 picture(int pane, vec2 q, float lod) {
    vec2 at = 0.5 + 0.5 * q;
    if (u_lit.w < 0.5) { vec3 p = mix(u_plain[0], u_plain[1], at.y); return p; }
    vec4 uv = u_uv[pane];
    vec3 c = textureLod(u_page, mix(uv.xy, uv.zw, clamp(at, 0.0, 1.0)), lod).rgb;
    return c * c;
}
// Where a line from a point meets a plate: its place there from -1 to 1, and how far that is.
vec3 meet(vec3 from, vec3 to, vec3 at, vec3 right, vec3 down) {
    vec3 n = cross(right, down);
    float along = dot(to, n);
    float t = dot(at - from, n) / (abs(along) < 1e-4 ? 1e-4 : along);
    vec3 p = from + to * t - at;
    return vec3(dot(p, right) / dot(right, right), dot(p, down) / dot(down, down), t);
}
// How much of a soft-edged plate is there, with edges that get softer with the distance.
float inside(vec2 q, vec3 right, vec3 down, float soft) {
    vec2 out_ = (abs(q) - 1.0) * vec2(length(right), length(down));
    return rise(soft, -soft, max(out_.x, out_.y));
}
void main() {
    int kind = v_kind;
    vec3 base = u_paint[kind];
    vec4 feel = u_feel[kind];
    vec3 smooth_ = normalize(v_normal), n = smooth_;
    vec3 v = normalize(vec3(u_eye.xyz) - v_at);
    float px = LITE ? 1.0 : max(length(fwidth(v_own)), 0.001);
    float open_ = v_open;
    // An edge thinner than a pixel would glitter, so there the light spreads.
    float bent = min(1.1 * length(fwidth(smooth_)), 0.7);
    float rough = min(feel.x + 0.6 * bent, 1.0);
    bool glass = kind == GLASS_ || kind == UPPER || kind == LOWER;

    // The grain that the mold left, or flakes under the varnish. Seen from the side that it is on.
    vec3 way = abs(v_out);
    vec2 flat_ = way.y > way.x && way.y > way.z ? v_own.xz : way.x > way.z ? v_own.zy : v_own.xy;
    float near = rise(0.9, 0.45, px);
    float flake = 0.0;
    if (feel.w > 2.0) {
        // Wood: rings that a saw went through, along the longer side, and pores.
        vec4 slow = textureLod(u_grain, flat_ * vec2(0.0011, 0.006), 0.0), fine = textureLod(u_grain, flat_ * vec2(0.012, 0.21), log2(max(px * 90.0, 1.0)));
        float rings = 0.5 + 0.5 * sin(flat_.y * 1.15 + 26.0 * slow.b + 5.0 * sin(flat_.x * 0.013));
        base *= mix(vec3(0.42, 0.34, 0.27), vec3(1.18, 1.12, 1.02), 0.25 + 0.55 * rings) * (0.72 + 0.56 * fine.b);
        rough += 0.12 * (1.0 - rings);
    } else if (!LITE && feel.w > 0.0 && near > 0.0) {
        vec4 grain = textureLod(u_grain, flat_ / 64.0, log2(max(px * 8.0, 1.0)));
        vec2 bump = (grain.xy * 2.0 - 1.0) * 0.11 * feel.w * near;
        n = normalize(n + vec3(bump, bump.x - bump.y));
        base *= 1.0 + (grain.b - 0.5) * 0.10 * feel.w * near;
    } else if (!LITE && feel.w < 0.0) {
        // Each flake lies a little differently, and only a few throw the light back.
        vec2 q = flat_ * 1.7; vec2 cell = floor(q);
        vec3 luck = fract(sin(vec3(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)), dot(cell, vec2(419.2, 371.9)))) * 43758.5453);
        vec3 m = normalize(n + (luck - 0.5) * 0.55);
        float round_ = rise(0.5, 0.2, length(fract(q) - 0.5));
        flake = round_ * near * (pow(max(dot(reflect(-v, m), LAMP), 0.0), 26.0) + 0.35 * pow(max(dot(reflect(-v, m), SIDE), 0.0), 26.0));
        flake = 0.45 * flake + 0.03 * near * (luck.x - 0.5) * round_;
    }

    // What the lid keeps away from the lower half, and the light of the screen opposite.
    float sun = rise(0.10, 0.55, open_), air = open_;
    vec3 glow = vec3(0.0), beam = vec3(0.0);
    int other = u_which < 0.5 ? 0 : 1;
    vec3 at = u_panes[3 * other], right = u_panes[3 * other + 1], down = u_panes[3 * other + 2];
    vec3 r = reflect(-v, smooth_);
    if (u_which < 0.5 && u_lid[0].z > -1e5) {
        vec3 hit = meet(v_at, LAMP, u_lid[0], u_lid[1], u_lid[2]);
        if (hit.z > 0.2 && max(abs(hit.x), abs(hit.y)) < 1.4) sun *= 1.0 - inside(hit.xy, u_lid[1], u_lid[2], 0.6 + 0.16 * hit.z) * rise(0.2, 1.5, hit.z);
        hit = meet(v_at, smooth_, u_lid[0], u_lid[1], u_lid[2]);
        if (hit.z > 0.0 && max(abs(hit.x), abs(hit.y)) < 1.6) air *= 1.0 - inside(hit.xy, u_lid[1], u_lid[2], 4.0 + 0.8 * hit.z) * 34.0 / (34.0 + hit.z);
    }
    float on = other == 0 ? u_lit.x : u_lit.y;
    float back = 0.0;    // how much of the surroundings the other half hides in the mirror
    bool shiny = !LITE && (feel.y > 0.5 || feel.z > 0.0);
    if (shiny) {
    vec3 face = u_which < 0.5 ? u_lid[0] : u_panes[3];
    vec3 fr = u_which < 0.5 ? u_lid[1] : u_panes[4] * 2.1, fd = u_which < 0.5 ? u_lid[2] : u_panes[5] * 1.5;
    vec3 hit = meet(v_at, r, face, fr, fd);
    if (hit.z > 0.3) back = inside(hit.xy, fr, fd, 1.0 + 0.7 * rough * hit.z);
    }
    if (!LITE && on > 0.0) {
        vec3 to = at - v_at; float far = dot(to, to); vec3 l = to / sqrt(far);
        // As a lamp of this size, in the color that the picture has around the nearest spot.
        vec3 pn = normalize(cross(right, down));
        float size = 4.0 * length(right) * length(down);
        float reach = max(dot(n, l) * 0.8 + 0.2, 0.0) * max(-dot(l, pn), 0.0) * size / (3.1416 * far + size);
        glow = on * reach * picture(other, clamp(vec2(dot(-to, right) / dot(right, right), dot(-to, down) / dot(down, down)) * 0.5, -0.9, 0.9), 7.0) * 4.6;
        vec3 hit = meet(v_at, r, at, right, down);
        if (shiny && hit.z > 0.3 && dot(r, pn) < 0.0) beam = on * inside(hit.xy, right, down, 0.7 + 0.5 * rough * hit.z) * picture(other, hit.xy, 1.0 + rough * min(hit.z, 60.0) * 0.22);
    }

    if (u_lamp.w > 0.0) {
        // The little lamp shines on what is around it.
        vec3 to = u_lamp.xyz - v_at; float far = dot(to, to);
        glow += u_glow * u_lamp.w * air * (0.35 + 0.65 * max(dot(n, to) / sqrt(far + 0.01), 0.0)) * 26.0 / (14.0 + far);
    }

    float facing = clamp(dot(n, v), 0.0, 1.0);
    vec3 light = air * ambient(n) + sun * u_studio[2] * key(n);
    if (u_world_ > 0.0) {
        // The ground throws its own color up, and the sky its own down.
        vec3 w = LITE ? v_sky : textureLod(u_world, vec2(0.5, 0.5 - 0.42 * n.y), 5.0).rgb;
        light = mix(light, light * (0.55 + 0.75 * w * w / max(dot(w * w, vec3(0.33)), 0.05)), 0.28) + 0.10 * air * w * w;
    }
    // Some of it comes from where the player is.
    light += 0.16 * air * u_studio[0] * max(n.z, 0.0);
    // At night there is less of all this, and its color is weaker, so that the screens can glow.
    light = mix(mix(vec3(dot(light, vec3(0.3, 0.5, 0.2))), light, 0.55) * 0.66, light, day);
    light += glow * mix(1.7, 1.0, day);
    vec3 c;
    vec3 d = reflect(-v, n);
    float shut = rise(0.0, 0.5, air);
    vec3 dark = u_hides * 0.25 * air;
    float f5 = pow(1.0 - facing, 5.0);
    if (feel.y > 0.5) {
        c = mix(base, vec3(1.0), 0.6 * f5) * (0.24 * light + 1.2 * (mix(shut * seen(d, rough), dark, back) + beam));
    } else {
        c = base * light;
        // Light that went a little way through plastic comes out in a stronger color.
        float turn = rise(0.55, 0.0, dot(n, LAMP)) * rise(-0.9, -0.1, dot(n, LAMP));
        c += base * base * 0.22 * turn * air;
        if (!LITE) c += base * flake * u_studio[2] * mix(1.8, 5.0, day) * sun;
        if (feel.z <= 0.0) {
            // Bare plastic shows the window and the page, but quite out of focus.
            float f = (0.04 + 0.5 * f5) * (1.0 - 0.7 * rough);
            float window = max(dot(d, LAMP), 0.0);
            window *= window; window *= window; window *= window;
            vec3 page = mix(u_studio[1] * 0.5, u_studio[0] * 0.8, 0.5 - 0.5 * d.y);
            c = c * (1.0 - f) + f * shut * (page + 3.0 * u_studio[2] * window);
        }
    }
    if (feel.z > 0.0) {
        // Varnish and glass are quite smooth, whatever is under them.
        float bare = glass ? 0.36 : 1.0;
        float f = feel.z * bare * (0.05 + 0.75 * pow(1.0 - clamp(dot(smooth_, v), 0.0, 1.0), 4.2));
        c = c * (1.0 - f) + f * (mix(shut * seen(r, 0.03 + bent), dark, back) + beam);
    }
    if (kind == UPPER || kind == LOWER) {
        int own = kind - UPPER;
        vec3 a = u_panes[3 * own], x = u_panes[3 * own + 1], y = u_panes[3 * own + 2];
        // It lies a little under the glass.
        vec3 p = v_at - a - (v - dot(v, smooth_) * smooth_) * 1.2;
        vec2 q = vec2(dot(p, x) / dot(x, x), dot(p, y) / dot(y, y));
        float lit = own == 0 ? u_lit.x : u_lit.y;
        if (lit > 0.0) {
            vec2 half_ = vec2(length(x), length(y));
            float lod = 0.0;
            vec2 grow = q * (1.0 + 0.05 * (1.0 - lit) * (1.0 - lit));
            vec2 step_ = abs(u_uv[own].zw - u_uv[own].xy) * vec2(textureSize(u_page, 0)) * 0.5;
            lod = log2(max(max(length(dFdx(q) * step_), length(dFdy(q) * step_)), 1.0)) - 0.35;
            vec3 image = picture(own, grow, max(lod, 0.0));
            if (own == 1 && u_lit.w > 0.5 && u_lit.w < 1.5) {
                // Below, the picture whole and small, on its own colors out of focus.
                vec2 card = vec2(half_.y * 0.74 * (textureSize(u_page, 0).x > 0 ? float(textureSize(u_page, 0).x) / float(textureSize(u_page, 0).y) : 1.0), half_.y * 0.74);
                card *= min(1.0, half_.x * 0.86 / card.x);
                vec2 e = q * half_; float edge = box(e, card, 3.0), soft = max(px * 0.6, 0.05);
                image = 0.5 * picture(own, q, 7.2);
                image *= 1.0 - 0.5 * exp(-max(box(e - vec2(0.0, 1.6), card, 3.0), 0.0) * 0.35);
                vec2 m = 0.5 + 0.5 * e / card; vec3 whole = textureLod(u_page, m, max(log2(max(length(dFdx(m) * vec2(textureSize(u_page, 0))), 1.0)) - 0.35, 0.0)).rgb;
                image = mix(whole * whole, image, rise(-soft, soft, edge));
            }
            // It wakes up from the middle, bright first.
            float wake = rise(0.0, 0.5, lit), calm = rise(0.25, 0.9, lit);
            float spread = wake * rise(-0.7, 0.3, wake * 1.7 - length(q * vec2(0.8, 0.6)));
            vec3 first = mix(vec3(0.55, 0.86, 1.0), vec3(1.0), 0.45);
            float round_ = box(q * half_, half_, 3.5);
            c += mix(0.75 * first, image * 1.12, calm) * spread * rise(0.3, -0.5, round_);
        }
    }
    if (kind == LAMP_) c = mix(c, u_glow * 1.15 + 0.03 + 0.22 * pow(facing, 5.0), u_lit.z * 0.92);
    c = film(max(c, 0.0));
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4(c + noise / 255.0, 1.0);
}
