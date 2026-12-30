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
// What the front of a folder shows around its sign. All of it fades where it would be too fine to see.
const int TOYS = 1, HEARTS = 2, TUNES = 3, APPS = 4, CLOTH = 5, WAVES = 6, ARROWS = 7, PARTY = 8, NIGHT = 9, DOTS = 10;
float round_box(vec2 p, vec2 half_, float r) {
    vec2 q = abs(p) - half_ + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
float heart(vec2 p, float size) {
    p = vec2(abs(p.x), 0.56 * size - p.y) / size;
    if (p.x + p.y > 1.0) return size * (length(p - vec2(0.25, 0.75)) - 0.3536);
    vec2 a = p - vec2(0.0, 1.0), b = p - 0.5 * max(p.x + p.y, 0.0);
    return size * sqrt(min(dot(a, a), dot(b, b))) * sign(p.x - p.y);
}
float star(vec2 p, float r) {
    const vec2 A = vec2(0.80902, -0.58779), B = vec2(-0.80902, -0.58779);
    p.x = abs(p.x); p.y = -p.y;
    p -= 2.0 * max(dot(A, p), 0.0) * A; p -= 2.0 * max(dot(B, p), 0.0) * B;
    p.x = abs(p.x); p.y -= r;
    vec2 side = 0.5 * vec2(0.58779, 0.80902) - vec2(0.0, 1.0);
    float h = clamp(dot(p, side) / dot(side, side), 0.0, r);
    return length(p - side * h) * sign(p.y * side.x - p.x * side.y);
}
float line(vec2 p, vec2 a, vec2 b) {
    vec2 q = b - a; p -= a;
    return length(p - q * clamp(dot(p, q) / dot(q, q), 0.0, 1.0));
}
// One of the three small pictures of a pattern.
float charm(int kind, float which, vec2 q) {
    if (kind == TOYS)
        return which == 0.0 ? min(round_box(q, vec2(7.4, 2.7), 1.7), round_box(q, vec2(2.7, 7.4), 1.7))
            : which == 1.0 ? abs(length(q) - 5.0) - 2.1 : round_box(q, vec2(7.6, 3.4), 3.4);
    if (kind == HEARTS) return which == 0.0 ? heart(q, 14.5) - 1.0 : which == 1.0 ? heart(q, 8.0) - 1.2 : length(q) - 2.9;
    if (kind == TUNES) {
        if (which == 0.0) {
            // A note.
            float head = min(length(q - vec2(-4.6, 5.4)) - 3.1, length(q - vec2(4.4, 4.0)) - 3.1);
            return min(head, min(line(q, vec2(-2.6, 5.0), vec2(-2.6, -5.4)), min(line(q, vec2(6.4, 3.6), vec2(6.4, -6.8)), line(q, vec2(-2.6, -5.4), vec2(6.4, -6.8)))) - 1.4);
        }
        if (which == 1.0) return max(-3.4 - q.x, dot(vec2(q.x, abs(q.y)), vec2(0.5, 0.866)) - 2.4) - 2.2;
        return min(round_box(q, vec2(1.9, 7.0), 1.9), min(round_box(q - vec2(-6.0, 2.4), vec2(1.9, 4.6), 1.9), round_box(q - vec2(6.0, 1.2), vec2(1.9, 5.8), 1.9)));
    }
    if (kind == APPS)
        return which == 0.0 ? round_box(q, vec2(6.4), 2.8) : which == 1.0 ? abs(round_box(q, vec2(5.4), 2.4)) - 1.6 : length(q) - 5.4;
    if (kind == ARROWS) return which == 2.0 ? length(q) - 3.0 : line(vec2(q.x, abs(q.y)), vec2(3.2, 0.0), vec2(-2.6, 5.6)) - 2.3;
    if (kind == PARTY) return which == 0.0 ? star(q, 7.6) - 1.8 : which == 1.0 ? round_box(q, vec2(6.6, 2.7), 2.7) : length(q) - 3.4;
    if (kind == NIGHT)
        return which == 0.0 ? max(length(q) - 7.2, 5.7 - length(q - vec2(3.9, -2.4))) - 0.5
            : which == 1.0 ? star(q, 4.4) - 1.3 : min(min(length(q - vec2(-1.4, -1.4)) - 4.4, length(q - vec2(4.4, 0.9)) - 3.1), round_box(q - vec2(-0.4, 1.8), vec2(8.0, 2.6), 2.6));
    return length(q) - 4.4;
}
// Which way it leans, how much lighter it is, and how much of it is thread.
vec4 front_of(int kind, vec2 p, float px) {
    float soft = max(0.5, 0.9 * px);
    if (kind == CLOTH) {
        // Checked cloth with a seam of thick thread along its edge.
        float fine = smoothstep(0.9, 0.35, px), near = smoothstep(3.6, 1.6, px);
        vec2 w = p * 2.1, c = abs(fract(vec2(p.x, p.y - 4.0) / 26.0) - 0.5) * 26.0 - 6.5;
        vec2 lean = 0.16 * vec2(cos(w.x) * sin(w.y), sin(w.x) * cos(w.y)) * fine;
        vec2 band = smoothstep(vec2(soft), vec2(-soft), c);
        float light = near * 0.42 * (band.x + band.y) + 0.12 * sin(w.x) * sin(w.y) * fine;
        float d = round_box(p - vec2(0.0, 5.0), vec2(124.0, 37.0), 24.0);
        vec2 along = abs(p - vec2(0.0, 5.0)) - vec2(100.0, 13.0);
        float at = along.x > 0.0 && along.y > 0.0 ? 24.0 * atan(along.y, along.x) : along.x > along.y ? p.y : p.x;
        float stitch = smoothstep(0.36, 0.30, abs(fract(at / 9.4) - 0.5)), wide = max(0.4, 0.9 * px);
        float thread = stitch * smoothstep(1.7 + wide, 1.7 - wide, abs(d)) * smoothstep(2.6, 1.0, px);
        // It stops below the notch for the thumb.
        float cut = smoothstep(0.0, 1.0, max(p.y, abs(p.x) - 63.0)); thread *= cut;
        light -= 0.5 * smoothstep(4.6, 1.5, abs(d)) * (1.0 - thread) * cut * near;
        return vec4(lean, light, thread);
    }
    if (kind == WAVES) {
        const float STEP = 19.0;
        float d = abs(fract((p.y - 3.0 + 4.6 * sin(p.x * 0.105)) / STEP) - 0.5) * STEP - 4.4;
        float in_ = smoothstep(4.0, -14.0, round_box(p - vec2(0.0, 5.0), vec2(131.0, 41.0), 24.0)) * smoothstep(36.0, 54.0, length(p * vec2(0.9, 1.0)));
        return vec4(0.0, 0.0, in_ * smoothstep(soft, -soft, d) * smoothstep(3.4, 1.5, px), 0.0);
    }
    // Small pictures in a loose pattern.
    float step_ = kind == DOTS ? 20.0 : 27.0;
    vec2 q = vec2(p.x, p.y - 4.0) / step_; float row = floor(q.y + 0.5);
    q.x += 0.5 * mod(row, 2.0); vec2 cell = vec2(floor(q.x + 0.5), row);
    q = (q - cell) * step_;
    float which = mod(cell.x + 2.0 * row + 9.0, 3.0), turn = kind == ARROWS ? 0.0 : kind == TOYS ? (which == 2.0 ? -0.7 : 0.26) : 0.24 * sin(5.0 * cell.x + 3.0 * row);
    if (kind == PARTY && which == 1.0) turn = 2.3 * cell.x + 0.6;
    q = mat2(cos(turn), -sin(turn), sin(turn), cos(turn)) * q;
    vec2 at = vec2(cell.x - 0.5 * mod(row, 2.0), row) * step_ + vec2(0.0, 4.0);
    float in_ = step(round_box(at - vec2(0.0, 3.0), vec2(122.0, 34.0), 20.0), 0.0) * step(41.0, length(at * vec2(0.9, 1.0)));
    float light = in_ * smoothstep(soft, -soft, charm(kind, which, q)) * smoothstep(3.4, 1.5, px);
    return vec4(0.0, 0.0, kind == DOTS ? 0.62 * light : light, 0.0);
}
void main() {
    vec3 smooth_ = normalize(v_normal), n = smooth_, v = normalize(v_eye);
    bool tray = v_look.x < 0.5, small = v_look.z > 0.5;
    float open_ = v_look.y, air = v_own.w;
    int made = int(v_lamp.z + 0.5);
    float px = max(length(fwidth(v_own.xyz)), 0.001);
    int kind = int(v_look.w + 0.5); vec4 mold = vec4(0.0);
    if (kind > 0 && !tray && made == 0 && v_own.z > -4.0) {
        mold = front_of(kind, v_own.xy, px) * smoothstep(0.5, 0.9, v_out.z);
        if (kind == CLOTH) n = normalize(v_turned * (normalize(v_out) + vec3(mold.xy, 0.0)));
    }
    float bent = min(1.1 * length(fwidth(smooth_)), 0.7);
    vec3 tint = v_color.rgb * v_color.rgb, base = tint;
    air = mix(air, 1.0, 0.22);
    float sun = smoothstep(0.10, 0.62, air);

    if (tray && v_own.z > -32.0) {
        // The front keeps light from what is behind it, and less so the further it is open.
        float down = v_own.y + 14.0 - 60.0 * open_;
        float hid = smoothstep(-26.0, 62.0, down) * (1.0 - 0.75 * open_);
        air *= 1.0 - 0.48 * hid; sun *= 1.0 - 0.70 * hid;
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
            sun *= 1.0 - 0.70 * shade; air *= 1.0 - 0.26 * shade;
        }
    }
    float rough = 0.45, coat = 0.70, metal = 0.0;
    vec3 way = abs(v_out);
    vec2 flat_ = way.y > way.x && way.y > way.z ? v_own.xz : way.x > way.z ? v_own.zy : v_own.xy;
    float near = small ? 0.0 : smoothstep(0.9, 0.45, px);
    if (made == LINE) { base = mix(vec3(1.02, 1.04, 1.06), tint, 0.05); }
    else if (made == LINER) {
        // Woven, and as soft as it looks.
        base = mix(tint, vec3(1.0), 0.24) * 0.95; rough = 0.95; coat = 0.0;
        if (near > 0.0) {
            vec2 t = flat_ * 1.9;
            float weave = sin(t.x + t.y) * sin(t.x - t.y);
            base *= 1.0 + 0.07 * weave * near;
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
        base *= 1.0 + (grain.b - 0.5) * 0.06 * near;
    }
    // Its color is lighter toward the light, as if some went through.
    if (made == 0) base *= tray ? 1.0 : mix(1.20, 0.98, smoothstep(-58.0, 58.0, v_own.y));
    base = mix(base * (1.0 + 0.35 * min(mold.z, 0.0)), vec3(1.0), 0.19 * max(mold.z, 0.0));
    if (kind == CLOTH && !tray && made == 0) {
        base = mix(base, vec3(0.96, 0.95, 0.92), mold.w); coat = 0.25 * (1.0 - mold.w); rough = 0.8;
    }
    rough = min(rough + 0.6 * bent, 1.0);
    float facing = clamp(dot(n, v), 0.0, 1.0), f5 = pow(1.0 - facing, 5.0);
    vec3 light = air * ambient(n) + sun * u_studio[2] * key(n);
    if (u_world_ > 0.0) {
        // The ground throws its own color up, and the sky its own down.
        vec3 w = textureLod(u_world, vec2(0.5, 0.5 - 0.42 * n.y), 5.0).rgb;
        light = mix(light, light * (0.55 + 0.75 * w * w / max(dot(w * w, vec3(0.33)), 0.05)), 0.17) + 0.07 * air * w * w;
    }
    light += 0.10 * air * u_studio[0] * max(n.z, 0.0);
    // The wallpaper is bright: the color stays the one that Home shows.
    if (u_world_ > 0.0 && metal == 0.0 && made != LINE) { light *= 0.80; base = max(mix(vec3(dot(base, vec3(0.3, 0.5, 0.2))), base, 1.14), 0.0); }
    vec3 c, d = reflect(-v, n);
    float shut = smoothstep(0.0, 0.5, air);
    if (metal > 0.0) {
        c = mix(base, vec3(1.0), 0.6 * f5) * (0.26 * light + 1.05 * shut * seen(d, rough));
    } else {
        c = base * light;
        // Light that went a little way through plastic comes out in a stronger color.
        float turn = smoothstep(0.55, 0.0, dot(n, LAMP)) * smoothstep(-0.9, -0.1, dot(n, LAMP));
        c += base * base * 0.22 * turn * air;
        // Its edges glow, because they are thin there.
        if (made == 0) c += 0.30 * mix(base, vec3(1.0), 0.35) * pow(1.0 - facing, 2.6) * light;
        if (made == LINER) c += 0.10 * base * (1.0 - facing) * (1.0 - facing) * light;
    }
    if (coat > 0.0) {
        // Varnish is quite smooth, whatever is under it.
        float f = coat * (1.0 - 0.7 * smoothstep(0.12, 0.5, bent)) * (0.075 + 0.75 * pow(1.0 - clamp(dot(smooth_, v), 0.0, 1.0), 4.2));
        vec3 r = reflect(-v, smooth_);
        c = c * (1.0 - f) + f * shut * seen(r, 0.40 + bent);
        // And the plastic under it shows the window, but out of focus.
        float window = max(dot(d, LAMP), 0.0); window *= window; window *= window; window *= window;
        c += (0.10 * window * window + 0.05 * window) * sun * u_studio[2];
        // A sheen over its upper half, as on a sweet.
        if (made == 0 && !tray) {
            float over = v_own.y + 8.0 + 0.0011 * v_own.x * v_own.x;
            c += 0.055 * smoothstep(7.0, -7.0, over) * smoothstep(0.75, 0.98, v_out.z) * air * u_studio[0];
        }
    }
    c = film(max(c, 0.0));
    float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    color = vec4((c + noise / 255.0) * v_color.a, v_color.a);
}
