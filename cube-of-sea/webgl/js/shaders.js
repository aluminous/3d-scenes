// All GLSL. Lengths are in block units: the block is 10 x 10, water level at y = 0.
// "Block space" turns with the block when it tilts; "world space" keeps gravity pointing down.

export const HEAD = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
precision highp sampler3D;
precision highp sampler2DShadow;
precision highp sampler2DArray;
const float SIDE = 10.0;
const float HALF = 5.0;
const float PI = 3.14159265;
`;

/** Covers the screen with one triangle. */
export const SCREEN_VS = `${HEAD}
out vec2 vUV;
void main() {
  vUV = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(vUV * 2.0 - 1.0, 1.0, 1.0);
}`;

// ---------------------------------------------------------------------------
// Tiling noise, baked once
// ---------------------------------------------------------------------------
const RANDOM = `
uint hash(ivec2 p, int n, uint seed) {
  p = ivec2(((p.x % n) + n) % n, ((p.y % n) + n) % n);
  uvec2 q = (uvec2(p) + seed * 131u) * uvec2(1597334673u, 3812015801u);
  uint h = (q.x ^ q.y) * 1597334673u;
  h ^= h >> 15u;
  return h * 2246822519u;
}
vec2 rnd2(ivec2 p, int n, uint seed) {
  uint h = hash(p, n, seed);
  return vec2(float(h & 0xffffu), float(h >> 16u)) / 65535.0;
}
vec2 cells(vec2 uv, int n, uint seed) {
  vec2 p = uv * float(n);
  ivec2 i = ivec2(floor(p));
  vec2 f = p - vec2(i);
  float a = 8.0, b = 8.0;
  for (int y = -1; y <= 1; y++)
    for (int x = -1; x <= 1; x++) {
      vec2 r = vec2(x, y) + 0.08 + 0.84 * rnd2(i + ivec2(x, y), n, seed) - f;
      float d = dot(r, r);
      if (d < a) { b = a; a = d; } else if (d < b) b = d;
    }
  return sqrt(vec2(a, b));
}
float grad(ivec2 i, vec2 f, int n, uint seed) {
  float t = rnd2(i, n, seed).x * 2.0 * PI;
  return dot(vec2(cos(t), sin(t)), f);
}
float perlin(vec2 uv, int n, uint seed) {
  vec2 p = uv * float(n);
  ivec2 i = ivec2(floor(p));
  vec2 f = p - vec2(i);
  vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return mix(mix(grad(i, f, n, seed), grad(i + ivec2(1, 0), f - vec2(1, 0), n, seed), u.x),
             mix(grad(i + ivec2(0, 1), f - vec2(0, 1), n, seed), grad(i + ivec2(1, 1), f - vec2(1, 1), n, seed), u.x), u.y);
}`;

/** r: foam lace, g: fine bubbles, b: soft clouds, a: fine grain */
export const NOISE_FS = `${HEAD}
in vec2 vUV;
out vec4 o;
${RANDOM}
void main() {
  vec2 w = vUV + 0.018 * vec2(perlin(vUV, 6, 3u), perlin(vUV, 6, 4u));
  vec2 c1 = cells(w, 8, 11u), c2 = cells(w, 19, 12u), c3 = cells(vUV, 43, 13u);
  float web = min(min((c1.y - c1.x) * 1.35, 0.22 + (c2.y - c2.x) * 1.1), 0.5 + (c3.y - c3.x));
  vec2 b1 = cells(vUV, 70, 21u), b2 = cells(vUV, 118, 22u);
  float bub = 0.6 * smoothstep(0.55, 0.1, b1.x) + 0.4 * smoothstep(0.5, 0.1, b2.x);
  float cloud = 0.0, grain = 0.0, a = 0.5;
  for (int i = 0; i < 5; i++) { cloud += a * perlin(vUV, 4 << i, 31u + uint(i)); a *= 0.55; }
  a = 0.5;
  for (int i = 0; i < 4; i++) { grain += a * perlin(vUV, 24 << i, 41u + uint(i)); a *= 0.75; }
  o = vec4(clamp(web, 0.0, 1.0), bub, 0.5 + cloud * 0.9, 0.5 + grain * 0.75);
}`;

/**
 * Sand, seen from above. r: how light each grain is, g and b: slope of its surface, a: height of small wind ripples.
 * Every size of grain has its share, so that it looks like sand from near and from far.
 */
export const SAND_FS = `${HEAD}
in vec2 vUV;
out vec4 o;
${RANDOM}
vec4 grains(vec2 uv, int n, uint seed) { // height and lightness of the nearest grain, and which way it slopes
  vec2 p = uv * float(n);
  ivec2 i = ivec2(floor(p));
  vec2 f = p - vec2(i), to = vec2(0.0);
  float best = 8.0;
  ivec2 at = i;
  for (int y = -1; y <= 1; y++)
    for (int x = -1; x <= 1; x++) {
      ivec2 c = i + ivec2(x, y);
      vec2 r = vec2(x, y) + 0.1 + 0.8 * rnd2(c, n, seed) - f;
      float d = dot(r, r);
      if (d < best) { best = d; to = r; at = c; }
    }
  float light = rnd2(at, n, seed + 7u).x;
  light = light < 0.07 ? -1.7 : light > 0.93 ? 1.3 : 1.2 * (light - 0.5); // a few dark minerals and bits of white shell
  return vec4(max(1.0 - best * 1.6, 0.0), light, -to);
}
float windRipples(vec2 uv) { // the same trick as for the seabed, with waves that repeat with the tile
  uv += 0.012 * vec2(perlin(uv, 5, 91u), perlin(uv, 5, 92u));
  vec2 s = vec2(0.0);
  for (int i = 0; i < 20; i++) {
    vec2 r = rnd2(ivec2(i, 3), 64, 93u), q = rnd2(ivec2(i, 5), 64, 94u);
    float turn = -1.35 + 0.42 * (r.x + r.y - 1.0), k = 15.0 * (1.0 + 0.16 * (q.x - 0.5));
    float a = 2.0 * PI * (dot(round(k * vec2(cos(turn), sin(turn))), uv) + q.y);
    s += vec2(cos(a), sin(a));
  }
  float f = atan(s.y, s.x);
  return 0.5 + 0.5 * min(length(s) / 2.0, 1.0) * (0.6 - 1.2 * pow(abs(sin(0.5 * (f + 0.4 * sin(f)))), 1.2));
}
void main() {
  float light = 0.0;
  vec2 slope = vec2(0.0);
  for (int k = 0; k < 4; k++) {
    vec4 g = grains(vUV + 0.21 * float(k), 56 << k, 71u + uint(k)); // 0.03 units down to 0.004
    light += g.y * (0.20 + 0.05 * float(k)) * (0.6 + 0.4 * g.x);
    slope += g.zw * (0.26 + 0.08 * float(k));
  }
  light += 0.12 * perlin(vUV, 5, 81u) + 0.04 * perlin(vUV, 17, 82u);
  o = vec4(clamp(vec3(0.5 + 0.5 * light, 0.5 + 0.5 * slope), 0.0, 1.0), windRipples(vUV));
}`;

// ---------------------------------------------------------------------------
// Wave synthesis: a separable sum over modes, first along x, then along z.
// ---------------------------------------------------------------------------
export const TANK_X_FS = `${HEAD}
uniform sampler2D uCoef;
uniform int uModes;
uniform float uX0, uDX;
out vec4 o;
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  float k1 = PI / SIDE, x = k1 * (uX0 + uDX * float(p.x));
  vec2 r = vec2(cos(x), sin(x)), e = vec2(1.0, 0.0);
  vec4 s = vec4(0.0);
  for (int m = 0; m < uModes; m++) {
    vec2 f = texelFetch(uCoef, ivec2(m, p.y), 0).xy;
    s.xyz += vec3(f.x * e.x, -float(m) * k1 * f.y * e.y, f.y * e.x);
    e = vec2(e.x * r.x - e.y * r.y, e.x * r.y + e.y * r.x);
  }
  o = s;
}`;

const SEA_SUM = `
vec4 seaSum(sampler2D t, ivec2 at, ivec2 stride, float a) {
  vec2 r = vec2(cos(a), sin(a)), e = vec2(cos(32.0 * a), -sin(32.0 * a));
  vec4 s = vec4(0.0);
  for (int i = 0; i < 64; i++) {
    vec4 f = texelFetch(t, at + stride * i, 0);
    s += vec4(f.x * e.x - f.y * e.y, f.x * e.y + f.y * e.x, f.z * e.x - f.w * e.y, f.z * e.y + f.w * e.x);
    e = vec2(e.x * r.x - e.y * r.y, e.x * r.y + e.y * r.x);
  }
  return s;
}`;

export const SEA_X_FS = `${HEAD}
uniform sampler2D uCoef;
uniform float uX0, uDX, uTile;
out vec4 o;
${SEA_SUM}
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  o = seaSum(uCoef, ivec2(0, p.y), ivec2(1, 0), 2.0 * PI / uTile * (uX0 + uDX * float(p.x)));
}`;

/** Result: height, shift x, shift z, height of the sea alone. */
export const LONG_Z_FS = `${HEAD}
uniform sampler2D uTank, uSea;
uniform int uModes;
uniform float uZ0, uDZ, uTile;
out vec4 o;
${SEA_SUM}
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  float k1 = PI / SIDE, z = k1 * (uZ0 + uDZ * float(p.y));
  vec2 r = vec2(cos(z), sin(z)), e = vec2(1.0, 0.0);
  vec3 s = vec3(0.0);
  for (int n = 0; n < uModes; n++) {
    vec3 f = texelFetch(uTank, ivec2(p.x, n), 0).xyz;
    s += vec3(f.x * e.x, f.y * e.x, -float(n) * k1 * f.z * e.y);
    e = vec2(e.x * r.x - e.y * r.y, e.x * r.y + e.y * r.x);
  }
  o = vec4(s, 0.0) + seaSum(uSea, ivec2(p.x, 0), ivec2(0, 1), 2.0 * PI / uTile * (uZ0 - HALF + uDZ * float(p.y)));
}`;

export const SHORT_Z_FS = `${HEAD}
uniform sampler2D uSea;
uniform float uDZ, uTile;
out vec4 o;
${SEA_SUM}
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  o = seaSum(uSea, ivec2(p.x, 0), ivec2(0, 1), 2.0 * PI / uTile * uDZ * float(p.y));
}`;

// ---------------------------------------------------------------------------
// Everything about the surface in one map over the block.
// Waves also carry water sideways, which is what sharpens their crests. The shift is undone
// here, so the rest of the renderer sees a plain height field with sharp crests.
// ---------------------------------------------------------------------------
export const SURFACE_FS = `${HEAD}
in vec2 vUV;
uniform sampler2D uLong, uShort, uTerrain, uNoise;
uniform float uPad, uInvLong, uInvShort, uChop, uTime, uShortGain;
layout(location = 0) out vec4 oSurf;  // height, slope x, slope z, squeeze (1 flat, 0 folding over)
layout(location = 1) out vec4 oShift; // sideways shift of the water that ended up here
void weights(float f, out vec4 w, out vec4 d) {
  float f2 = f * f, f3 = f2 * f;
  w = vec4(1.0 - 3.0 * f + 3.0 * f2 - f3, 4.0 - 6.0 * f2 + 3.0 * f3, 1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3, f3) / 6.0;
  d = vec4(-1.0 + 2.0 * f - f2, -4.0 * f + 3.0 * f2, 1.0 + 2.0 * f - 3.0 * f2, f2) * 0.5;
}
ivec2 fold(ivec2 q, ivec2 size, bool tile) { return tile ? (q & (size - 1)) : clamp(q, ivec2(0), size - 1); }
void spline(sampler2D t, vec2 p, bool tile, out vec4 v, out vec4 vx, out vec4 vz) {
  ivec2 size = textureSize(t, 0);
  vec2 b = floor(p), f = p - b;
  ivec2 i = ivec2(b) - 1;
  vec4 wx, dx, wz, dz;
  weights(f.x, wx, dx);
  weights(f.y, wz, dz);
  v = vx = vz = vec4(0.0);
  for (int r = 0; r < 4; r++) {
    vec4 k0 = texelFetch(t, fold(i + ivec2(0, r), size, tile), 0), k1 = texelFetch(t, fold(i + ivec2(1, r), size, tile), 0);
    vec4 k2 = texelFetch(t, fold(i + ivec2(2, r), size, tile), 0), k3 = texelFetch(t, fold(i + ivec2(3, r), size, tile), 0);
    vec4 s = k0 * wx.x + k1 * wx.y + k2 * wx.z + k3 * wx.w;
    v += s * wz[r];
    vx += (k0 * dx.x + k1 * dx.y + k2 * dx.z + k3 * dx.w) * wz[r];
    vz += s * dz[r];
  }
}
vec2 shiftAt(sampler2D t, vec2 p, bool tile) {
  ivec2 size = textureSize(t, 0);
  vec2 b = floor(p), f = p - b;
  ivec2 i = ivec2(b);
  return mix(mix(texelFetch(t, fold(i, size, tile), 0).yz, texelFetch(t, fold(i + ivec2(1, 0), size, tile), 0).yz, f.x),
             mix(texelFetch(t, fold(i + ivec2(0, 1), size, tile), 0).yz, texelFetch(t, fold(i + ivec2(1, 1), size, tile), 0).yz, f.x), f.y);
}
void main() {
  vec2 x = (vUV - 0.5) * SIDE;
  float land = textureLod(uTerrain, vUV, 0.0).x;
  float deep = smoothstep(0.0, -1.3, land);
  // Gusts roughen the water in slow patches
  float gust = textureLod(uNoise, x * 0.045 + uTime * vec2(0.011, -0.016), 0.0).b;
  float fine = uShortGain * mix(0.45, 1.0, deep) * mix(0.45, 1.45, smoothstep(0.32, 0.68, gust));
  vec2 u = x;
  for (int i = 0; i < 3; i++) {
    vec2 d = shiftAt(uLong, (u + HALF) * uInvLong + uPad, false) + fine * shiftAt(uShort, u * uInvShort, true);
    u = mix(u, x - uChop * d, 0.92);
  }
  vec4 a, ax, az, b, bx, bz;
  spline(uLong, (u + HALF) * uInvLong + uPad, false, a, ax, az);
  spline(uShort, u * uInvShort, true, b, bx, bz);
  ax *= uInvLong; az *= uInvLong;
  bx *= uInvShort * fine; bz *= uInvShort * fine;
  float calm = 0.62 * (1.0 - deep); // the sea loses its height over the shelf
  float h = a.x - calm * a.w + fine * b.x;
  vec2 s = vec2(ax.x - calm * ax.w + bx.x, az.x - calm * az.w + bz.x);
  float jx = 1.0 + uChop * (ax.y + bx.y), jz = 1.0 + uChop * (az.z + bz.z), jc = uChop * (az.y + bz.y);
  float det = jx * jz - jc * jc;
  float inv = 1.0 / max(det, 0.16);
  s = vec2(jz * s.x - jc * s.y, jx * s.y - jc * s.x) * inv;
  s *= min(1.0, 2.2 / max(length(s), 1e-4));
  oSurf = vec4(h, s, det);
  oShift = vec4(x - u, 0.0, 0.0);
}`;

// ---------------------------------------------------------------------------
// Shared: the boat as a distance field, so that rays inside the water can find it
// ---------------------------------------------------------------------------
const BOAT_FIELD = `
uniform sampler3D uBoatField;
uniform mat4 uToBoat;            // block space to the boat's own space
uniform vec3 uFieldMin, uFieldSize;
uniform float uBoatOn;
float boatDistance(vec3 q) {     // q in boat space, exact inside the field, a little too much outside
  vec3 a = max(max(uFieldMin - q, q - uFieldMin - uFieldSize), 0.0);
  return length(a) + textureLod(uBoatField, clamp((q - uFieldMin) / uFieldSize, 0.0, 1.0), 0.0).r;
}
vec3 boatNormal(vec3 q, float w) { // averaged over a width w
  vec2 e = vec2(w, -w);
  return normalize(e.xyy * boatDistance(q + e.xyy) + e.yyx * boatDistance(q + e.yyx) + e.yxy * boatDistance(q + e.yxy) + e.xxx * boatDistance(q + e.xxx) + 1e-6);
}
bool boxSpan(vec3 ro, vec3 rd, vec3 lo, vec3 hi, out float t0, out float t1) {
  vec3 i = 1.0 / rd, a = (lo - ro) * i, b = (hi - ro) * i;
  vec3 n = min(a, b), f = max(a, b);
  t0 = max(max(n.x, n.y), max(n.z, 0.0));
  t1 = min(f.x, min(f.y, f.z));
  return t1 > t0;
}
// The boat as met by a thin cone of light (block space) that starts w wide and widens by 'grow' per unit.
// Gives the distance or 1e9, how much of the cone the boat fills, and where on the boat that is.
float meetBoat(vec3 ro, vec3 rd, float tMax, float w, float grow, out float cover, out vec3 q) {
  q = vec3(0.0);
  cover = 0.0;
  if (uBoatOn < 0.5) return 1e9;
  vec3 o = (uToBoat * vec4(ro, 1.0)).xyz, d = mat3(uToBoat) * rd;
  float t, t1, best = 1.0, at = 1e9;
  if (!boxSpan(o, d, uFieldMin, uFieldMin + uFieldSize, t, t1)) return 1e9;
  t1 = min(t1, tMax);
  for (int i = 0; i < 26; i++) {
    if (t > t1) break;
    vec3 p = o + d * t;
    float s = textureLod(uBoatField, (p - uFieldMin) / uFieldSize, 0.0).r;
    float wide = clamp(w + grow * t, 0.004, 0.07), touch = max(0.005, 0.2 * wide); // or it would slip through the thin roof
    float k = max(s - touch, 0.0) / wide;
    if (k < best) { best = k; at = t; q = p; }
    if (s < touch) break;
    t += max(s, 0.012);
  }
  cover = 1.0 - smoothstep(0.0, 1.0, best);
  return at;
}
// How much of the sun the boat lets through towards a point, with a soft edge
float boatShade(vec3 ro, vec3 rd) {
  if (uBoatOn < 0.5) return 1.0;
  vec3 o = (uToBoat * vec4(ro, 1.0)).xyz, d = mat3(uToBoat) * rd;
  float t, t1, res = 1.0;
  if (!boxSpan(o, d, uFieldMin, uFieldMin + uFieldSize, t, t1)) return 1.0;
  for (int i = 0; i < 14; i++) {
    if (t > t1) break;
    float s = textureLod(uBoatField, (o + d * t - uFieldMin) / uFieldSize, 0.0).r;
    res = min(res, 0.5 + 0.5 * s / 0.022);
    if (res <= 0.0) return 0.0;
    t += clamp(s, 0.03, 0.4);
  }
  return res * res * (3.0 - 2.0 * res);
}`;

// ---------------------------------------------------------------------------
// Foam that lingers. r: foam on the surface, g: air stirred into the water, b: wet ground
// ---------------------------------------------------------------------------
export const FOAM_FS = `${HEAD}
in vec2 vUV;
uniform sampler2D uPrev, uSurf, uTerrain, uFlow, uNoise;
uniform float uDt, uBreak, uHullFoam, uWash, uTime;
uniform vec2 uDrift;
uniform vec4 uSplash[12]; // x, z, radius, strength
uniform int uSplashes;
out vec4 o;
${BOAT_FIELD}
void main() {
  vec2 x = (vUV - 0.5) * SIDE;
  vec4 s = textureLod(uSurf, vUV, 0.0);
  float land = textureLod(uTerrain, vUV, 0.0).x;
  vec2 flow = textureLod(uFlow, vUV, 0.0).xy + uDrift;
  vec4 p = textureLod(uPrev, vUV - flow * uDt / SIDE, 0.0);
  float n = textureLod(uNoise, x * 0.21 + uTime * 0.02, 0.0).b;

  float foam = p.r * exp(-uDt * 0.42) - uDt * 0.045;
  float air = p.g * exp(-uDt * 0.5);

  float breaking = smoothstep(uBreak, uBreak - 0.32, s.w);
  foam += breaking * uDt * 4.5;
  air += breaking * uDt * 2.0;

  // Along the shore the surf leaves a band that thins out as the water pulls back
  float depth = s.x - land;
  float surf = smoothstep(1.0, 0.1, depth / mix(0.03, 0.26, smoothstep(0.36, 0.68, n))) * step(-0.02, depth);
  foam = max(foam, surf * (0.30 + 0.95 * n));
  foam = max(foam, smoothstep(0.9, 0.1, depth) * step(-0.02, depth) * 0.8 * smoothstep(0.42, 0.8, n));
  air = max(air, smoothstep(0.4, 0.0, depth) * 0.12 * n);

  if (uBoatOn > 0.5) {
    vec3 q = (uToBoat * vec4(x.x, s.x, x.y, 1.0)).xyz;
    float d = boatDistance(q);
    float side = smoothstep(0.13, 0.0, d);
    foam += side * uDt * uHullFoam * (0.4 + 1.2 * n);
    // Water churned up behind the propellers: mostly air, with torn patches of foam on top
    vec2 w = (q.xz - vec2(-1.72, 0.0)) / vec2(0.30, 0.30);
    float wash = exp(-dot(w, w)) * smoothstep(-1.25, -1.5, q.x);
    float churn = textureLod(uNoise, x * 0.62 + vec2(uTime * 0.55, -uTime * 0.4), 0.0).b;
    foam += wash * uWash * uDt * 3.4 * smoothstep(0.36, 0.72, churn);
    air += wash * uWash * uDt * 9.0;
  }
  for (int i = 0; i < uSplashes; i++) {
    vec4 k = uSplash[i];
    vec2 r = (x - k.xy) / k.z;
    float g = exp(-dot(r, r)), torn = textureLod(uNoise, x * 0.5 + float(i) * 0.17, 0.0).b;
    foam += g * k.w * 1.1 * smoothstep(0.28, 0.75, torn);
    air += g * k.w * 0.8;
  }
  float wet = max(p.b - uDt * 0.16, smoothstep(-0.03, 0.02, depth));
  o = vec4(clamp(foam, 0.0, 1.1), clamp(air, 0.0, 1.0), wet, 0.0);
}`;

// ---------------------------------------------------------------------------
// Light
// ---------------------------------------------------------------------------
export const LIGHT = `
uniform vec3 uSun;               // towards the sun, block space
uniform vec3 uSunColor;
uniform vec3 uSkyUp, uSkySide, uSkyDown; // light arriving from above, around and below
uniform mat3 uToWorld;           // block to world, directions only
uniform vec3 uSunWorld;
uniform vec3 uHorizon, uZenith, uFloor, uGlow;
// What a ray sees when it leaves the scene: a soft studio sky
vec3 skyWorld(vec3 d, float sunny) {
  vec3 c = mix(uHorizon, uZenith, pow(clamp(d.y, 0.0, 1.0), 0.65));
  c = mix(c, uFloor, smoothstep(0.05, -0.8, d.y));
  float k = max(dot(d, uSunWorld), 0.0);
  c += uGlow * (0.22 * pow(k, 4.0) + 0.6 * pow(k, 40.0)) * sunny;
  return c;
}
vec3 sky(vec3 d) { return skyWorld(uToWorld * d, 1.0); }
vec3 skyMirror(vec3 d) {         // the same sky for reflections: a bright band low down gives waves their shape
  vec3 w = uToWorld * d;
  return skyWorld(w, 0.45) * (0.55 + 2.1 * exp(-abs(w.y - 0.12) * 4.2));
}
vec3 skyLight(vec3 n) {          // diffuse light on a surface facing n
  float y = (uToWorld * n).y;
  return y > 0.0 ? mix(uSkySide, uSkyUp, y) : mix(uSkySide, uSkyDown, -y);
}
float glint(vec3 n, vec3 v, vec3 l, float a) { // GGX without Fresnel, times cos
  vec3 h = normalize(v + l);
  float nh = max(dot(n, h), 0.0), nl = max(dot(n, l), 0.0), nv = max(dot(n, v), 0.02);
  float a2 = a * a, d = nh * nh * (a2 - 1.0) + 1.0;
  float g = nl / (nl * (1.0 - a * 0.5) + a * 0.5) / (nv * (1.0 - a * 0.5) + a * 0.5);
  return a2 / (PI * d * d) * g * 0.25;
}`;

export const SHADOW = `
uniform sampler2DShadow uShadow; // of the yacht
uniform mat4 uToShadow;
uniform sampler2DShadow uCast;   // of everything else that stands out of the water
uniform mat4 uToCast;
uniform int uThings;             // adds up: 1 there are things in the water, 2 and things above it
const vec2 AROUND[8] = vec2[8](vec2(0.125, -0.375), vec2(-0.125, 0.375), vec2(0.625, 0.125), vec2(-0.375, -0.625),
  vec2(-0.625, 0.625), vec2(-0.875, -0.125), vec2(0.375, 0.875), vec2(0.875, -0.875));
float castAt(vec3 p, float soft) { // soft: how wide the edge of the shadow is, as a share of the map
  vec3 c = (uToCast * vec4(p, 1.0)).xyz * 0.5 + 0.5;
  if (any(greaterThan(abs(c - 0.5), vec3(0.4995)))) return 1.0;
  float r = 0.0;
  for (int i = 0; i < 8; i++) r += textureLod(uCast, vec3(c.xy + soft * AROUND[i], c.z - 0.0012), 0.0);
  return r * 0.125;
}
float sunAt(vec3 p, vec3 n, float pixel) { // how much sun gets past everything in the air. pixel: its size at p
  float past = (uThings & 2) != 0 ? castAt(p + n * 0.02, 0.0012) : 1.0;
  vec4 s = uToShadow * vec4(p + n * 0.012, 1.0);
  if (any(greaterThan(abs(s.xyz), vec3(0.999)))) return past;
  vec3 c = s.xyz * 0.5 + 0.5;
  // Averaged over the whole pixel, or the shadow of a thin handrail falls apart into dashes
  pixel = min(pixel, 0.05);
  c.z -= 0.0006 + 0.06 * pixel;
  float e = max(1.1 / float(textureSize(uShadow, 0).x), 0.14 * pixel), r = 0.0; // the map is 3.8 wide
  for (int i = 0; i < 8; i++) r += textureLod(uShadow, vec3(c.xy + e * AROUND[i], c.z), 0.0);
  return r * 0.125 * past;
}`;

// ---------------------------------------------------------------------------
// Caustics: bend sunlight at every point of the surface, see where it lands on the seabed and
// how much it was squeezed on the way. Stored where the ray would have entered flat water, so
// any point under water can look up its light by going back along the average sun ray.
// ---------------------------------------------------------------------------
export const CAUSTIC_VS = `${HEAD}
layout(location = 0) in vec2 aUV;
uniform sampler2D uSurf, uTerrain;
uniform vec3 uSun, uRay;
uniform float uIndex, uFocus;        // uFocus: no deeper than this
out vec2 vFrom, vTo;
out float vLight;
${BOAT_FIELD}
${SHADOW}
void main() {
  vec2 x = (aUV * 2.0 - 1.0) * HALF;
  vec4 s = textureLod(uSurf, aUV, 0.0);
  vec3 p = vec3(x.x, s.x, x.y);
  vec3 r = refract(-uSun, normalize(vec3(-s.y, 1.0, -s.z)), 1.0 / uIndex);
  float land = textureLod(uTerrain, aUV, 0.0).x;
  float down = max(-r.y, 0.3), t = max(p.y - max(land, uFocus), 0.0) / down;
  for (int i = 0; i < 4; i++) {
    vec2 q = clamp((p.xz + r.xz * t) / SIDE + 0.5, 0.0, 1.0);
    t = mix(t, max(p.y - max(textureLod(uTerrain, q, 0.0).x, uFocus), 0.0) / down, 0.7);
  }
  vec3 hit = p + r * t;
  vFrom = x;
  vTo = hit.xz - uRay.xz * (hit.y / uRay.y);
  vLight = smoothstep(0.0, 0.04, s.x - land) * boatShade(p, uSun);
  if ((uThings & 2) != 0) vLight *= castAt(p + uSun * 0.05, 0.004);
  // The coast can stand in the way of a low sun
  for (int i = 1; i <= 5; i++) {
    vec3 c = p + uSun * (0.16 * float(i));
    vLight *= smoothstep(0.06, -0.02, textureLod(uTerrain, c.xz / SIDE + 0.5, 0.0).x - c.y);
  }
  gl_Position = vec4(vTo / HALF, 0.0, 1.0);
}`;
export const CAUSTIC_FS = `${HEAD}
in vec2 vFrom, vTo;
in float vLight;
uniform float uPixel; // area of one pixel
out vec4 o;
void main() {
  vec2 a = dFdx(vFrom), b = dFdy(vFrom);
  o = vec4(vLight * min(abs(a.x * b.y - a.y * b.x) / uPixel, 26.0));
}`;

// ---------------------------------------------------------------------------
// Light under water, for the water itself and for whatever is in it
// ---------------------------------------------------------------------------
export const UNDER = `
uniform sampler2D uCaustic, uTerrain;
uniform vec3 uRay;               // average sun ray under water, pointing down
uniform vec3 uRayX;              // the same for sun that enters through a cut face across x
uniform vec3 uTop, uAcross;      // strength of those two beams
uniform vec3 uAbsorb, uScatter;
uniform float uSides;            // how much soft light comes in through the cut faces
uniform sampler2DShadow uSunk;   // shadows of the things in the water, along uRay
uniform mat4 uToSunk;
float land(vec2 x) { return textureLod(uTerrain, x / SIDE + 0.5, 0.0).x; }

// Sunlight through the surface, focused by the waves
float caustic(vec3 p, float lod) {
  vec2 uv = (p.xz - uRay.xz * (p.y / uRay.y)) / SIDE + 0.5;
  vec2 e = smoothstep(vec2(0.0), vec2(0.015), uv) * smoothstep(vec2(1.0), vec2(0.985), uv);
  return textureLod(uCaustic, uv, lod).r * e.x * e.y;
}
// Sunlight that entered through the cut face across x. Gives the distance travelled in y.
vec2 across(vec3 p) {
  float t = (p.x - sign(uSun.x) * HALF) / uRayX.x;
  vec3 e = p - uRayX * t;
  float v = smoothstep(0.02, -0.05, e.y) * smoothstep(HALF, HALF - 0.05, abs(e.z)) * smoothstep(0.0, 0.08, e.y - land(vec2(sign(uSun.x) * HALF, e.z)));
  v *= 0.35 + 0.65 * min(textureLod(uCaustic, fract(e.zy * 0.085 + 0.31) * 0.8 + 0.1, 1.5 + 3.0 / (1.0 + t)).r, 3.0);
  return vec2(v, t);
}
// Soft light in the water from the sky and through the cut faces
vec3 ambient(vec3 p) {
  float d = max(-p.y, 0.0);
  vec3 k = uAbsorb + uScatter;
  vec3 s = exp(-k * (HALF - p.x) * 1.2) + exp(-k * (HALF - p.z) * 1.2) + 0.45 * exp(-k * (HALF + p.x) * 1.2);
  return uSkyUp * exp(-k * d * 1.25) * 0.8 + uSkySide * s * uSides;
}
// How much of the sunlight in the water gets past the things in it. The waves blur the shadows: more, the longer they are
float sunkAt(vec3 p, float soft) {
  vec3 c = (uToSunk * vec4(p, 1.0)).xyz * 0.5 + 0.5;
  if (any(greaterThan(abs(c - 0.5), vec3(0.4995)))) return 1.0;
  float r = 0.0;
  for (int i = 0; i < 8; i++) r += textureLod(uSunk, vec3(c.xy + soft * AROUND[i], c.z - 0.0015), 0.0);
  return r * 0.125;
}`;

// The sand map covers 1.6 units, and again 2.7 units turned round, so that it does not visibly repeat
const SAND = `
uniform sampler2D uSand;
vec4 sandMix(vec4 a, vec4 b) { // lightness, slope along both axes, wind ripples
  return vec4(a.x + 0.7 * (b.x - 0.5), a.yz - 0.5 + 0.6 * (b.zy - 0.5), a.w);
}
vec4 sandMap(vec2 at, float lod) { // 'lod' is for a map of 1024 to the unit
  return sandMix(textureLod(uSand, at / 1.6, max(lod - 0.68, 0.0)), textureLod(uSand, at.yx / 2.7 + 0.37, max(lod - 1.43, 0.0)));
}
vec4 sandMap(vec2 at, vec2 dx, vec2 dy) { // or say how far apart pixels are on the sand
  return sandMix(textureGrad(uSand, at / 1.6, dx / 1.6, dy / 1.6), textureGrad(uSand, at.yx / 2.7 + 0.37, dx.yx / 2.7, dy.yx / 2.7));
}
vec3 sandColour(float light, float wet) { // light: of the grains, 0.5 on average
  vec3 c = mix(vec3(0.42, 0.29, 0.17), vec3(0.98, 0.90, 0.76), clamp(0.72 + 0.95 * (light - 0.5), 0.0, 1.0));
  return c * mix(vec3(1.0), 0.40 + 0.24 * c, wet); // water between the grains darkens it and deepens the colour
}`;

// ---------------------------------------------------------------------------
// The water itself. One shader for the surface and the cut faces.
// ---------------------------------------------------------------------------
export const WATER_VS = `${HEAD}
layout(location = 0) in vec3 aAt; // u, v, face: 0 surface, 1..4 cut faces +x -x +z -z
uniform mat4 uView;
uniform vec3 uCam;
uniform sampler2D uSurf, uTerrain;
out vec3 vP;
flat out int vFace;
void main() {
  int f = int(aAt.z + 0.5);
  vFace = f;
  if (f == 0) {
    vec2 x = (aAt.xy * 2.0 - 1.0) * HALF;
    vP = vec3(x.x, textureLod(uSurf, aAt.xy, 0.0).x, x.y);
    gl_Position = uView * vec4(vP, 1.0);
    return;
  }
  float e = aAt.x * 2.0 - 1.0, s = (f == 1 || f == 3) ? 1.0 : -1.0;
  vec2 x = (f < 3 ? vec2(s, e) : vec2(e, s)) * HALF;
  vec2 uv = x / SIDE + 0.5;
  float lo = textureLod(uTerrain, uv, 0.0).x, hi = max(textureLod(uSurf, uv, 0.0).x, lo);
  vP = vec3(x.x, mix(lo, hi, aAt.y), x.y);
  gl_Position = uView * vec4(vP, 1.0);
  if ((f < 3 ? uCam.x : uCam.z) * s < HALF) gl_Position = vec4(2.0, 2.0, 2.0, 1.0); // facing away
}`;

export const WATER_FS = `${HEAD}
in vec3 vP;
flat in int vFace;
out vec4 o;
uniform vec3 uCam;
uniform mat4 uView;
uniform sampler2D uSurf, uShift, uFoam, uNoise;
uniform sampler2D uGround;       // colour of the ground where it is not plain sand, and how much it covers
uniform sampler2DArray uSeen;    // things in the water as seen 0 through the cut faces, 1 through flat water, 2 mirrored by it
uniform sampler2DArray uSeenAt;  // how far behind the surface they are, and how much of the pixel they fill
uniform float uTime, uGlint, uRipple;
uniform vec2 uBed;               // the beam through the cut face fades out between these heights
uniform vec3 uBounce;            // light that comes back up from below
uniform int uBounces, uHaze, uLand, uSearch; // how much work to do; as uniforms, so that compilers do not unroll the loops
uniform int uStuff;              // what the block is made of, see BLOCK_FS
const float INDEX = 1.333;
${BOAT_FIELD}
${LIGHT}
${SHADOW}
${UNDER}
${SAND}

float level(vec2 x) { return textureLod(uSurf, x / SIDE + 0.5, 0.0).x; }
vec3 surfaceNormal(vec2 x) { vec4 s = textureLod(uSurf, x / SIDE + 0.5, 0.0); return normalize(vec3(-s.y, 1.0, -s.z)); }

float fresnel(float c, float eta) { // eta: index on this side / index on the far side
  float s2 = eta * eta * (1.0 - c * c);
  if (s2 >= 1.0) return 1.0;
  float t = sqrt(1.0 - s2);
  float a = (eta * c - t) / (eta * c + t), b = (c - eta * t) / (c + eta * t);
  return 0.5 * (a * a + b * b);
}

// A pixel sees a thin cone, not a ray, and the cone opens where the surface bends within the pixel. What it
// lands on is averaged over its width there: 'pixel' at the surface, and 'spread' more for every unit of length.
float pixel = 0.01, spread = 0.0, blur = 0.0;

// The same beam without its pattern, cheap enough for every step through the haze
vec3 beam(vec3 p, vec3 k) {
  float t = (p.x - sign(uSun.x) * HALF) / uRayX.x;
  vec3 e = p - uRayX * t;
  return uAcross * exp(-k * t) * smoothstep(0.02, -0.05, e.y) * smoothstep(uBed.x, uBed.y, e.y) * smoothstep(HALF, HALF - 0.05, abs(e.z)) * 0.9;
}
// Light scattered towards the eye along a stretch of water, and what is left of the light behind it
vec3 haze(vec3 ro, vec3 rd, float len, inout vec3 through) {
  vec3 k = uAbsorb + uScatter, sum = vec3(0.0);
  float dt = len / float(uHaze);
  vec3 fade = exp(-k * dt), t = through * exp(-k * dt * 0.5);
  float c = dot(rd, uRay);
  float phase = 0.24 + 0.36 * pow(max(0.5 - 0.5 * c, 0.0), 3.0) + 0.12 * c * c;
  for (int i = 0; i < uHaze; i++) {
    vec3 p = ro + rd * (float(i) + 0.5) * dt;
    float d = max(-p.y, 0.0);
    float shaft = caustic(p, 4.2 + blur); // soft enough for the few steps not to show
    vec3 sun = uTop * exp(-k * d / -uRay.y) * mix(1.0, shaft, 0.85) * step(1e-4, shaft);
    sun += beam(p, k);
    sum += t * (sun * phase + ambient(p) * 0.8);
    t *= fade;
  }
  through *= exp(-k * len);
  return sum * uScatter * dt;
}

vec3 seabed(vec3 p, float dist) {
  float size = (pixel + spread * dist) * 1.4;
  float lod = log2(size * 1024.0); // detail that a pixel can still show, for a map of 1024 to the unit
  vec4 g = textureLod(uTerrain, p.xz / SIDE + 0.5, lod - 10.0 + log2(float(textureSize(uTerrain, 0).x) / SIDE));
  vec3 n = vec3(g.y, sqrt(max(1.0 - g.y * g.y - g.z * g.z, 0.02)), g.z);
  vec4 s = sandMap(abs(n.y) > 0.55 ? p.xz : (abs(n.x) > abs(n.z) ? p.zy : p.xy), lod - 0.4);
  n = normalize(n + vec3(s.y, 0.0, s.z) * 1.2);
  float d = max(-p.y, 0.0);
  vec3 k = uAbsorb + uScatter;
  float focus = max(0.35 + dist * 0.05 + blur, lod - 10.0 + log2(float(textureSize(uCaustic, 0).x) / SIDE) - 0.5);
  vec3 light = uTop * exp(-k * d / -uRay.y) * caustic(p, focus) * max(dot(n, -uRay), 0.0);
  if ((uThings & 1) != 0) light *= sunkAt(p, 0.004 + 0.0012 * d);
  vec2 a = across(p);
  light += uAcross * exp(-k * a.y) * a.x * max(dot(n, -uRayX), 0.0);
  light += ambient(p) * mix(0.35, 1.0, g.w) * g.w * (0.75 + 0.25 * n.y);
  // Darker, coarser grains gather between the ripples
  float ripple = (g.x - textureLod(uTerrain, p.xz / SIDE + 0.5, 4.5).x) / 0.036;
  // Further into the water the pattern is stronger, to survive the haze, and the sand paler, to keep the water clear
  float far = smoothstep(0.2, 3.0, dist);
  vec3 c = sandColour(0.5 + mix(0.9, 1.9, far) * (s.x - 0.5) + 0.22 * clamp(ripple, -1.0, 1.0), 0.0);
  c *= mix(vec3(1.0), vec3(0.93, 1.10, 1.24), far);
  vec2 at = abs(n.y) > 0.45 ? p.xz : (abs(n.x) > abs(n.z) ? p.zy : p.xy), frayed = p.xz;
  if (uStuff == 1) frayed += 0.11 * (textureLod(uNoise, at * 0.45, max(lod - 1.2, 0.0)).ba - 0.5); // the crusts on a reef have ragged edges
  vec4 other = textureLod(uGround, frayed / SIDE + 0.5, lod - 10.0 + log2(float(textureSize(uGround, 0).x) / SIDE));
  if (other.a > 0.0) {
    float knobs = textureLod(uNoise, at * 0.31, max(lod - 1.7, 0.0)).r, fine = textureLod(uNoise, at * 0.83 + 0.4, max(lod - 0.3, 0.0)).b;
    c = mix(c, other.rgb * other.rgb * (0.45 + 0.55 * knobs + 0.7 * fine + 0.9 * (s.x - 0.5)), other.a);
  }
  return c * light;
}

// The hull as seen by rays inside the water or reflected off it
vec3 boatPaint(vec3 q, vec3 n) {
  vec3 c = mix(vec3(0.035, 0.07, 0.10), vec3(0.02, 0.05, 0.09), smoothstep(0.005, 0.025, q.y)); // antifouling, boot stripe
  return mix(c, vec3(0.86, 0.87, 0.86), smoothstep(0.04, 0.06, q.y));
}
vec3 boatInWater(vec3 p, vec3 q) {
  vec3 n = normalize(transpose(mat3(uToBoat)) * boatNormal(q, 0.03));
  vec3 k = uAbsorb + uScatter;
  float bounce = caustic(vec3(p.x, -2.5, p.z), 3.0);
  vec3 light = ambient(p) * (0.55 + 0.45 * n.y) + uBounce * (0.4 + 0.6 * bounce) * max(-n.y, 0.0);
  light += uTop * exp(-k * max(-p.y, 0.0)) * max(dot(n, -uRay), 0.0) * caustic(p + n * 0.05, 1.0);
  return boatPaint(q, n) * light;
}
// The boat above the water, as ripples show it: without its details, which they blur
vec3 boatInAir(vec3 q) {
  vec3 n = normalize(transpose(mat3(uToBoat)) * boatNormal(q, 0.08));
  float bottom = smoothstep(0.08, -0.02, q.y), glass = smoothstep(0.42, 0.56, q.y) * smoothstep(0.80, 0.66, q.y);
  return vec3(0.86, 0.87, 0.86) * (1.0 - 0.9 * bottom) * (1.0 - 0.55 * glass) * (uSunColor * 0.4 * max(dot(n, uSun), 0.0) + skyLight(n));
}

float hitLand(vec3 ro, vec3 rd, float tMax) {
  float t = 0.0, prev = 0.0;
  for (int i = 0; i < uLand; i++) {
    vec3 p = ro + rd * t;
    float gap = p.y - land(p.xz);
    if (gap < 0.0) {
      float a = prev, b = t;
      for (int j = 0; j < 5; j++) {
        float m = 0.5 * (a + b);
        vec3 c = ro + rd * m;
        if (c.y < land(c.xz)) b = m; else a = m;
      }
      return 0.5 * (a + b);
    }
    prev = t;
    t += max(gap * 0.62, 0.03);
    if (t > tMax) return 1e9;
  }
  return t < tMax ? t : 1e9;
}
float hitSurface(vec3 ro, vec3 rd, float tMax) { // from below
  float a = max((-1.2 - ro.y) / rd.y, 0.02), b = min((1.6 - ro.y) / rd.y, tMax);
  if (a >= b) return 1e9;
  float dt = (b - a) / 12.0, t = a;
  for (int i = 0; i < 13; i++) {
    vec3 p = ro + rd * t;
    if (p.y > level(p.xz)) {
      float lo = t - dt, hi = t;
      for (int j = 0; j < 4; j++) {
        float m = 0.5 * (lo + hi);
        vec3 c = ro + rd * m;
        if (c.y > level(c.xz)) hi = m; else lo = m;
      }
      return max(0.5 * (lo + hi), 0.01);
    }
    t += dt;
  }
  return 1e9;
}

vec2 wavelets(vec2 uv, float lod) { // slope of a fine grain
  float g = textureLod(uNoise, uv, lod).a;
  return vec2(textureLod(uNoise, uv + vec2(0.004, 0.0), lod).a, textureLod(uNoise, uv + vec2(0.0, 0.004), lod).a) - g;
}

// The things in the water are drawn beforehand, as they look through a flat surface. This finds what a ray that was bent
// by a wave meets instead: it walks along the ray, and asks at every step what flat water shows of that place.
// Gives colour and cover, and the distance along the ray.
float softly(float grow, float t) { return clamp(log2(1.0 + grow * max(t, 0.0) / pixel), 0.0, 4.0); } // a small wave spreads one pixel over many
vec4 thingAhead(vec3 ro, vec3 rd, float end, out float at) {
  at = 1e9;
  if (vFace != 0) { // the cut faces are flat already
    vec4 c = texelFetch(uSeen, ivec3(gl_FragCoord.xy, 0), 0);
    vec2 d = texelFetch(uSeenAt, ivec3(gl_FragCoord.xy, 0), 0).xy;
    if (d.y < 0.01) return vec4(0.0);
    at = d.x / d.y;
    return c;
  }
  vec3 r = refract(normalize(ro - uCam), vec3(0.0, 1.0, 0.0), 1.0 / INDEX); // the way the ray would have taken through flat water
  float dt = end / float(uSearch), t = dt, before = 0.0;
  for (int i = 0; i < uSearch; i++) {
    float depth;
    vec2 uv;
    for (int j = 0; j < 2; j++) { // at first where the ray is by now, then right where it met something
      vec3 p = ro + rd * t, x = p;
      depth = -p.y / -r.y;
      if (p.y < 0.0) {
        x = p - r * depth;
        r = refract(normalize(x - uCam), vec3(0.0, 1.0, 0.0), 1.0 / INDEX);
        depth = p.y / r.y;
        x = p - r * depth;
      }
      vec4 s = uView * vec4(x, 1.0);
      uv = s.xy / s.w * 0.5 + 0.5;
      float lod = softly(spread, t);
      vec2 d = textureLod(uSeenAt, vec3(uv, 1.0), lod).xy;
      if (d.y < 0.05) break;
      float seen = d.x / d.y;
      if (j == 0) {
        if (seen > depth + 0.05 || seen < before - 0.35) break;
        t += seen - depth;
      } else if (abs(seen - depth) < 0.45) {
        at = max(t, 0.0);
        return textureLod(uSeen, vec3(uv, 1.0), lod);
      }
    }
    before = depth;
    t = dt * float(i + 2);
  }
  return vec4(0.0);
}
// The same for the mirror image of whatever stands out of the water
vec4 thingMirrored(vec3 ro, vec3 rd, float grow) {
  float t = 0.45, before = 0.0;
  for (int i = 0; i < 6; i++) {
    float depth;
    vec2 uv;
    float next = t * 1.75;
    for (int j = 0; j < 2; j++) {
      vec3 p = ro + rd * t;
      p.y = -p.y;
      vec3 look = normalize(p - uCam);
      depth = p.y / look.y;
      vec4 s = uView * vec4(p, 1.0);
      uv = s.xy / s.w * 0.5 + 0.5;
      float lod = softly(grow, t);
      vec2 d = textureLod(uSeenAt, vec3(uv, 2.0), lod).xy;
      if (d.y < 0.05) break;
      float seen = d.x / d.y;
      if (j == 0) {
        if (seen > depth + 0.05 || seen < before - 0.4) break;
        t += seen - depth;
      } else if (abs(seen - depth) < 0.5) return textureLod(uSeen, vec3(uv, 2.0), lod);
    }
    before = depth;
    t = next;
  }
  return vec4(0.0);
}

// Follows a ray through the water: seabed, hull, things, mirror images in the faces, and out again
vec3 trace(vec3 ro, vec3 rd) {
  vec3 through = vec3(1.0), sum = vec3(0.0);
  float total = 0.0;
  for (int b = 0; b < uBounces; b++) {
    vec2 w = ((vec2(rd.x > 0.0 ? 1.0 : -1.0, rd.z > 0.0 ? 1.0 : -1.0)) * HALF - ro.xz) / rd.xz;
    float end = max(min(w.x, w.y), 0.0);
    int hit = w.x < w.y ? 1 : 2;
    if (rd.y > 0.0) {
      float t = hitSurface(ro, rd, end);
      if (t < end) { end = t; hit = 3; }
    }
    vec4 thing = vec4(0.0);
    float t, near = 1e9;
    bool ask = b == 0 && (uThings & 1) != 0;
    if (ask && vFace != 0) thing = thingAhead(ro, rd, end, near);
    if (thing.a > 0.98) end = min(end, near + 0.05);
    t = hitLand(ro, rd, end);
    if (t < end) { end = t; hit = 4; }
    if (ask && vFace == 0) thing = thingAhead(ro, rd, end, near);
    vec3 q;
    float cover;
    t = meetBoat(ro, rd, end, pixel + spread * total, spread, cover, q);
    if (thing.a > 0.0 && near < min(t, end + 0.3)) {
      near = min(near, end);
      sum += haze(ro, rd, near, through) + through * thing.rgb;
      through *= 1.0 - thing.a;
      if (thing.a > 0.98) return sum;
      ro += rd * near;
      end -= near;
      t -= near;
      total += near;
    }
    if (cover > 0.98) { end = t; hit = 5; }
    else if (cover > 0.0) { // past the edge of the hull
      sum += through * exp(-(uAbsorb + uScatter) * t) * cover * boatInWater(ro + rd * t, q);
      through *= 1.0 - cover;
    }
    sum += haze(ro, rd, end, through);
    total += end;
    vec3 p = ro + rd * end;
    if (hit == 4) return sum + through * seabed(p, total);
    if (hit == 5) return sum + through * boatInWater(p, q);
    vec3 n = hit == 1 ? vec3(-sign(rd.x), 0.0, 0.0) : hit == 2 ? vec3(0.0, 0.0, -sign(rd.z)) : -surfaceNormal(p.xz);
    float c = max(dot(n, -rd), 0.0), f = fresnel(c, INDEX);
    if (f < 0.999) {
      vec3 out_ = refract(rd, n, INDEX);
      vec3 seen = sky(out_);
      if (hit == 3) {
        meetBoat(p, out_, 9.0, 0.01, 0.03, cover, q);
        if (cover > 0.0) seen = mix(seen, boatInAir(q), cover);
        seen = mix(seen, uSkyUp * 0.8 + 0.2, clamp(textureLod(uFoam, p.xz / SIDE + 0.5, 1.0).r, 0.0, 1.0) * 0.7);
      }
      sum += through * (1.0 - f) * seen;
    }
    through *= f;
    if (max(through.g, through.b) < 0.02) return sum;
    rd = reflect(rd, n);
    ro = p + n * 0.004;
  }
  return sum + through * ambient(ro) * uScatter / (uAbsorb + uScatter) * 1.5;
}

void main() {
  vec3 p = vP, v = normalize(uCam - p);
  vec3 px = dFdx(p), py = dFdy(p);
  float foot = max(length(px), length(py)); // size of a pixel on the water
  pixel = foot;
  vec2 uv = p.xz / SIDE + 0.5;
  if (vFace == 0 && land(p.xz) > p.y + 0.04) discard; // under the coast
  // Slopes are averaged over the pixel, or far ripples would turn into glitter
  float fine = 0.25 * log2(max(dot(px, px) * dot(py, py), 1e-12)) + log2(float(textureSize(uSurf, 0).x) / SIDE);
  vec4 s0 = textureLod(uSurf, uv, max(fine, 0.0));
  vec3 up = normalize(vec3(-s0.y, 1.0, -s0.z)), n;
  float R = max(0.055, foot * 3.0), rim = 0.0; // the block's edges are slightly rounded
  if (vFace == 0) {
    vec3 q = (uToBoat * vec4(p, 1.0)).xyz;
    if (uBoatOn > 0.5 && boatDistance(q) < -0.03) discard;
    vec2 e = clamp((vec2(R) - (HALF - abs(p.xz))) / R, 0.0, 1.0);
    n = normalize(up + vec3(e.x * e.x * sign(p.x), 0.0, e.y * e.y * sign(p.z)) * 1.6);
    rim = max(e.x, e.y);
  } else {
    float s = (vFace == 1 || vFace == 3) ? 1.0 : -1.0;
    vec3 side = vFace < 3 ? vec3(s, 0.0, 0.0) : vec3(0.0, 0.0, s);
    vec3 along = vFace < 3 ? vec3(0.0, 0.0, 1.0) : vec3(1.0, 0.0, 0.0);
    float a = dot(p, along), top = max(R - (level(p.xz) - p.y), 0.0) / R, end = max(R - (HALF - abs(a)), 0.0) / R;
    // Still water would give a dead flat face; a film running down it does not
    vec2 f = vec2(a, p.y);
    float w1 = textureLod(uNoise, f * vec2(0.09, 0.045) + vec2(0.0, uTime * 0.006), 2.0).b, w2 = textureLod(uNoise, f * vec2(0.09, 0.045) + vec2(0.03, uTime * 0.006), 2.0).b;
    n = normalize(side + along * (w2 - w1) * 0.12 + up * top * top + along * sign(a) * end * end * 0.9);
  }
  vec3 nx = dFdx(n), ny = dFdy(n);
  float turn = dot(nx, nx) + dot(ny, ny);
  float c = dot(n, v);
  if (c < 0.03) { n = normalize(n + v * (0.03 - c)); c = 0.03; }

  float f = fresnel(c, 1.0 / INDEX);
  if (vFace == 0) f = min(f * 2.1 + 0.005, 1.0); // a polished look: twice the mirror of real water, so that waves show from above
  blur = vFace == 0 ? 0.6 : 0.0;
  spread = min(sqrt(turn) * (1.0 - c / sqrt(INDEX * INDEX - 1.0 + c * c)), 0.25);
  vec3 refracted = trace(p - n * 0.003, refract(-v, n, 1.0 / INDEX));

  vec4 foam = textureLod(uFoam, uv, 0.0);
  float sun = vFace == 0 ? sunAt(p, up, foot) : 1.0;
  vec3 r = reflect(-v, n);
  if (vFace == 0) r.y = abs(r.y);
  vec3 mirrored = vFace == 0 ? skyMirror(r) : sky(r), q;
  float cover = 0.0;
  if (vFace == 0) {
    // A steep wave can sweep the whole yacht across a few pixels: its mirror image then blurs away
    float grow = 0.02 + 2.0 * sqrt(turn), t = meetBoat(p + n * 0.02, r, 9.0, foot + 0.01, grow, cover, q);
    cover *= 1.0 - smoothstep(0.07, 0.21, foot + grow * min(t, 9.0));
  }
  if (cover > 0.0) mirrored = mix(mirrored, boatInAir(q), cover);
  if (vFace == 0 && (uThings & 2) != 0) {
    vec4 c = thingMirrored(p, r, 2.0 * sqrt(turn));
    mirrored = mix(mirrored, c.rgb / max(c.a, 1e-3), c.a * (1.0 - cover));
  }

  if (vFace == 0) // air stirred into the water lights it up from within
    refracted = mix(refracted, vec3(0.42, 0.86, 0.80) * (uSunColor * 0.32 * sun + uSkyUp * 0.55), clamp(foam.g, 0.0, 1.0) * 0.62);
  vec3 col = mix(refracted, mirrored, f);
  vec3 hv = normalize(v + uSun), facet = n;
  vec2 x = p.xz - textureLod(uShift, uv, 0.0).xy; // rides on the waves
  if (vFace == 0 && dot(n, hv) > 0.85) {
    // Wavelets too small for the surface map. They only show where they break up the sun's reflection
    float lod = max(log2(foot * 0.62 * 1024.0), 0.0) + 0.5;
    vec2 g = wavelets(x * 0.62 + uTime * vec2(0.045, -0.060), lod) + wavelets(x.yx * 0.62 + uTime * vec2(0.050, -0.035), lod).yx;
    facet = normalize(n + uRipple * (1.0 - rim) * vec3(g.x, 0.0, g.y));
  }
  // Where the surface turns within a pixel, the sun's reflection spreads instead of sparkling
  float gloss = sqrt(0.005 + min(0.5 * turn, 0.3));
  col += uSunColor * PI * glint(facet, v, uSun, gloss) * fresnel(max(dot(hv, v), 0.0), 1.0 / INDEX) * sun * uGlint;

  if (vFace == 0) {
    // Foam is a lace of bubble films: sheets first, then threads around ever bigger holes
    vec2 at = x * 0.30 + 0.10 * (vec2(textureLod(uNoise, x * 0.11, 0.0).b, textureLod(uNoise, x * 0.11 + 0.5, 0.0).b) - 0.5);
    float lod = log2(max(foot * 0.30 * 1024.0, 1.0));
    float small = 0.55 * textureLod(uNoise, at * 2.3 + 0.3, lod + 1.2).r;
    float web = 0.62 * textureLod(uNoise, at, lod).r + small;
    float toSun = 0.62 * textureLod(uNoise, at + normalize(uSun.xz) * 0.004, lod).r + small;
    float cover = smoothstep(web - 0.05, web + 0.28, foam.r);
    float bub = textureLod(uNoise, at * 3.1, lod + 1.6).g;
    float relief = clamp(1.0 + (web - toSun) * 2.6, 0.70, 1.16); // the lit and shaded sides of the threads
    vec3 lit = vec3(0.93, 0.95, 0.95) * (uSunColor * max(dot(up, uSun), 0.0) * sun * relief + skyLight(up)) * (0.80 + 0.20 * bub);
    col = mix(col, lit * 0.80, cover * (0.30 + 0.62 * smoothstep(0.08, 0.75, foam.r)));
  } else {
    // Edge of the foam layer, seen from the side
    float d = level(p.xz) - p.y;
    float band = smoothstep(0.02 + 0.05 * foam.r, 0.0, d) * smoothstep(0.1, 0.6, foam.r);
    col = mix(col, vec3(0.9) * (uSunColor * 0.4 + uSkySide), band * 0.8);
  }
  o = vec4(min(col, vec3(7.0)), 1.0);
}`;

// ---------------------------------------------------------------------------
// The sand
// ---------------------------------------------------------------------------
export const BLOCK_VS = `${HEAD}
layout(location = 0) in vec3 aAt; // same layout as the water
uniform mat4 uView;
uniform vec3 uCam;
uniform sampler2D uTerrain;
uniform float uBase;
out vec3 vP;
flat out int vFace;
void main() {
  int f = int(aAt.z + 0.5);
  vFace = f;
  if (f == 0) {
    vec2 x = (aAt.xy * 2.0 - 1.0) * HALF;
    vP = vec3(x.x, textureLod(uTerrain, aAt.xy, 0.0).x, x.y);
    gl_Position = uView * vec4(vP, 1.0);
    return;
  }
  float e = aAt.x * 2.0 - 1.0, s = (f == 1 || f == 3) ? 1.0 : -1.0;
  vec2 x = (f < 3 ? vec2(s, e) : vec2(e, s)) * HALF;
  vP = vec3(x.x, mix(uBase, textureLod(uTerrain, x / SIDE + 0.5, 0.0).x, aAt.y), x.y);
  gl_Position = uView * vec4(vP, 1.0);
  if ((f < 3 ? uCam.x : uCam.z) * s < HALF) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
}`;
export const BLOCK_FS = `${HEAD}
in vec3 vP;
flat in int vFace;
out vec4 o;
uniform vec3 uCam;
uniform sampler2D uTerrain, uNoise, uFoam, uSurf, uGround;
uniform float uBase;
uniform int uStuff;              // what the block is made of: 0 sand, 1 limestone, 2 dark rock, 3 ice on rock
uniform float uSeam;             // how high the rock under the ice reaches
${LIGHT}
${SHADOW}
${SAND}
float grain(vec2 at, float scale, float lod) { return textureLod(uNoise, at * scale, max(lod + log2(scale), 0.0)).a - 0.5; }
float cloud(vec2 at, float lod) { return textureLod(uNoise, at, max(lod, 0.0)).b - 0.5; }
float edgeAt(vec2 at, float scale, float wide, float lod) { return smoothstep(0.0, wide, textureLod(uNoise, at * scale, max(lod + log2(scale), 0.0)).r); } // flat, with a groove between cells
float cellsAt(vec2 at, float scale, float lod) { return textureLod(uNoise, at * scale, max(lod + log2(scale), 0.0)).r; } // 0 between cells, up to 1 inside

// Layers of rock that were tipped over and cracked: their relief, and the bands and joints in it
float rockAt(vec2 at, float lod, out float band, out float joint) {
  float s = at.y + 0.22 * at.x + 0.5 * cloud(at * vec2(0.05, 0.10), lod - 3.0), loose = smoothstep(-0.12, 0.16, cloud(at * 0.07 + 0.21, lod - 3.0));
  band = cloud(vec2(at.x * 0.02, s * 0.22), lod - 2.0) + 0.7 * cloud(vec2(at.x * 0.03 + 0.4, s * 0.75), lod - 0.4);
  vec2 w = vec2(at.x + 0.35 * s, s * 1.5) + 0.12 * cloud(at * 0.5, lod);
  joint = mix(1.0, edgeAt(w, 0.16, 0.035, lod), 0.15 + 0.75 * loose) * mix(1.0, edgeAt(w + 0.37, 0.41, 0.06, lod), 0.10 + 0.40 * loose);
  return 0.16 * band + 0.012 * joint + 0.016 * grain(at, 0.9, lod) + 0.05 * cloud(at * 0.6, lod);
}

// Rock and ice where the block is cut. at: place on the cut. below: how far under the ground. lod: for a map of 1024 to the unit.
// Gives the colour, tilts the surface, and says how much it shines.
vec3 cutThrough(vec2 at, float below, float y, float lod, vec4 crust, vec3 bank, out vec2 tilt, out float gloss) {
  gloss = 0.0;
  vec2 e = vec2(max(0.012, 1.5 * exp2(lod) / 1024.0), 0.0);
  vec3 c;
  if (uStuff == 1) {
    // Old reef: a sponge of coral skeletons, packed tighter further down, with sand in its pockets
    float tight = smoothstep(0.2, 2.6, below);
    vec2 w = at + 0.10 * vec2(cloud(at * 0.31, 2.0), cloud(at * 0.31 + 0.5, 2.0));
    #define PORES(q) (0.62 * cellsAt(q, 0.42, lod) + 0.38 * cellsAt(q, 1.15, lod))
    float h = PORES(w), pit = smoothstep(mix(0.50, 0.66, tight), mix(0.62, 0.86, tight), h);
    float shell = cellsAt(w * vec2(1.0, 1.25) + 0.3, 0.085, lod - 1.0), old = smoothstep(0.02, 0.12, cloud(at * 0.045 + 0.13, lod - 3.0)); // old coral heads, with a ring for every year
    float ring = sin(shell * 88.0) * smoothstep(2.4, 0.8, fwidth(shell) * 88.0) * smoothstep(0.02, 0.10, shell) * old;
    tilt = vec2(PORES(w + e.xy) - h, PORES(w + e.yx) - h) / e.x * mix(0.024, 0.016, old);
    float band = cloud(vec2(at.x * 0.012, y * 0.17), lod - 2.5) + 0.6 * cloud(vec2(at.x * 0.03, y * 0.6), lod - 0.7);
    c = mix(vec3(0.66, 0.58, 0.45), vec3(0.86, 0.79, 0.65), clamp(0.55 + 1.5 * band + 0.9 * grain(at, 0.8, lod), 0.0, 1.0));
    c *= (1.0 - 0.62 * pit * (1.0 - 0.7 * old)) * (1.0 + 0.06 * ring);
    c = mix(c, crust.rgb * 1.1, crust.a * smoothstep(0.16, 0.05, below + 0.10 * cloud(at * 0.5, lod - 1.0)) * 0.8); // alive on top
    float loose = (1.0 - crust.a) * smoothstep(0.75, 0.45, below + 0.5 * cloud(at * 0.13, lod - 3.0));
    c = mix(c, bank, loose);
    tilt *= 1.0 - loose;
  } else if (uStuff == 2 || y < uSeam + 0.5 * cloud(vec2(at.x * 0.09, 0.7), 2.0)) {
    // Layers of dark rock, tipped over and cracked. Mud lies on top in the deep, and stones are frozen into it under the ice
    float band, joint, b1, j1, h = rockAt(at, lod, band, joint);
    tilt = (vec2(rockAt(at + e.xy, lod, b1, j1), rockAt(at + e.yx, lod, b1, j1)) - h) / e.x;
    c = mix(vec3(0.115, 0.125, 0.14), vec3(0.27, 0.27, 0.27), clamp(0.42 + 1.6 * band + 0.8 * grain(at, 0.7, lod), 0.0, 1.0)) * mix(0.42, 1.0, joint);
    if (uStuff == 2) {
      float mud = smoothstep(0.42, 0.22, below + 0.4 * cloud(at * 0.15, lod - 3.0));
      c = mix(c, vec3(0.33, 0.30, 0.26) * (0.85 + 0.9 * grain(at, 0.9, lod) + 0.5 * cloud(vec2(at.x * 0.04, y * 0.9), lod - 0.3)), mud);
      tilt *= 1.0 - 0.8 * mud;
    } else {
      c *= 1.15 + 0.5 * cloud(at * 0.4, lod);
      gloss = 0.12;
    }
  } else {
    // A year of snow in every layer, pressed into blue ice further down
    float age = smoothstep(0.0, 2.8, below), s = y + 0.12 * cloud(vec2(at.x * 0.06, 0.2), 2.0) + 0.02 * at.x;
    float year = 0.6 * cloud(vec2(at.x * 0.01, s * 0.62), lod - 0.7) + 0.5 * cloud(vec2(at.x * 0.02 + 0.3, s * 1.7), lod + 0.7);
    float h = cellsAt(at + 0.3 * cloud(at * 0.2, 2.0), 0.11, lod), crack = smoothstep(0.05, 0.0, h) * age;
    c = mix(vec3(0.92, 0.96, 0.98), vec3(0.34, 0.66, 0.80), clamp(0.12 + 0.86 * age + 0.75 * year, 0.0, 1.0));
    c = mix(c, vec3(0.80, 0.93, 0.97), 0.6 * crack);
    c *= 1.0 + 0.25 * grain(at, 0.9, lod) * (1.0 - 0.7 * age);
    tilt = (vec2(edgeAt(at + e.xy, 0.11, 0.05, lod), edgeAt(at + e.yx, 0.11, 0.05, lod)) - edgeAt(at, 0.11, 0.05, lod)) / e.x * 0.006 * age;
    gloss = 0.15 + 0.55 * age;
  }
  return c;
}

void main() {
  vec3 p = vP, v = normalize(uCam - p), n, c;
  vec3 px = dFdx(p), py = dFdy(p);
  float open = 1.0, wet = 0.0, film = 0.0, sun = 1.0, pixel = max(length(px), length(py)), lod = log2(max(pixel * 1024.0, 1.0)), gloss = 0.0;
  vec2 uv = p.xz / SIDE + 0.5;
  vec4 s, tint = textureLod(uGround, uv, vFace == 0 ? 0.0 : 2.0);
  tint.rgb *= tint.rgb;
  if (vFace == 0) {
    vec4 g = textureLod(uTerrain, uv, 0.0);
    n = vec3(g.y, sqrt(max(1.0 - g.y * g.y - g.z * g.z, 0.02)), g.z);
    open = g.w;
    // Wet and shiny where a wave has just been, and always damp a little above the waterline
    film = textureLod(uFoam, uv, 0.0).b;
    wet = max(film, 0.85 * smoothstep(0.15, 0.05, p.y + 0.14 * (textureLod(uNoise, p.xz * 0.23, 1.0).b - 0.5)));
    for (int i = 1; i <= 12; i++) {
      float t = 0.05 * float(i);
      vec3 c = p + n * 0.02 + uSun * t;
      sun = min(sun, 0.5 + 0.5 * (c.y - textureLod(uTerrain, c.xz / SIDE + 0.5, 0.0).x) / (0.05 + 0.10 * t));
    }
    sun = smoothstep(0.0, 1.0, sun) * sunAt(p, n, pixel);
    if (uStuff == 3) {
      // Snow on top, and the bare face of the ice where it has broken off
      float bare = smoothstep(0.80, 0.55, n.y);
      vec2 at = abs(n.x) > abs(n.z) ? p.zy : p.xy, e = vec2(max(0.012, 1.5 * pixel), 0.0);
      float year = cloud(vec2(at.x * 0.02, p.y * 0.8), lod - 0.4), h = cellsAt(at * vec2(1.0, 0.45), 0.35, lod);
      vec2 soft = vec2(grain(p.xz + e.xy, 0.7, lod), grain(p.xz + e.yx, 0.7, lod)) - grain(p.xz, 0.7, lod);
      vec2 chip = vec2(cellsAt((at + e.xy) * vec2(1.0, 0.45), 0.35, lod), cellsAt((at + e.yx) * vec2(1.0, 0.45), 0.35, lod)) - h;
      vec3 t = abs(n.x) > abs(n.z) ? vec3(0.0, chip.y, chip.x) : vec3(chip.x, chip.y, 0.0);
      n = normalize(n - vec3(soft.x, 0.0, soft.y) / e.x * 0.03 * (1.0 - bare) - t / e.x * 0.05 * bare);
      c = mix(tint.rgb, tint.rgb * (0.9 + 0.7 * year), bare);
      float spark = smoothstep(0.80, 0.95, textureLod(uNoise, p.xz * 1.9 + v.xz * 0.35, 0.0).a) * smoothstep(3.0, 1.0, lod);
      vec3 light = uSunColor * max(0.86 * dot(n, uSun) + 0.14, 0.0) * sun + skyLight(n) * open + vec3(0.02, 0.10, 0.15) * bare; // some light comes through it
      vec3 col = c * 0.72 * light + uSunColor * sun * spark * 0.35 * (1.0 - bare);
      col += bare * (0.35 * skyMirror(reflect(-v, n)) * (0.04 + 0.96 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0)) + uSunColor * glint(n, v, uSun, 0.22) * sun * 0.05);
      o = vec4(col, 1.0);
      return;
    }
    s = sandMap(p.xz, px.xz, py.xz);
    // The wind ripples dry sand; waves wash it smooth
    float e = max(0.004, 0.7 * pixel), dry = smoothstep(0.10, 0.24, p.y) * (1.0 - wet);
    vec2 w = vec2(sandMap(p.xz + vec2(e, 0.0), px.xz, py.xz).w, sandMap(p.xz + vec2(0.0, e), px.xz, py.xz).w) - s.w;
    n = normalize(n - vec3(w.x, 0.0, w.y) / e * 0.016 * dry + vec3(s.y, 0.0, s.z) * mix(0.9, 0.25, wet));
    s.x += 0.10 * dry * (s.w - 0.5);
    c = mix(sandColour(s.x, wet), tint.rgb * (0.6 + 0.8 * s.x), tint.a);
  } else {
    // Cut through: packed in layers, some of them coarser or darker
    float side = (vFace == 1 || vFace == 3) ? 1.0 : -1.0;
    n = vFace < 3 ? vec3(side, 0.0, 0.0) : vec3(0.0, 0.0, side);
    vec2 at = vFace < 3 ? p.zy : p.xy;
    open = 0.82 + 0.18 * smoothstep(uBase, uBase + 1.6, p.y);
    s = vFace < 3 ? sandMap(at, px.zy, py.zy) : sandMap(at, px.xy, py.xy);
    float top = textureLod(uTerrain, uv, 4.0).x; // the layers follow the surface, less so further down
    float y = mix(p.y, uBase + 3.0 * (p.y - uBase) / (top - uBase), 0.6) + 0.2 * textureLod(uNoise, vec2(at.x * 0.05, 0.3), 2.0).b;
    float layers = textureLod(uNoise, vec2(at.x * 0.005, y * 0.15), lod - 2.5).b + 0.7 * textureLod(uNoise, vec2(0.5 + at.x * 0.01, y * 0.55), lod - 0.9).b - 0.85;
    s.x = 0.53 + 0.62 * (s.x - 0.5) + 0.7 * layers;
    vec2 t = vec2(s.y, s.z) * 0.5;
    c = sandColour(s.x, 0.0);
    if (uStuff > 0) {
      vec2 tilt;
      c = cutThrough(at, textureLod(uTerrain, uv, 0.0).x - p.y, p.y, lod, tint, c, tilt, gloss);
      t = mix(t, vec2(0.0), uStuff == 1 ? 0.6 : 1.0) - tilt;
    }
    n = normalize(n + (vFace < 3 ? vec3(0.0, t.y, t.x) : vec3(t.x, t.y, 0.0)));
  }
  vec3 col = c * 0.68 * (uSunColor * max(dot(n, uSun), 0.0) * sun + skyLight(n) * open);
  col += 0.5 * film * (uSunColor * glint(n, v, uSun, 0.2) * sun + 0.04 * sky(reflect(-v, n)));
  if (gloss > 0.0) col += gloss * (0.04 + 0.5 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0)) * skyMirror(reflect(-v, n));
  o = vec4(col, 1.0);
}`;

// ---------------------------------------------------------------------------
// The yacht
// ---------------------------------------------------------------------------
export const BOAT_DEPTH_VS = `${HEAD}
layout(location = 0) in vec3 aPos;
uniform mat4 uView;
void main() { gl_Position = uView * vec4(aPos, 1.0); }`;
export const BOAT_DEPTH_FS = `${HEAD}
void main() {}`;

export const BOAT_VS = `${HEAD}
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in float aPaint;
uniform mat4 uView, uFromBoat;
uniform float uTime;
out vec3 vP, vQ, vN, vL;
flat out int vPaint;
void main() {
  vec3 q = aPos;
  vPaint = int(aPaint + 0.5);
  if (vPaint == 8) { // the flag
    float u = clamp((-1.603 - q.x) / 0.2, 0.0, 1.0);
    q.z += u * 0.035 * sin(u * 7.0 - uTime * 8.99752);
    q.y += u * 0.014 * sin(u * 5.0 - uTime * 7.30106);
  }
  vQ = q;
  vL = aNormal;
  vN = mat3(uFromBoat) * aNormal;
  vP = (uFromBoat * vec4(q, 1.0)).xyz;
  gl_Position = uView * vec4(vP, 1.0);
}`;

export const BOAT_FS = `${HEAD}
in vec3 vP, vQ, vN, vL;
flat in int vPaint;
out vec4 o;
uniform vec3 uCam;
uniform sampler2D uNoise, uSurf, uCaustic;
uniform float uNight, uTime;
uniform vec3 uBounce, uPool[2];     // light from the water below, and what the water looks like in a mirror: far down, and near the horizon
${BOAT_FIELD}
${LIGHT}
${SHADOW}
float fill(float d) { return clamp(0.5 - d / max(fwidth(d), 1e-5), 0.0, 1.0); }
float roundRect(vec2 p, vec2 c, vec2 h, float r) { vec2 q = abs(p - c) - h + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }
void main() {
  vec3 q = vQ, v = normalize(uCam - vP), n = normalize(vN), l = normalize(vL);
  if (dot(n, v) < 0.0) { n = -n; l = -l; }
  vec3 c = vec3(0.86, 0.865, 0.855); // gelcoat
  float rough = 0.32, coat = 1.0, metal = 0.0, glass = 0.0;
  if (vPaint == 0) {
    float side = step(abs(l.y), 0.75);
    float under = fill(q.y - 0.012);
    c = mix(c, vec3(0.018, 0.050, 0.085), under);
    float s = clamp((q.x + 1.5) / 3.0, 0.0, 1.0);
    c = mix(c, vec3(0.02, 0.075, 0.13), fill(abs(q.y - 0.052 - 0.035 * s * s * s) - 0.009) * side); // boot stripe
    // Long cabin windows and two portholes
    float bend = q.y - 0.028 * s * s;
    float w = roundRect(vec2(q.x, bend), vec2(0.02, 0.205), vec2(0.40, 0.026), 0.022);
    w = max(w, -(abs(q.x + 0.12) - 0.006));
    w = max(w, -(abs(q.x - 0.16) - 0.006));
    w = min(w, length(vec2(q.x - 0.60, bend - 0.212)) - 0.027);
    w = min(w, length(vec2(q.x - 0.74, bend - 0.216)) - 0.027);
    glass = fill(w) * side * step(abs(q.z) + 0.2, 1.0) * step(-1.45, q.x);
  } else if (vPaint == 1) {
    // Deckhouse: side windows that sweep forward, and a wrapped windscreen
    float k = q.y - 0.31;
    float a = roundRect(vec2(q.x + k * 0.30, q.y), vec2(-0.27, 0.560), vec2(0.285, 0.088), 0.03);
    float b = roundRect(vec2(q.x + k * 0.95, q.y), vec2(0.43, 0.560), vec2(0.20, 0.088), 0.03);
    b = max(b, 0.044 - (q.x + k * 0.30));
    a = max(a, -(abs(q.x + k * 0.30 + 0.27) - 0.007));
    float onSide = smoothstep(0.42, 0.52, abs(l.z));
    glass = fill(min(a, b)) * onSide;
    float front = roundRect(vec2(q.z, q.y), vec2(0.0, 0.565), vec2(0.232, 0.118), 0.05);
    front = max(front, -(abs(abs(q.z) - 0.085) - 0.006));
    glass = max(glass, fill(front) * (1.0 - onSide) * step(0.22, q.x) * step(0.12, l.x));
  } else if (vPaint == 2) {
    // Teak planks with dark caulking
    float z = q.z / 0.030, id = floor(z), f = abs(fract(z) - 0.5);
    float line = clamp((f - 0.44) / max(fwidth(z), 0.03) + 0.5, 0.0, 1.0) * clamp(1.6 - fwidth(z) * 2.2, 0.0, 1.0);
    float grain = textureLod(uNoise, vec2(q.x * 0.35 + id * 0.37, q.z * 3.0), 0.0).b;
    float tone = fract(sin(id * 12.9898) * 43758.5453);
    c = mix(vec3(0.44, 0.245, 0.120), vec3(0.58, 0.350, 0.185), 0.35 * tone + 0.65 * grain);
    c = mix(c, vec3(0.05, 0.035, 0.025), line * 0.75);
    rough = 0.62; coat = 0.0;
  } else if (vPaint == 3) {
    c = vec3(0.60, 0.405, 0.240) * (0.92 + 0.16 * textureLod(uNoise, q.xz * 1.7, 0.0).b);
    rough = 0.78; coat = 0.0;
  } else if (vPaint == 4) glass = 1.0;
  else if (vPaint == 5) { c = vec3(0.78, 0.80, 0.81); rough = 0.2; metal = 0.45; coat = 0.0; }
  else if (vPaint == 6) { c = vec3(0.74, 0.745, 0.735); rough = 0.6; coat = 0.0; }
  else if (vPaint == 7) { c = vec3(0.045, 0.05, 0.055); rough = 0.5; coat = 0.2; }
  else if (vPaint == 8) { c = vec3(0.86, 0.13, 0.055); rough = 0.85; coat = 0.0; }
  c = mix(c, vec3(0.010, 0.018, 0.022), glass);
  rough = mix(rough, 0.05, glass);
  coat = max(coat, glass);

  // Openness: how quickly the hull recedes along the normal
  float open = 1.0;
  if (uBoatOn > 0.5) {
    float a1 = clamp((boatDistance(q + l * 0.05) + 0.012) / 0.05, 0.0, 1.0);
    float a2 = clamp((boatDistance(q + l * 0.14) + 0.012) / 0.14, 0.0, 1.0);
    float a3 = clamp((boatDistance(q + l * 0.30) + 0.012) / 0.30, 0.0, 1.0);
    open = mix(0.30, 1.0, a1 * 0.3 + a2 * 0.35 + a3 * 0.35);
  }
  float sun = sunAt(vP, n, min(length(dFdx(vP)), length(dFdy(vP)))), nl = max(dot(n, uSun), 0.0);
  float high = max(q.y, 0.0);
  // Light coming back up from the water, with the caustics dancing in it
  vec2 cu = vP.xz / SIDE + 0.5 + n.xz * 0.05;
  float dance = textureLod(uCaustic, clamp(cu + vec2(0.13, -0.11), 0.05, 0.95), 1.5).r;
  vec3 bounce = uBounce * (0.5 - 0.5 * n.y) * (0.35 + 0.55 * min(dance, 4.0) * exp(-high * 3.0)) * mix(1.0, 0.45, smoothstep(0.0, 1.0, high));
  vec3 light = uSunColor * nl * sun + skyLight(n) * open + bounce * 2.0;
  vec3 col = c * (1.0 - metal) * light * 0.80;

  // Reflections
  vec3 r = reflect(-v, n), rw = uToWorld * r;
  vec3 seen = rw.y > 0.0 ? skyMirror(r) : mix(uPool[0], uPool[1], exp(rw.y * 6.0));
  float nv = clamp(dot(n, v), 0.0, 1.0), fr = 0.04 + 0.96 * pow(1.0 - nv, 5.0);
  col += seen * open * (coat * fr * (1.0 - rough * 0.6) + metal * c * 0.95);
  float gl = glint(n, v, uSun, max(rough, 0.09));
  col += uSunColor * sun * gl * (mix(0.04, 0.10, coat) + metal * 0.7) * 2.2;
  // Cabin lights at night
  col += vec3(1.0, 0.62, 0.28) * glass * uNight * (0.5 + 0.5 * step(0.3, q.y)) * 1.4;
  o = vec4(min(col, vec3(12.0)), 1.0);
}`;

// ---------------------------------------------------------------------------
// Spray: drops stretched along their path, and soft puffs
// ---------------------------------------------------------------------------
export const SPRAY_VS = `${HEAD}
layout(location = 0) in vec4 aDrop;  // position, size
layout(location = 1) in vec4 aMove;  // velocity, opacity (above 1: a drop, below: a puff)
uniform mat4 uView;
uniform vec3 uCam;
uniform float uAhead;                // time since the drops were last moved
out vec2 vAt;
out float vAlpha, vSoft;
flat out vec3 vSide, vAlong, vBack;
void main() {
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
  vec3 at = aDrop.xyz + aMove.xyz * uAhead, v = normalize(uCam - at);
  vSoft = step(aMove.w, 1.0);
  float speed = length(aMove.xyz);
  vec3 along = vSoft > 0.5 || speed < 0.05 ? vec3(0.0, 1.0, 0.0) : aMove.xyz / speed;
  along = normalize(along - v * dot(along, v) + vec3(1e-4, 0.0, 0.0));
  vec3 side = cross(along, v);
  float far = length(uCam - at);
  float r = max(aDrop.w, 0.00055 * far); // never thinner than about a pixel
  vAlpha = min(aMove.w, 1.0) * min(1.0, aDrop.w / r);
  vec3 p = at + side * c.x * r + along * c.y * (r + (vSoft > 0.5 ? 0.0 : speed * 0.010));
  vAt = c;
  vSide = side;
  vAlong = along;
  vBack = v;
  gl_Position = uView * vec4(p, 1.0);
}`;
export const SPRAY_FS = `${HEAD}
in vec2 vAt;
in float vAlpha, vSoft;
flat in vec3 vSide, vAlong, vBack;
out vec4 o;
${LIGHT}
void main() {
  float d = dot(vAt, vAt), a;
  float near = smoothstep(0.45, 0.18, length(vec2(dFdx(vAt.x), dFdy(vAt.x)))); // from 2 to 5 pixels in radius
  if (d > 1.0) discard;
  vec3 c = uSunColor * 0.42 + uSkyUp * 0.75;
  if (vSoft > 0.5) a = (1.0 - d) * (1.0 - d);
  else {
    // Far off a drop is a white speck. Close by it is clear, with a bright rim, a spark of sun on top
    // and the sunlight that it gathers on the far side
    float up = sqrt(1.0 - d), rim = 1.0 - up;
    vec3 n = vSide * vAt.x + vAlong * vAt.y + vBack * up;
    float spark = 3.0 * pow(max(dot(n, normalize(vBack + uSun)), 0.0), 40.0) + 0.7 * pow(max(0.2 - dot(n, uSun), 0.0), 2.0);
    a = smoothstep(1.0, mix(0.45, 0.8, near), d);
    float clear = a * (0.20 + 0.65 * smoothstep(0.1, 0.8, rim));
    o = vec4(mix(c * a * 0.92, uSkyUp * 1.25 * clear + uSunColor * spark * a, near), mix(a * 0.92, clamp(clear + spark * a, 0.0, 1.0), near)) * vAlpha;
    return;
  }
  a *= vAlpha;
  o = vec4(c * a, a);
}`;

// ---------------------------------------------------------------------------
// The backdrop: a seamless studio sweep, with the block's shadow on the floor
// ---------------------------------------------------------------------------
export const BACKDROP_FS = `${HEAD}
in vec2 vUV;
out vec4 o;
uniform mat4 uUnproject;         // clip to block space
uniform vec3 uCam, uSun, uUp;
uniform vec3 uBackLight, uBackMid, uBackDark, uShadowTint;
uniform float uAspect, uBase, uFloorAt; // uFloorAt: height of the floor of the room
float boxShadow(vec3 ro, vec3 rd, vec3 r, float k) {
  // The part of the ray between underside and top, seen from above: how far does it pass from the square?
  float t0 = max((-r.y - ro.y) / rd.y, 0.0), t1 = (r.y - ro.y) / rd.y;
  vec2 a = ro.xz + rd.xz * t0, b = ro.xz + rd.xz * t1, m = 0.5 * (a + b), d = normalize(rd.xz + 1e-5);
  vec2 s = abs(m) - 0.5 * abs(b - a) - r.xz;
  float miss = max(max(s.x, s.y), abs(m.x * d.y - m.y * d.x) - dot(r.xz, abs(d.yx)));
  return smoothstep(-1.0, 1.0, miss * k * 1.8);
}
void main() {
  vec4 f = uUnproject * vec4(vUV * 2.0 - 1.0, 1.0, 1.0);
  vec3 rd = normalize(f.xyz / f.w - uCam);
  vec2 s = (vUV - vec2(0.86, 0.88)) * vec2(min(uAspect, 1.6), 1.0);
  float t = length(s * vec2(0.8, 1.0));
  vec3 c = mix(uBackLight, uBackMid, smoothstep(0.0, 0.75, t));
  c = mix(c, uBackDark, smoothstep(0.5, 1.65, t));
  float down = -dot(rd, uUp);
  if (down > 0.0) {
    float d = (dot(uCam, uUp) - uFloorAt) / down;
    vec3 g = uCam + rd * d;
    vec3 mid = vec3(0.0, uBase * 0.5, 0.0);
    vec3 r = vec3(HALF, -uBase * 0.5, HALF);
    float sh = 0.0;
    // A few sun directions give the shadow a soft edge that widens with distance
    for (int i = 0; i < 6; i++) {
      float a = float(i) * 1.0472;
      vec3 l = normalize(uSun + 0.13 * vec3(cos(a), 0.0, sin(a)));
      sh += 1.0 - boxShadow(g - mid, l, r, 0.55);
    }
    sh /= 6.0;
    vec2 e = max(abs((g - mid).xz) - HALF, 0.0);
    float contact = exp(-dot(e, e) * 0.16) * 0.55;
    float amount = clamp(max(sh * 0.86, contact), 0.0, 1.0) * exp(-0.012 * max(d - 40.0, 0.0));
    c = mix(c, c * uShadowTint, amount);
  }
  o = vec4(c, 1.0);
}`;

// ---------------------------------------------------------------------------
// After the scene: glow, tone curve, dither
// ---------------------------------------------------------------------------
export const DOWN_FS = `${HEAD}
in vec2 vUV;
out vec4 o;
uniform sampler2D uTex;
uniform float uCut;
void main() {
  vec2 e = 1.0 / vec2(textureSize(uTex, 0));
  vec3 c = textureLod(uTex, vUV + e * vec2(-1, -1), 0.0).rgb + textureLod(uTex, vUV + e * vec2(1, -1), 0.0).rgb
         + textureLod(uTex, vUV + e * vec2(-1, 1), 0.0).rgb + textureLod(uTex, vUV + e * vec2(1, 1), 0.0).rgb;
  c *= 0.25;
  float l = max(c.r, max(c.g, c.b));
  o = vec4(uCut > 0.0 ? c * smoothstep(uCut, uCut + 1.2, l) : c, 1.0);
}`;
export const UP_FS = `${HEAD}
in vec2 vUV;
out vec4 o;
uniform sampler2D uTex;
void main() {
  vec2 e = 1.0 / vec2(textureSize(uTex, 0));
  vec3 c = vec3(0.0);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++)
    c += textureLod(uTex, vUV + e * vec2(x, y), 0.0).rgb * float((2 - abs(x)) * (2 - abs(y)));
  o = vec4(c / 16.0, 1.0);
}`;
export const FINISH_FS = `${HEAD}
in vec2 vUV;
out vec4 o;
uniform sampler2D uScene, uBloom, uOld;
uniform float uExposure, uFrame, uFade; // uFade: how much still shows of the cube that was there before
vec3 curve(vec3 c) { // keeps colours as they are and only rolls off the highlights (Khronos PBR Neutral)
  float x = min(c.r, min(c.g, c.b)), off = x < 0.08 ? x - 6.25 * x * x : 0.04;
  c -= off;
  float peak = max(c.r, max(c.g, c.b)), start = 0.76;
  if (peak < start) return c;
  float d = 1.0 - start, top = 1.0 - d * d / (peak + d - start);
  c *= top / peak;
  return mix(c, vec3(top), 1.0 - 1.0 / (0.15 * (peak - top) + 1.0));
}
void main() {
  vec3 c = textureLod(uScene, vUV, 0.0).rgb + textureLod(uBloom, vUV, 0.0).rgb * 0.10;
  c = curve(max(c * uExposure, 0.0));
  c = mix(c * 12.92, 1.055 * pow(max(c, 1e-5), vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c));
  if (uFade > 0.0) c = mix(c, textureLod(uOld, vUV, 0.0).rgb, uFade);
  uvec3 u = uvec3(gl_FragCoord.xy, uFrame) * uvec3(1597334677u, 3812015801u, 2798796415u);
  uint h = (u.x ^ u.y ^ u.z) * 1597334677u;
  h ^= h >> 16u;
  float n = float(h & 0xffffu) / 65535.0 + float((h * 2246822519u) >> 16u) / 65535.0;
  o = vec4(c + (n - 1.0) / 255.0, 1.0);
}`;
