precision highp float;
layout(location = 0) in vec3 place;
layout(location = 1) in vec3 facing;
uniform mat4 toView, toScreen;
#ifdef TILES
layout(location = 2) in vec3 cell;  // Column, row and height at rest.
layout(location = 3) in vec3 tint;
uniform float time, amount;
uniform vec3 finger;                // Where the pointer is, and how much of it.
uniform vec3 rings[8];              // Where a click was, and how long ago. A negative age is none.
uniform mat4 toLight;
uniform vec3 up;                    // The direction to the light, only used for its shadow.

// How far a tile is above its place at rest. At an amount of 0 the landscape is exactly its still picture.
float lift(vec2 p) {
  float h = sin(p.x * .34 + p.y * .2 - time * 1.25) * .3 + sin(p.y * .41 - p.x * .13 - time * .9) * .26;
  vec2 d = p - finger.xy;
  h += exp(-dot(d, d) / 7.) * 1.7 * finger.z;
  float waves = 0.;
  for (int i = 0; i < 8; i++) if (rings[i].z >= 0.) {
    float far = distance(p, rings[i].xy) - rings[i].z * 15.;
    waves += exp(-far * far / 3.) * 1.8 * exp(-rings[i].z * 1.5) * min(1., rings[i].z * 5.);
  }
  return (h + 1.8 * tanh(waves / 1.8)) * amount;
}
#endif
#ifdef PUFFS
layout(location = 2) in vec3 cell;
layout(location = 3) in vec3 tint;  // Its size.
#endif
#ifndef DEPTH
out vec3 eye, normal, paint;
#ifdef TILES
out vec3 shade;
#endif
#ifdef PRINT
out vec2 spot;
#endif
#endif

void main() {
  vec3 p = place, n = facing, c = vec3(1);
#ifdef TILES
  p += vec3(cell.xy, cell.z + lift(cell.xy));
  c = tint;
#endif
#ifdef PUFFS
  p = p * tint + cell; n /= tint;
#endif
  vec4 v = toView * vec4(p, 1);
  gl_Position = toScreen * v;
#ifndef DEPTH
  eye = -v.xyz; normal = mat3(toView) * n; paint = c;
#ifdef TILES
  shade = (toLight * vec4(p + n * .04, 1)).xyz;
#endif
#ifdef PRINT
  spot = place.xy / vec2(1.12, 1.4) + .5;
#endif
#endif
}
