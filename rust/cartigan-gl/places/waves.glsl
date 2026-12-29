//# AIR
vec3 air(float y) { return by(vec3(0.894, 0.965, 0.973), vec3(0.075, 0.227, 0.369), vec3(0.008, 0.063, 0.086)); }
//# SKY
const vec3 SUN = vec3(0.262, 0.250, 0.932);
float lamp() { return by(0.82, 0.27, 0.18); }
vec3 top() { return by(vec3(0.525, 0.827, 0.925), vec3(0.031, 0.071, 0.188), vec3(0.0)); }
vec3 low() { return air(0.0); }
vec3 bright() { return by(vec3(0.612, 0.910, 0.894), vec3(0.090, 0.435, 0.525), vec3(0.047, 0.376, 0.400)); }
vec3 light() { return by(vec3(1.0), vec3(0.749, 0.941, 1.0), vec3(0.624, 0.910, 0.933)); }
// The sky was drawn once into a small picture: around from -0.78 to 0.78, and up to 0.8, finer near the water.
vec3 sky(vec3 ray) { return texture(u_day, vec2(atan(ray.x, ray.z) / 1.56 + 0.5, sqrt(asin(clamp(ray.y, 0.0, 0.7)) / 0.8))).rgb * 2.0; }
//# DOME
vec3 dome(vec2 at) {
    float x = (at.x - 0.5) * 1.56, up = 0.8 * at.y * at.y, around = x / TAU; vec3 ray = vec3(sin(x) * cos(up), sin(up), cos(x) * cos(up)), c = mix(low(), top(), rise(0.0, 0.42, up));
    if (u_mood.x > 0.0) {
        // Clouds from Blender: how bright, and how much they cover.
        vec2 to = vec2(around * 2.0 + 0.10 + go(3.0), 1.0 - clamp(up * 2.0 + 0.03, 0.0, 0.97)); vec4 cloud = 0.80 * texture(u_sky, to, -1.0) + 0.20 * texture(u_sky, vec2(around * 2.0 + 0.27 - go(3.0), to.y), 1.5);
        c = mix(c, mix(vec3(0.812, 0.925, 0.953), light(), rise(0.40, 0.92, cloud.r)), rise(0.05, 0.75, cloud.g) * 0.78 * u_mood.x * rise(0.0, 0.12, up));
    }
    float night = by(0.0, 0.60, 0.60);
    if (night > 0.0) {
        // At night a curtain of light hangs over the water. It folds and drifts, and its rays wander.
        for (int i = 0; i < 2; i++) {
            float n = float(i), u = around * (1.0 + 0.4 * n) + 0.31 * n; float fold = texture(u_sea, vec2(u * 3.0 + go(12.0), 0.21 + 0.4 * n + go(7.0)), 2.0).z - 0.5;
            float ray_ = texture(u_sea, vec2(u * 13.0 + 0.9 * fold - go(12.0), 0.63 - 0.3 * n + go(14.0)), 1.5).z, over = up - (0.050 + 0.055 * n + 0.20 * fold + 0.5 * around * (0.5 - n));
            float glow = rise(-0.07, 0.05, over) * exp(-max(over, 0.0) * (6.5 - 2.0 * n)) * (0.10 + 1.55 * ray_ * ray_ * ray_);
            c += mix(bright() * 1.15, mix(light(), vec3(0.541, 0.424, 0.941), 0.75), rise(0.02, 0.24, over)) * glow * night * (1.0 - 0.35 * n);
        }
    }
    float sun = max(dot(ray, SUN), 0.0);
    // The last light of the day stays over the water, most of it where the sun went down.
    if (night > 0.0) { float last = exp(-up * 9.0); c += mix(bright(), light(), 0.55 * last * last) * last * (0.30 + 0.70 * sun * sun * sun * sun) * by(0.0, 0.50, 0.17); }
    return c + light() * lamp() * (0.10 * pow(sun, 40.0) + 0.06 * pow(sun, 6.0));
}
//# PLACE
vec4 quiet() { return vec4(by(vec3(0.80, 0.96, 0.97), vec3(0.04, 0.10, 0.25), vec3(0.0)), by(0.20, 0.18, 0.0)); }
vec3 place(vec2 p) {
    vec2 at = vec2(p.x, p.y - u_view.y); vec3 eye = normalize(vec3(at.x, at.y - LINE, LONG)), c, far_ = low(), near_ = by(vec3(0.204, 0.682, 0.761), vec3(0.027, 0.090, 0.227), vec3(0.0));
    if (at.y > LINE + 0.0016 + u_view.w) return sky(eye);
    float t = max(LINE - at.y, 0.0012), far = LONG / t; vec2 on = vec2(at.x / t, far);
    // Two wide swells and one fine one, each on its own way.
    vec3 a = texture(u_sea, on * 0.026 + vec2(go(9.0), go(16.0))).xyz * 2.0 - 1.0, b = texture(u_sea, on.yx * 0.052 + vec2(go(-14.0), go(11.0))).xyz * 2.0 - 1.0, d = texture(u_sea, on * 0.115 + vec2(go(-30.0), go(39.0))).xyz * 2.0 - 1.0;
    float calm = 1.0 / (1.0 + 0.07 * far), calm2 = calm * calm; vec2 lean = (a.xy * 0.19 + b.yx * 0.085) * calm + d.xy * 0.050 * calm2 * calm2;
    vec3 n = normalize(vec3(-lean.x, 1.0, -lean.y)); float f = 1.0 - max(dot(-eye, n), 0.0), f2 = f * f, mirror = 0.03 + 0.90 * f2 * f2 * f;
    vec3 ray = reflect(eye, n); ray.y = abs(ray.y) + 0.004; vec3 seen = u_view.y > 0.5 ? mix(top(), low(), 0.5) : sky(ray);
    // Light goes into the water and comes back where it stands high and thin.
    float lit = rise(-0.9, 1.0, a.z * 0.6 + b.z * 0.4 + 2.6 * dot(lean, vec2(-0.5, 0.6)));
    vec3 body = mix(near_, bright(), (0.18 + 0.72 * lit) * (0.45 + 0.55 * lamp())); body = mix(body, low(), 0.30 * (1.0 - rise(26.0, 3.0, far)));
    // Close by, the swell gathers the light into a net that wanders over the ground.
    float close_ = rise(7.0, 1.6, far);
    if (close_ > 0.0) {
        float net = 1.0 - min(abs(texture(u_sea, on * 0.150 + vec2(go(-30.0), go(39.0))).z - texture(u_sea, on.yx * 0.170 - vec2(go(39.0), go(-30.0))).z) * 3.4, 1.0); net *= net; net *= net;
        body = mix(body, mix(bright(), light(), 0.30 + 0.45 * lamp()), net * close_ * (0.10 + 0.26 * lamp()));
    }
    // Below, the names of the folders lie on it, so by day it is paler there.
    body = mix(body, low(), 0.66 * u_view.y * u_mood.x); c = mix(body, seen, mirror);
    if (u_view.y < 0.5) {
        // What stands in the middle lies upside down in the water: its color, drawn out and broken by the swell.
        vec2 to = vec2(at.x + 1.1 * lean.x, 0.298 + 0.9 * lean.y - at.y); float mark = rise(0.16, -0.16, abs(to.x) - 0.30) * rise(-0.012, 0.03, to.y) * exp(-max(to.y, 0.0) * 9.0);
        c = mix(c, mix(u_shade, bright(), 0.25), (0.30 + 0.28 * lamp()) * mark);
        // The sun on the water: small sparks along its path.
        vec2 e = (texture(u_sea, on * 0.31 - vec2(go(39.0), go(-30.0))).xy * 2.0 - 1.0) * 0.13; float s = max(dot(normalize(vec3(-lean.x * 0.8 - e.x, 1.0, -lean.y * 0.8 - e.y)), normalize(SUN - eye)), 0.0);
        c += light() * lamp() * (0.75 * pow(s, 2600.0) * rise(1.2, 3.5, far) + 0.040 * pow(s, 60.0));
    }
    return mix(c, sky(vec3(eye.x, 0.004, eye.z)), exp(-t * 26.0) * 0.9);       // mist where it ends
}
//# MOTES
Mote mote(int i) {
    Mote m; bool under = u_view.y > 0.5; vec3 a = i == 0 ? vec3(-0.790, 0.058, 0.30) : i == 1 ? vec3(0.800, 0.074, 0.86) : i == 2 ? vec3(-0.590, 0.024, 0.72) : i == 3 ? vec3(0.600, 0.028, 0.02) : i == 4 ? vec3(0.900, 0.019, 0.32) : vec3(-0.900, 0.022, 0.95);
    if (under) a = i == 0 ? vec3(-0.94, 0.020, 0.40) : vec3(0.95, 0.024, 0.70); float rounds = i == 0 ? 75.0 : i == 1 ? 64.0 : i == 2 ? 97.0 : i == 3 ? 88.0 : i == 4 ? 111.0 : 103.0, run = fract(u_phase * rounds + a.z), n = float(i);
    float wob = 0.025 * sw(1000.0 - 60.0 * n, n * 0.2); m.at = vec2(a.x * 0.5 * u_view.x + 0.018 * sw(330.0 - 30.0 * n, n * 0.37), 0.26 + 0.86 * run); m.size = a.y * (0.55 + 0.45 * rise(0.0, 0.2, run)) * vec2(1.0 + wob, 1.0 - wob); m.roll = 0.0;
    m.color = vec4(1.0, 1.0, 1.0, under && i > 1 ? 0.0 : rise(0.0, 0.11, run) * rise(1.0, 0.86, run)); m.look = vec4(9.0, n * 0.21, 0.0, 0.0); return m;
}
//# EXTRA
vec3 world(vec3 ray) { vec3 up = sky(vec3(ray.x, sqrt(ray.y * ray.y + 0.004), ray.z)); return mix(mix(by(vec3(0.204, 0.682, 0.761), vec3(0.027, 0.090, 0.227), vec3(0.0)), bright(), 0.55), up, rise(-0.12, 0.10, ray.y)); }
vec4 extra(vec2 to, float d, float edge) {
    if (d >= 1.0) discard;
    float z = sqrt(max(1.0 - d * d, 0.0)), rim = 1.0 - z, f = rim * rim * rim; vec3 n = vec3(to, -z), eye = normalize(vec3(v_at.x - to.x * 0.04, v_at.y - 0.485, 1.8));
    vec3 seen = world(reflect(eye, n)), back = world(normalize(vec3(-n.x * 1.25, -n.y * 1.25, 0.55)));
    vec3 film = 0.5 + 0.5 * cos(TAU * (vec3(0.0, 0.33, 0.67) + 1.35 * rim + 0.22 * to.y + v_look.y)), tint = mix(vec3(1.0), 0.72 + 0.42 * film, 0.55 * rise(0.25, 0.9, rim));
    float a = 0.05 + 0.80 * f * f + 0.26 * f + 0.07 * rim; vec3 c = mix(back, seen, 0.65) * tint;
    vec2 w = mat2(0.80, 0.60, -0.60, 0.80) * (to - vec2(-0.40, 0.50)), w2 = mat2(0.80, 0.60, -0.60, 0.80) * (to - vec2(0.42, -0.54)); float shine = clamp(rise(1.0, 0.25, length(w / vec2(0.26, 0.12))) + 0.38 * rise(1.0, 0.2, length(w2 / vec2(0.17, 0.06))), 0.0, 1.0);
    c += light() * (1.0 - lamp()) * (0.55 * f + 0.14 * rim) * (0.6 + 0.4 * to.y); return vec4(mix(c, light(), shine), mix(clamp(a, 0.0, 1.0), 1.0, shine * (0.55 + 0.35 * lamp())) * rise(1.0, 1.0 - 1.8 * edge, d));
}
