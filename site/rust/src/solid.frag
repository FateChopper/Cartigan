// Glossy paint under one sun in a bright room. The formulas are those of three.js
// (MIT, Copyright three.js authors), so everything looks as it did when three.js drew it.
precision highp float;
precision highp sampler2DShadow;
in vec3 eye, normal, paint;
uniform vec3 color, glow, sunFrom, sunColor;
uniform float rough, coat, coatRough, room;
uniform sampler2D roomLight;
uniform mat3 toWorld;
#ifdef TILES
in vec3 shade;
uniform sampler2DShadow shadows;
uniform vec3 fog;
uniform vec2 fogFrom;
#endif
#ifdef LAMPS
uniform vec3 lampAt[3], lampColor[3];
#endif
#ifdef PRINT
in vec2 spot;
uniform sampler2D print;
#endif
out vec4 result;

float sq(float x) { return x * x; }

vec3 roomFace(vec3 d, float level) {
  vec3 a = abs(d);
  float face; vec2 uv;
  if (a.x > a.z && a.x > a.y) { face = d.x > 0. ? 0. : 3.; uv = vec2(d.x > 0. ? d.z : -d.z, d.y) / a.x; }
  else if (a.x <= a.z && a.z > a.y) { face = d.z > 0. ? 2. : 5.; uv = vec2(d.z > 0. ? -d.x : d.x, d.y) / a.z; }
  else { face = d.y > 0. ? 1. : 4.; uv = vec2(-d.x, d.y > 0. ? -d.z : d.z) / a.y; }
  float blur = max(4. - level, 0.), size = exp2(max(level, 4.));
  uv = .5 * (uv + 1.) * (size - 2.) + 1.;
  if (face > 2.) { uv.y += size; face -= 3.; }
  uv += vec2(face * size + blur * 48., 128. - 4. * size);
  return textureLod(roomLight, uv / vec2(336, 96), 0.).rgb;
}
vec3 roomAt(vec3 d, float r) {
  float level = r >= .8 ? (1. - r) / .2 - 2. : r >= .4 ? (.8 - r) * 7.5 - 1. : r >= .305 ? (.4 - r) / .095 + 2.
    : r >= .21 ? (.305 - r) / .095 + 3. : -2. * log2(1.16 * r);
  level = clamp(level, -2., 5.);
  float whole = floor(level);
  return mix(roomFace(d, whole), roomFace(d, min(whole + 1., 5.)), level - whole);
}
vec3 mirrored(vec3 to, vec3 n, float r) {
  return roomAt(toWorld * normalize(mix(reflect(-to, n), n, r * r)), r) * room;
}
// How much light a shiny surface sends on from one direction. Everything here shines in white.
float shine(float r, float edge, vec3 n, vec3 to, vec3 from) {
  vec3 h = normalize(from + to);
  float nl = clamp(dot(n, from), 0., 1.), nv = clamp(dot(n, to), 0., 1.), nh = clamp(dot(n, h), 0., 1.), vh = clamp(dot(to, h), 0., 1.);
  float a = sq(sq(r)), f = exp2((-5.55473 * vh - 6.98316) * vh);
  float v = .5 / max(nl * sqrt(a + (1. - a) * nv * nv) + nv * sqrt(a + (1. - a) * nl * nl), 1e-6);
  return (.04 * (1. - f) + edge * f) * v * a / (3.14159265 * sq(nh * nh * (a - 1.) + 1.));
}
vec2 spread(float nv, float r) {
  vec4 k = r * vec4(-1, -.0275, -.572, .022) + vec4(1, .0425, 1.04, -.04);
  return vec2(-1.04, 1.04) * (min(k.x * k.x, exp2(-9.28 * nv)) * k.x + k.y) + k.zw;
}
#ifdef TILES
// Three by three soft spots of shadow, read with four taps.
float lit() {
  if (any(lessThan(shade.xy, vec2(0))) || any(greaterThan(shade, vec3(1)))) return 1.;
  float size = float(textureSize(shadows, 0).x), z = shade.z - .0006;
  vec2 uv = shade.xy * size + .5, f = fract(uv);
  uv = floor(uv) - .5;
  vec2 low = 2. - f, high = 1. + f, a = uv - 1. + 1. / low, b = uv + 1. + f / high;
  return (low.x * low.y * texture(shadows, vec3(a / size, z)) + high.x * low.y * texture(shadows, vec3(vec2(b.x, a.y) / size, z))
    + low.x * high.y * texture(shadows, vec3(vec2(a.x, b.y) / size, z)) + high.x * high.y * texture(shadows, vec3(b / size, z))) / 9.;
}
#endif

void main() {
  vec3 n = normalize(normal), to = normalize(eye), base = color * paint;
#ifdef PRINT
  base *= texture(print, spot).rgb;
#endif
  vec3 bend = max(abs(dFdx(n)), abs(dFdy(n)));
  float more = max(max(bend.x, bend.y), bend.z), r = min(max(rough, .0525) + more, 1.), cr = min(max(coatRough, .0525) + more, 1.);
  float nv = clamp(dot(n, to), 0., 1.);
  vec3 direct = vec3(0), over = vec3(0), light = sunColor;
#ifdef TILES
  if (dot(n, sunFrom) > 0.) light *= lit();
#endif
  light *= clamp(dot(n, sunFrom), 0., 1.);
  direct += light * (shine(r, 1., n, to, sunFrom) + base / 3.14159265);
  if (coat > 0.) over += light * shine(cr, 1., n, to, sunFrom);
#ifdef LAMPS
  for (int i = 0; i < 3; i++) {
    vec3 d = lampAt[i] + eye;
    float far = length(d); d /= far;
    vec3 l = lampColor[i] / max(pow(far, 1.7), .01) * sq(clamp(1. - sq(sq(far / 30.)), 0., 1.)) * clamp(dot(n, d), 0., 1.);
    direct += l * (shine(r, 1., n, to, d) + base / 3.14159265);
    if (coat > 0.) over += l * shine(cr, 1., n, to, d);
  }
#endif
  vec2 s = spread(nv, r);
  float one = .04 * s.x + s.y, lost = 1. - s.x - s.y, mean = .04 + .96 * .047619, many = one * mean / (1. - lost * mean) * lost;
  vec3 around = roomAt(toWorld * n, 1.) * room;
  vec3 all = direct + mirrored(to, n, r) * one + around * (many + base * (1. - one - many)) + glow;
  if (coat > 0.) {
    vec2 c = spread(nv, cr);
    over += mirrored(to, n, cr) * (.04 * c.x + c.y);
    float f = exp2((-5.55473 * nv - 6.98316) * nv);
    all = all * (1. - coat * (.04 * (1. - f) + f)) + over * coat;
  }
  all = mix(pow(all, vec3(.41666)) * 1.055 - .055, all * 12.92, vec3(lessThanEqual(all, vec3(.0031308))));
#ifdef TILES
  all = mix(all, fog, smoothstep(fogFrom.x, fogFrom.y, eye.z));
#endif
  result = vec4(all, 1);
}
