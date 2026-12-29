#version 300 es
precision highp float;
precision highp int;
in vec4 v_own;
in vec3 v_normal;
in vec3 v_out;
in vec3 v_eye;
flat in vec4 v_color;
flat in vec4 v_look;       // which part, how far open, whether it is small, and what its front is like
flat in vec4 v_games[3];   // the middle and half of the size of each game, below zero for a disc
flat in vec4 v_turns;      // how they are turned, and how much of the middle one is there
flat in vec3 v_lamp;
flat in mat3 v_turned;
uniform sampler2D u_grain;
uniform sampler2D u_world;
uniform float u_world_;
out vec4 color;
LIGHT
const int LINE = 1, LINER = 2, STEEL = 3, DARK = 4;
// What it sees in a direction: the page or the wallpaper, and the lights of the studio.
vec3 seen(vec3 d, float rough) {
    vec3 c = around(d, rough);
    if (u_world_ > 0.0) {
        vec3 w = textureLod(u_world, vec2(0.5 + 0.40 * d.x, 0.5 - 0.46 * d.y), 0.6 + 4.6 * rough).rgb;
        float up = 0.5 - 0.5 * d.y;
        vec3 plain = mix(u_studio[1] * 0.42, u_studio[0] * 0.62, smoothstep(0.2, 0.85, up));
        c = max(c - plain, 0.0) + 1.05 * w * w + 0.10 * plain;
    }
    // A long soft light above, which slides along its round edges.
    const vec3 ROOF = vec3(-0.12, -0.955, 0.271), ROOF_Y = vec3(0.0, 0.273, 0.962);
    float over = dot(d, ROOF);
    if (over > 0.1) {
        vec2 p = vec2(d.x + 0.12, dot(d, ROOF_Y)) / over;
        c += u_studio[2] * (2.6 / (1.0 + 3.0 * rough)) * pane(p, vec2(0.66, 0.15), 0.04 + 0.8 * rough);
    }
    return c;
}
// What is molded into the front of some folders. All of it fades where it would be too fine to see.
const int FLUTES = 1, QUILT = 2, GRILLE = 3, TILES = 4, CANVAS = 5, SLATS = 6;
float round_box(vec2 p, vec2 half_, float r) {
    vec2 q = abs(p) - half_ + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
// Which way it leans, how much light gets in, and how much of it is thread.
vec4 molded(int kind, vec2 p, float px) {
    vec2 lean = vec2(0.0); float lit_ = 1.0, thread = 0.0;
    // Two fields beside the sign.
    vec2 side = vec2(abs(p.x) - 86.0, p.y - 3.5);
    if (kind == FLUTES || kind == SLATS) {
        // Round bars, each with a gap around it.
        bool up = kind == FLUTES;
        vec2 q = up ? side : side.yx, half_ = up ? vec2(37.0, 33.5) : vec2(33.5, 37.0);
        float step_ = 2.0 * half_.x / (up ? 6.0 : 5.0);
        q.x = (fract(q.x / step_ + (up ? 0.0 : 0.5)) - 0.5) * step_;
        vec2 bar = vec2(0.5 * step_ - 0.9, half_.y);
        float d = round_box(q, bar, bar.x), soft = max(0.45, 0.8 * px);
        float in_ = smoothstep(half_.x + 0.6, half_.x - 0.6, abs(up ? side.x : side.y));
        float fine = in_ * smoothstep(0.24, 0.10, px / step_);
        vec2 to = q - vec2(0.0, clamp(q.y, bar.x - bar.y, bar.y - bar.x));
        float t = clamp(length(to) / bar.x, 0.0, 1.0);
        vec2 g = to / max(length(to), 0.01) * 1.05 * t * t * t * smoothstep(soft, -soft, d);
        lean = (up ? g : g.yx) * fine;
        lit_ = 1.0 - fine * (0.55 * smoothstep(-soft, soft, d) * smoothstep(5.0, 0.0, d) + 0.18 * smoothstep(0.75, 1.0, t) * step(d, 0.0));
    } else if (kind == GRILLE) {
        const float STEP = 7.4;
        vec2 q = side / vec2(STEP, STEP * 0.866); float row = floor(q.y + 0.5);
        q.x += 0.5 * mod(row, 2.0); q = (fract(q + 0.5) - 0.5) * vec2(STEP, STEP * 0.866);
        float in_ = smoothstep(0.5, -0.5, round_box(side, vec2(35.0, 32.0), 9.0));
        float r = length(q), fine = in_ * smoothstep(0.34, 0.16, px / STEP), soft = max(0.35, 0.8 * px);
        float hole = smoothstep(2.35 + soft, 2.35 - soft, r);
        lean = -q / max(r, 0.01) * 0.75 * smoothstep(3.4, 2.6, r) * (1.0 - hole) * fine;
        lit_ = mix(1.0 - 0.36 * in_, 1.0 - 0.94 * hole, fine);
        lit_ += 0.10 * hole * fine * smoothstep(0.4, 2.2, q.y);
    } else if (kind == TILES) {
        const float STEP = 23.4;
        vec2 q = side; q = (fract(q / STEP + 0.5) - 0.5) * STEP;
        float in_ = step(max(abs(side.x), abs(side.y)), 1.5 * STEP), fine = in_ * smoothstep(0.22, 0.08, px / STEP);
        float d = round_box(q, vec2(8.6), 3.6), soft = max(0.4, px);
        vec2 g = vec2(round_box(q + vec2(0.4, 0.0), vec2(8.6), 3.6) - d, round_box(q + vec2(0.0, 0.4), vec2(8.6), 3.6) - d) / 0.4;
        lean = g * 0.95 * smoothstep(-2.6, -0.9, d) * smoothstep(0.9, 0.0, d) * fine;
        lit_ = 1.0 - fine * 0.42 * smoothstep(-0.2, 0.6, d) * smoothstep(4.6, 0.2, d);
    } else if (kind == QUILT) {
        // Soft, sewn crosswise.
        float in_ = smoothstep(2.0, -11.0, round_box(p - vec2(0.0, 5.0), vec2(131.0, 40.0), 16.0));
        in_ *= smoothstep(33.0, 46.0, length(p * vec2(0.92, 1.0)));
        const float STEP = 17.0;
        vec2 q = vec2(p.x + p.y * 1.15, p.x - p.y * 1.15) / (2.0 * STEP), t = fract(q) - 0.5;
        float fine = in_ * smoothstep(0.25, 0.1, px / STEP);
        vec2 s = 1.35 * t * abs(t) * 2.0;
        float seam = 0.5 - max(abs(t.x), abs(t.y));
        lean = vec2(s.x + s.y, 1.15 * (s.x - s.y)) * fine * smoothstep(-0.02, 0.07, seam);
        lit_ = 1.0 - 0.5 * fine * smoothstep(0.10, 0.0, seam);
    } else if (kind == CANVAS) {
        float d = round_box(p - vec2(0.0, 5.0), vec2(127.0, 36.0), 13.0), fine = smoothstep(0.9, 0.35, px);
        vec2 w = p * 2.1;
        float weave = sin(w.x) * sin(w.y);
        lean = 0.22 * vec2(cos(w.x) * sin(w.y), sin(w.x) * cos(w.y)) * fine;
        lit_ = 1.0 + 0.10 * weave * fine;
        // A seam of thick thread along its edge.
        vec2 along = abs(p - vec2(0.0, 5.0)) - vec2(114.0, 23.0);
        float at = along.x > 0.0 && along.y > 0.0 ? 13.0 * atan(along.y, along.x) : along.x > along.y ? p.y : p.x;
        float stitch = smoothstep(0.36, 0.30, abs(fract(at / 7.0) - 0.5)), wide = max(0.4, 0.9 * px);
        thread = stitch * smoothstep(1.25 + wide, 1.25 - wide, abs(d)) * smoothstep(2.6, 1.0, px) * step(16.0, -min(p.y, 0.0) + abs(p.x) * 0.24 + (p.y > 0.0 ? 99.0 : 0.0));
        lit_ *= 1.0 - 0.30 * smoothstep(3.4, 1.2, abs(d)) * (1.0 - thread);
    }
    return vec4(lean, lit_, thread);
}
void main() {
    vec3 smooth_ = normalize(v_normal), n = smooth_, v = normalize(v_eye);
    bool tray = v_look.x < 0.5, small = v_look.z > 0.5;
    float open_ = v_look.y, air = v_own.w;
    int made = int(v_lamp.z + 0.5);
    float px = max(length(fwidth(v_own.xyz)), 0.001);
    int kind = int(v_look.w + 0.5); vec4 mold = vec4(0.0, 0.0, 1.0, 0.0);
    if (kind > 0 && !tray && made == 0 && v_own.z > -4.0) {
        mold = molded(kind, v_own.xy, px);
        float front = smoothstep(0.5, 0.9, v_out.z);
        mold = mix(vec4(0.0, 0.0, 1.0, 0.0), mold, front);
        n = smooth_ = normalize(v_turned * (normalize(v_out) + vec3(mold.xy, 0.0)));
    }
    float bent = min(1.1 * length(fwidth(smooth_)), 0.7);
    vec3 tint = v_color.rgb * v_color.rgb, base = tint;
    float sun = smoothstep(0.10, 0.55, air);

    if (tray && v_own.z > -32.0) {
        // The front keeps light from what is behind it, and less so the further it is open.
        float down = v_own.y + 14.0 - 60.0 * open_;
        float hid = smoothstep(-26.0, 62.0, down) * (1.0 - 0.75 * open_);
        air *= 1.0 - 0.72 * hid; sun *= 1.0 - 0.85 * hid;
        if (v_out.z > 0.6) {
            // The games throw their shade on it.
            float shade = 0.0;
            for (int i = 0; i < 3; i++) {
                vec4 g = v_games[i];
                if (g.w == 0.0) continue;
                float far = 13.0 + 11.0 * float(i);
                vec2 p = v_own.xy - g.xy - v_lamp.xy * far, q = v_own.xy - g.xy - v_lamp.xy * far * 0.25;
                float a = v_turns[i], c = cos(a), s = sin(a);
                p = mat2(c, -s, s, c) * p; q = mat2(c, -s, s, c) * q;
                float d = g.z < 0.0 ? length(p) - g.w : box(p, g.zw, 7.0);
                float e = g.z < 0.0 ? length(q) - g.w : box(q, g.zw, 7.0);
                float there = i == 2 ? v_turns.w : 1.0;
                shade = max(shade, there * (0.62 * smoothstep(0.75 * far, -0.55 * far, d) + 0.38 * smoothstep(9.0, -7.0, e)));
            }
            sun *= 1.0 - 0.92 * shade; air *= 1.0 - 0.42 * shade;
        }
    }
    float rough = 0.30, coat = 0.85, metal = 0.0;
    vec3 way = abs(v_out);
    vec2 flat_ = way.y > way.x && way.y > way.z ? v_own.xz : way.x > way.z ? v_own.zy : v_own.xy;
    float near = small ? 0.0 : smoothstep(0.9, 0.45, px);
    if (made == LINE) { base = mix(vec3(0.86, 0.80, 0.72), tint, 0.16); rough = 0.16; coat = 0.0; metal = 1.0; }
    else if (made == LINER) {
        // Woven, and as soft as it looks.
        base = mix(tint, vec3(dot(tint, vec3(0.3, 0.5, 0.2))), 0.18) * 0.34 + 0.012; rough = 0.95; coat = 0.0;
        if (near > 0.0) {
            vec2 t = flat_ * 1.9;
            float weave = sin(t.x + t.y) * sin(t.x - t.y);
            base *= 1.0 + 0.16 * weave * near;
            vec2 bump = textureLod(u_grain, flat_ / 30.0, log2(max(px * 17.0, 1.0))).xy * 2.0 - 1.0;
            n = normalize(n + 0.20 * near * vec3(bump, 0.0));
        }
    }
    else if (made == STEEL) { base = vec3(0.60, 0.62, 0.65); rough = 0.2; coat = 0.0; metal = 1.0; }
    else if (made == DARK) { base = vec3(0.012); rough = 0.6; coat = 0.0; }
    else if (near > 0.0) {
        // The grain that the mold left under the varnish.
        vec4 grain = textureLod(u_grain, flat_ / 64.0, log2(max(px * 8.0, 1.0)));
        vec2 bump = (grain.xy * 2.0 - 1.0) * 0.05 * near;
        n = normalize(n + vec3(bump, bump.x - bump.y));
        base *= 1.0 + (grain.b - 0.5) * 0.08 * near;
    }
    if (kind > 0) {
        base = mix(base * mold.z, vec3(0.82, 0.79, 0.72), mold.w); air *= mix(1.0, mold.z, 0.5);
        if (!tray && made == 0 && kind == CANVAS) { coat = 0.16; rough = 0.8; }
        coat *= min(mold.z, 1.0) * (1.0 - 0.8 * mold.w);
    }
    rough = min(rough + 0.6 * bent, 1.0);
    float facing = clamp(dot(n, v), 0.0, 1.0), f5 = pow(1.0 - facing, 5.0);
    vec3 light = air * ambient(n) + sun * u_studio[2] * key(n);
    if (u_world_ > 0.0) {
        // The ground throws its own color up, and the sky its own down.
        vec3 w = textureLod(u_world, vec2(0.5, 0.5 - 0.42 * n.y), 5.0).rgb;
        light = mix(light, light * (0.55 + 0.75 * w * w / max(dot(w * w, vec3(0.33)), 0.05)), 0.28) + 0.08 * air * w * w;
    }
    light += 0.10 * air * u_studio[0] * max(n.z, 0.0);
    // The wallpaper is bright: the color stays the one that Home shows.
    if (u_world_ > 0.0 && metal == 0.0) { light *= 0.80; base = max(mix(vec3(dot(base, vec3(0.3, 0.5, 0.2))), base, 1.14), 0.0); }
    vec3 c, d = reflect(-v, n);
    float shut = smoothstep(0.0, 0.5, air);
    if (metal > 0.0) {
        c = mix(base, vec3(1.0), 0.6 * f5) * (0.26 * light + 1.05 * shut * seen(d, rough));
    } else {
        c = base * light;
        // Light that went a little way through plastic comes out in a stronger color.
        float turn = smoothstep(0.55, 0.0, dot(n, LAMP)) * smoothstep(-0.9, -0.1, dot(n, LAMP));
        c += base * base * 0.22 * turn * air;
        if (made == LINER) c += 0.10 * base * (1.0 - facing) * (1.0 - facing) * light;
    }
    if (coat > 0.0) {
        // Varnish is quite smooth, whatever is under it.
        float f = coat * (1.0 - 0.7 * smoothstep(0.12, 0.5, bent)) * (0.075 + 0.75 * pow(1.0 - clamp(dot(smooth_, v), 0.0, 1.0), 4.2));
        vec3 r = reflect(-v, smooth_);
        c = c * (1.0 - f) + f * shut * seen(r, 0.05 + bent);
        // And the plastic under it shows the window, but out of focus.
        float window = max(dot(d, LAMP), 0.0); window *= window; window *= window; window *= window;
        c += (0.10 * window * window + 0.05 * window) * sun * u_studio[2];
    }
    c = film(max(c, 0.0));
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4((c + noise / 255.0) * v_color.a, v_color.a);
}
