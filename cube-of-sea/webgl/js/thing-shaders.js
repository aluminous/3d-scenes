// GLSL for the things in and on the water: corals, animals, ice. See things.js for the numbers that place them.
//
// The same model is drawn several ways: straight, as its reflection in the water, from the sun for shadows, and as it
// looks through a flat water surface. For the last one every corner is put where the light from it leaves the water,
// which Snell's law gives. The water shader then looks these pictures up through the real, moving surface.

import { HEAD, LIGHT, SHADOW, UNDER } from './shaders.js';

const INDEX = '1.333';

export const THING_VS = `${HEAD}
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aPaint;  // square root of the colour, and openness
layout(location = 3) in vec4 aRig;    // how it moves with its joints or its spine
layout(location = 4) in vec4 iA;
layout(location = 5) in vec4 iB;
layout(location = 6) in vec4 iC;
layout(location = 7) in vec4 iD;
layout(location = 8) in vec4 iE;
uniform mat4 uView;
uniform vec3 uCam;
uniform int uVia;                     // 0 straight, 1 through the water surface or cut face uPlane, 2 mirrored by the water
uniform vec4 uPlane;
uniform int uRig;                     // 0 stands still, 1 solid with joints, 2 has a spine
uniform vec3 uPivot[4], uAxis[4];
uniform vec2 uWave;                   // how far along its swing the tail lags behind the head, and 0 up and down or 1 sideways
uniform float uTime, uSway;
uniform sampler2D uShift;
out vec3 vP, vN, vQ, vOn;
out vec4 vPaint;
out float vFar;
flat out vec4 vOwn;                   // iE: whatever makes this copy different
const float FAR = 26.0;

vec3 turned(vec3 q, vec3 k, float a) {
  float c = cos(a), s = sin(a);
  return q * c + cross(k, q) * s + k * dot(k, q) * (1.0 - c);
}
vec3 spine(float s) { // a smooth curve through four points, at 0, 1/3, 2/3 and 1 of the way from nose to tail
  float a = s * 3.0;
  return iA.xyz * (-(a - 1.0) * (a - 2.0) * (a - 3.0) / 6.0) + iB.xyz * (a * (a - 2.0) * (a - 3.0) / 2.0)
       + iC.xyz * (-a * (a - 1.0) * (a - 3.0) / 2.0) + iD.xyz * (a * (a - 1.0) * (a - 2.0) / 6.0);
}
float beat(float s) { // the stroke of the tail: least at the shoulders
  float e = (s - 0.27) / 0.73;
  return iB.w * e * e * sin(iA.w - uWave.x * s);
}
void pose(out vec3 p, out vec3 n) {
  if (uRig == 0) {
    p = aPos;
    n = aNormal;
    if (aRig.x > 0.0) { // soft: goes to and fro with the water
      vec2 swell = p.y > 0.3 ? vec2(0.0) : textureLod(uShift, p.xz / SIDE + 0.5, 0.0).xy * exp(0.45 * p.y); // or only with the wind
      vec2 lean = swell + 0.10 * vec2(sin(uTime * 0.82938 + p.x * 1.3 + aRig.y * 6.0), cos(uTime * 0.71 + p.z * 1.5 + aRig.y * 9.0));
      lean *= uSway * aRig.x;
      p.xz += lean;
      p.y -= dot(lean, lean) * 0.9;
    }
  } else if (uRig == 1) {
    vec3 q = aPos, m = aNormal;
    int j = int(aRig.x + 0.5) - 1;
    if (j >= 0) {
      float a = iD[j] * aRig.y;
      q = uPivot[j] + turned(q - uPivot[j], uAxis[j], a);
      m = turned(m, uAxis[j], a);
    }
    p = iA.xyz * q.x + iB.xyz * q.y + iC.xyz * q.z + vec3(iA.w, iB.w, iC.w);
    n = normalize(iA.xyz * m.x + iB.xyz * m.y + iC.xyz * m.z);
  } else {
    // aRig: where along the spine it is attached, how far out on a fin, height and side of the root of that fin
    float s = aRig.x, size = iE.w;
    vec3 q = aPos, m = aNormal, up = iE.xyz;
    if (aRig.y > 0.0) {
      float a = iC.w * sign(aRig.w) * smoothstep(0.0, 0.35, aRig.y);
      vec3 root = vec3(0.0, aRig.zw);
      q = root + turned(q - root, vec3(1.0, 0.0, 0.0), -a);
      m = turned(m, vec3(1.0, 0.0, 0.0), -a);
    }
    vec3 t0 = normalize(spine(max(s - 0.05, 0.0)) - spine(min(s + 0.05, 1.0)));
    vec3 side = normalize(cross(t0, up));
    vec3 along = uWave.y > 0.5 ? side : cross(side, t0);
    float a = max(s - 0.02, 0.0), b = min(s + 0.02, 1.0);
    vec3 t = normalize(spine(a) + along * beat(a) - spine(b) - along * beat(b));
    side = normalize(side - t * dot(side, t));
    up = cross(side, t);
    p = spine(s) + along * beat(s) + (t * (q.x - 0.5 + s) + up * q.y + side * q.z) * size;
    n = normalize(t * m.x + up * m.y + side * m.z);
  }
}
void main() {
  vec3 p, n;
  pose(p, n);
  vP = p;
  vN = n;
  vQ = aPos;
  vPaint = vec4(aPaint.rgb * aPaint.rgb, aPaint.a);
  vOwn = uRig == 0 ? aRig : uRig == 2 ? vec4(iD.w, iA.w, iB.w, iE.w) : iE;
  vFar = 0.0;
  vOn = p;
  if (uVia == 0) {
    gl_Position = uView * vec4(p, 1.0);
    return;
  }
  if (uVia == 2) {
    p.y = -p.y;
    vOn = uCam + (p - uCam) * (uCam.y / (uCam.y - p.y));
    vFar = distance(p, vOn) * (p.y < 0.0 ? 1.0 : -1.0);
    gl_Position = uView * vec4(p, 1.0);
  } else {
    // Where on the plane does the light from here pass on its way to the eye?
    float hc = dot(uPlane.xyz, uCam) - uPlane.w, hp = uPlane.w - dot(uPlane.xyz, p);
    vec3 foot = uCam - uPlane.xyz * hc, to = p + uPlane.xyz * hp - foot;
    float D = max(length(to), 1e-5), x;
    if (hp <= 0.0) x = D * hc / max(hc + hp, 0.05); // not in the water at all: a straight line
    else {
      x = D * hc / (hc + hp / ${INDEX});
      for (int i = 0; i < 3; i++) {
        float u = D - x, a = sqrt(x * x + hc * hc), b = sqrt(u * u + hp * hp);
        float f = x / a - ${INDEX} * u / b, g = hc * hc / (a * a * a) + ${INDEX} * hp * hp / (b * b * b);
        x = clamp(x - f / g, 0.0, D);
      }
    }
    vOn = foot + to * (x / D);
    vFar = distance(p, vOn) * (hp < 0.0 ? -1.0 : 1.0);
    gl_Position = uView * vec4(vOn, 1.0);
  }
  gl_Position.z = (2.0 * (vFar + 1.5) / FAR - 1.0) * gl_Position.w; // nearest first, counted from the surface
}`;

export const THING_DEPTH_FS = `${HEAD}
in vec3 vP;
uniform sampler2D uSurf;
uniform int uWater; // 1 for the shadows under water, which only what is in the water casts
void main() {
  float over = vP.y - textureLod(uSurf, clamp(vP.xz / SIDE + 0.5, 0.0, 1.0), 0.0).x;
  if (uWater == 1 ? over > 0.03 : over < -0.12) discard;
}`;

// What the surface of each thing is like. uSkin: 0 plain, 1 whale, 2 coral, 3 ice, 4 snow and feathers, 5 bubble, 6 fish
const SKIN = `
uniform int uSkin;
uniform sampler2D uNoise;
uniform vec3 uGloss;             // strength and roughness of its shine, and how much light comes through it
float lodOf(vec2 a, vec2 b, float size) { return max(0.5 * log2(max(max(dot(a, a), dot(b, b)), 1e-12)) + log2(size), 0.0); }
// The noise laid on from three sides, so that it does not stretch
vec4 wrap(vec3 q, vec3 n, float scale, float soft) {
  vec3 w = abs(n) + 0.02;
  w *= w * w;
  w /= w.x + w.y + w.z;
  vec3 dx = dFdx(q) * scale, dy = dFdy(q) * scale;
  float lod = lodOf(vec2(length(dx), 0.0), vec2(length(dy), 0.0), 1024.0) + soft;
  return textureLod(uNoise, q.zy * scale, lod) * w.x + textureLod(uNoise, q.xz * scale, lod) * w.y + textureLod(uNoise, q.xy * scale, lod) * w.z;
}
// Tilts the normal by a relief in block units: either its height at every pixel, or its slope along some coordinate
vec3 tilt(vec3 n, float hx, float hy) {
  vec3 px = dFdx(vP), py = dFdy(vP), a = cross(py, n), b = cross(n, px);
  float d = dot(px, a);
  return normalize(abs(d) * n - sign(d) * (hx * a + hy * b) + 1e-9 * n);
}
vec3 bump(vec3 n, float h) { return tilt(n, dFdx(h), dFdy(h)); }
vec3 bump(vec3 n, float at, float slope) { return tilt(n, slope * dFdx(at), slope * dFdy(at)); }
// The web of cells on the side that faces its way the most, and its slope along the axes. Only for what stands still
float cells(vec3 q, vec3 n, float scale, out vec3 slope) {
  vec3 a = abs(n), dx = dFdx(q) * scale, dy = dFdy(q) * scale;
  float lod = lodOf(vec2(length(dx), 0.0), vec2(length(dy), 0.0), 1024.0), e = exp2(max(lod, 0.5)) / 1024.0;
  bool top = a.y > max(a.x, a.z), side = a.x > a.z;
  vec2 at = (top ? q.xz : side ? q.zy : q.xy) * scale;
  float h = textureLod(uNoise, at, lod).r;
  vec2 d = (vec2(textureLod(uNoise, at + vec2(e, 0.0), lod).r, textureLod(uNoise, at + vec2(0.0, e), lod).r) - h) / e * scale;
  slope = top ? vec3(d.x, 0.0, d.y) : side ? vec3(0.0, d.y, d.x) : vec3(d, 0.0);
  return h;
}
// Reef fish, in the order of WHO in fish.js: back, belly, fins
const vec3 FISH[27] = vec3[27](
  vec3(0.03, 0.42, 0.50), vec3(0.42, 0.88, 0.80), vec3(0.10, 0.50, 0.62),  vec3(0.95, 0.26, 0.05), vec3(1.00, 0.56, 0.26), vec3(0.90, 0.18, 0.34),
  vec3(0.92, 0.20, 0.01), vec3(1.00, 0.36, 0.05), vec3(0.96, 0.25, 0.02),  vec3(1.00, 0.70, 0.01), vec3(1.00, 0.82, 0.06), vec3(1.00, 0.62, 0.01),
  vec3(0.01, 0.07, 0.72), vec3(0.03, 0.16, 0.90), vec3(0.01, 0.05, 0.55),  vec3(1.00, 0.72, 0.10), vec3(0.95, 0.95, 0.88), vec3(1.00, 0.66, 0.02),
  vec3(0.62, 0.66, 0.18), vec3(0.78, 0.86, 0.84), vec3(0.40, 0.46, 0.44),  vec3(0.02, 0.52, 0.50), vec3(0.16, 0.76, 0.56), vec3(0.75, 0.22, 0.45),
  vec3(0.05, 0.16, 0.24), vec3(0.82, 0.88, 0.90), vec3(0.45, 0.55, 0.60));
float stripe(float x, float at, float wide, float px) { return smoothstep(wide + px, wide - px, abs(x - at)); }
void fishSkin(inout vec3 c, inout vec3 gloss) {
  // The paint tells the parts: red is how far out on a fin, green how high on the body
  int who = int(vOwn.x + 0.5);
  float s = 0.5 - vQ.x, high = c.g, fin = smoothstep(0.10, 0.22, c.r), px = 0.7 * fwidth(s), y = vQ.y;
  bool tail = c.b > 0.5;
  vec3 back = FISH[who * 3], belly = FISH[who * 3 + 1], black = vec3(0.012, 0.012, 0.018);
  vec3 k = mix(belly, back, smoothstep(0.30, 0.78, high));
  if (who == 0) k *= 0.85 + 0.3 * smoothstep(0.2, 0.5, abs(fract(s * 14.0 + y * 6.0) - 0.5) * 2.0);
  k = mix(k, FISH[who * 3 + 2] * (0.75 + 0.35 * sin(c.r * 40.0) * smoothstep(0.03, 0.0, px)), fin);
  if (who == 1) k = mix(k, vec3(1.0, 0.72, 0.10), tail ? smoothstep(0.3, 0.9, c.r) : 0.0);
  if (who == 2) { // clownfish: three white bands with black edges
    float white = 0.0, dark = 0.0;
    vec3 at = vec3(0.265 + 0.25 * y * y, 0.52 - 0.05 * cos(y * 14.0), 0.80), wide = vec3(0.045, 0.050, 0.030);
    for (int i = 0; i < 3; i++) { white = max(white, stripe(s, at[i], wide[i], px)); dark = max(dark, stripe(s, at[i], wide[i] + 0.018, px)); }
    dark = max(dark, fin * smoothstep(0.80, 0.92, c.r));
    k = mix(mix(k, black, dark), vec3(0.95), white);
  } else if (who == 3) k = mix(k, vec3(1.0), stripe(s, 0.79, 0.022, px) * stripe(y, 0.0, 0.012, px));
  else if (who == 4) { // blue tang: a black palette on its side, and a yellow tail
    float ring = abs(length(vec2((s - 0.50) * 1.0, (y - 0.045) * 1.9)) - 0.215);
    k = mix(k, black, smoothstep(0.050 + px, 0.050 - px, ring) * smoothstep(-0.10, -0.02, y) * (1.0 - fin));
    k = mix(k, vec3(1.0, 0.66, 0.02), smoothstep(0.80, 0.86, s) * (1.0 - 0.9 * smoothstep(0.75, 0.95, abs(high * 2.0 - 1.0) * float(tail))));
  } else if (who == 5) { // butterflyfish: fine lines, and a band that hides the eye
    float line = fwidth(s * 42.0 + y * 34.0);
    k = mix(k, k * 0.55, smoothstep(0.35, 0.75, sin(s * 42.0 + y * 34.0)) * smoothstep(2.0, 0.8, line) * (1.0 - fin) * 0.6);
    k = mix(k, black, stripe(s + 0.12 * y, 0.135, 0.022, px));
    k = mix(k, black, stripe(s, 0.80, 0.014, px));
  } else if (who == 6) for (int i = 0; i < 5; i++) k = mix(k, vec3(0.02, 0.03, 0.05), stripe(s, 0.235 + 0.128 * float(i), 0.024, px) * smoothstep(0.10, 0.3, high) * (1.0 - fin));
  else if (who == 7) { // parrotfish: scales edged with pink
    vec2 g = vec2(s * 30.0, y * 34.0);
    g.x += 0.5 * mod(floor(g.y), 2.0);
    float edge = smoothstep(0.30, 0.52, length(fract(g) - 0.5)) * smoothstep(0.045, 0.012, px);
    k = mix(k, vec3(0.80, 0.24, 0.42), edge * 0.65 * (1.0 - fin) * smoothstep(0.16, 0.24, s));
    k = mix(k, vec3(0.85, 0.30, 0.45), stripe(y, -0.045 + 0.10 * s, 0.010, px) * smoothstep(0.22, 0.12, s));
  }
  vec2 e = who == 5 || who == 4 || who == 3 ? vec2(0.128, 0.040) : who == 2 || who == 7 ? vec2(0.110, 0.045) : vec2(0.115, 0.028);
  float eye = length(vec2(s, y) - e), size = who == 7 ? 0.017 : 0.026;
  k = mix(k, who == 5 ? black : vec3(0.95, 0.85, 0.55), smoothstep(size + px, size - px, eye) * (1.0 - fin));
  c = mix(k, black, smoothstep(size * 0.68 + px, size * 0.68 - px, eye) * (1.0 - fin));
  gloss.x *= 1.0 - 0.7 * fin;
  gloss.z = mix(gloss.z, 0.55, fin); // light comes through the fins
}
void skin(inout vec3 c, inout vec3 n, inout float open, inout vec3 gloss) {
  if (uSkin == 0) return;
  vec3 m = normalize(cross(dFdx(vQ), dFdy(vQ)) + 1e-12); // the way the model faces here
  if (uSkin == 1) { // humpback
    float s = 0.5 - vQ.x, side = abs(vQ.z), size = vOwn.w;
    vec4 t = wrap(vQ, m, 1.7, 0.0), f = wrap(vQ, m, 5.3, 0.0);
    c *= 0.62 + 0.76 * t.b;
    c += vec3(0.20, 0.22, 0.22) * smoothstep(0.66, 0.80, f.a) * 0.45; // scars and barnacles
    float jaw = vQ.y + 1.35 * s * s, body = smoothstep(0.125, 0.105, side), px = fwidth(vQ.y); // height above the mouth; and not on the flippers
    float line = smoothstep(0.0050 + px, 0.0010, abs(jaw)) * smoothstep(0.205, 0.195, s) * body * smoothstep(0.012, 0.003, px);
    // Pleats from the chin to the navel
    float a = atan(side, 0.012 - vQ.y) * 9.5, wide = fwidth(a), dip = abs(sin(a)), pleat = pow(dip + 0.4 * min(wide, 1.0), 0.5);
    float on = smoothstep(0.015, 0.05, s) * smoothstep(0.56, 0.44, s) * smoothstep(-0.004, -0.016, s < 0.2 ? jaw : vQ.y + mix(0.054, 0.034, (s - 0.2) / 0.36)) * body * smoothstep(1.4, 0.5, wide);
    n = bump(n, a, size * 0.0030 * on * sign(sin(a)) * cos(a) / max(sqrt(dip), 0.35));
    n = bump(n, vQ.y, 0.55 * line * sign(jaw) * smoothstep(0.0, 0.002, abs(jaw)));
    n = bump(n, size * 0.0005 * f.a);
    c *= 1.0 - on * 0.72 * (1.0 - min(pleat, 1.0)) - 0.75 * line;
    float eye = length(vec2(s - 0.207, (vQ.y + 0.036) * 1.3)) + 9.0 * step(0.13, side);
    c = mix(c, vec3(0.006), smoothstep(0.0075, 0.005, eye));
    gloss.x *= 1.0 - 0.4 * on;
  } else if (uSkin == 2) { // corals and palms; vOwn.z: the pattern, see corals.js, and vOwn.w: how fine it is
    int kind = int(vOwn.z + 0.5);
    vec3 q = vQ * vOwn.w;
    c *= 0.74 + 0.52 * wrap(q, m, 0.45, 0.0).b;
    vec3 slope;
    if (kind == 0) { // little cups all over
      float r = cells(q, m, 2.3, slope), t = clamp((r - 0.02) / 0.43, 0.0, 1.0);
      n = normalize(n - 0.0085 * 14.0 * t * (1.0 - t) * slope);
      c *= 0.70 + 0.42 * t * t * (3.0 - 2.0 * t);
    } else if (kind == 1) { // the winding furrows of a brain coral
      float a = 6.2832 * (dot(q, vec3(0.62, 0.35, 0.70)) * 15.0 + 6.5 * wrap(q, m, 0.9, 0.0).b), see = smoothstep(3.0, 1.2, fwidth(a));
      n = bump(n, a, 0.0045 * cos(a) * see);
      c *= mix(0.42, 1.22, 0.5 + 0.5 * sin(a) * see);
    } else if (kind == 2) { // cups with thick walls
      float r = cells(q, m, 1.25, slope), t = clamp((r - 0.10) / 0.32, 0.0, 1.0);
      n = normalize(n + 0.0095 * 18.0 * t * (1.0 - t) * slope);
      c *= mix(1.25, 0.42, t * t * (3.0 - 2.0 * t));
    } else if (kind == 3) {
      c *= 0.80 + 0.40 * wrap(q, m, 1.6, 0.0).a;
    } else if (kind == 6) {
      float ring = sin(vQ.y * 95.0 + 5.0 * wrap(q, m, 0.8, 0.0).b);
      c *= 0.88 + 0.18 * ring * smoothstep(3.0, 1.0, fwidth(vQ.y * 95.0));
    }
  } else if (uSkin == 6) fishSkin(c, gloss);
  else if (uSkin == 3) { // ice; vOwn.x is its size, so that the grain is as fine on a big piece as on a small one
    vec3 q = vQ * vOwn.x + vOwn.y;
    vec4 t = wrap(q, m, 0.12, 0.0), f = wrap(q, m, 0.50, 0.0);
    float snow = smoothstep(0.60, 0.88, n.y) * smoothstep(-0.05, 0.03, vP.y);
    n = bump(n, (0.045 * t.b + 0.016 * f.b) * mix(1.0, 0.45, snow));
    c *= mix(0.74 + 0.52 * t.b, 1.0, 0.7 * snow);
    float crack = smoothstep(0.050, 0.008, t.r) * (1.0 - snow);
    c = mix(c, vec3(0.24, 0.58, 0.72), 0.45 * crack);
    gloss.x *= mix(1.0, 0.25, snow);
    gloss.y = mix(gloss.y, 0.5, snow);
  }
}`;

const THING_IN = `
in vec3 vP, vN, vQ, vOn;
in vec4 vPaint;
in float vFar;
flat in vec4 vOwn;
uniform vec3 uCam;
uniform sampler2D uSurf;
uniform vec3 uBounce;
float overWater(vec3 p) { return p.y - textureLod(uSurf, p.xz / SIDE + 0.5, 0.0).x; }`;

/** Under water. The water shader adds the haze in front and the shine of the surface. */
export const THING_WATER_FS = `${HEAD}
${THING_IN}
uniform float uEdge;                 // the view ends at the edge of the cut face
layout(location = 0) out vec4 oColour;
layout(location = 1) out vec4 oFar;  // distance and cover
${LIGHT}
${SHADOW}
${UNDER}
${SKIN}
void main() {
  if (max(abs(vOn.x), abs(vOn.z)) > uEdge || max(abs(vP.x), abs(vP.z)) > HALF + 0.002 || overWater(vP) > 0.015) discard;
  vec3 v = normalize(vOn - vP), n = normalize(vN), c = vPaint.rgb, gloss = uGloss;
  if (!gl_FrontFacing) n = -n;
  float open = vPaint.a;
  skin(c, n, open, gloss);
  float d = max(-vP.y, 0.0);
  vec3 k = uAbsorb + uScatter;
  float nl = dot(n, -uRay);
  vec3 sun = uTop * exp(-k * d / -uRay.y) * caustic(vP, 0.7) * sunkAt(vP + n * 0.03, 0.0025);
  vec3 light = sun * (max(nl, 0.0) + gloss.z * (0.35 + 0.65 * max(-nl, 0.0)));
  vec2 a = across(vP);
  light += uAcross * exp(-k * a.y) * a.x * max(dot(n, -uRayX), 0.0);
  light += ambient(vP) * open * (0.66 + 0.34 * n.y);
  light += uBounce * open * exp(-k * d) * (0.35 + 0.65 * min(caustic(vP + vec3(0.0, -0.6, 0.0), 3.0), 2.0)) * (0.5 - 0.5 * n.y);
  vec3 col = c * light;
  col += sun * gloss.x * pow(max(dot(n, normalize(v - uRay)), 0.0), 2.0 / (gloss.y * gloss.y)) * 0.6;
  oColour = vec4(min(col, vec3(8.0)), 1.0);
  oFar = vec4(vFar, 1.0, 0.0, 0.0);
}`;

/** Above the water, seen straight or in its reflection. */
export const THING_AIR_FS = `${HEAD}
${THING_IN}
uniform int uVia;
uniform sampler2D uCaustic;
layout(location = 0) out vec4 oColour;
layout(location = 1) out vec4 oFar;
${LIGHT}
${SHADOW}
${SKIN}
void main() {
  float over = overWater(vP);
  if (over < (uVia == 2 ? -0.01 : -0.06)) discard;
  vec3 eye = uVia == 2 ? vec3(uCam.x, -uCam.y, uCam.z) : uCam;
  vec3 v = normalize(eye - vP), n = normalize(vN), c = vPaint.rgb, gloss = uGloss;
  if (gl_FrontFacing == (uVia == 2)) n = -n; // a mirror turns things inside out
  float open = vPaint.a;
  skin(c, n, open, gloss);
  float pixel = min(length(dFdx(vP)), length(dFdy(vP))), sun = sunAt(vP, n, pixel), nl = dot(n, uSun);
  float dance = textureLod(uCaustic, clamp(vP.xz / SIDE + 0.5 + n.xz * 0.04, 0.04, 0.96), 1.5).r;
  vec3 light = uSunColor * sun * (max(nl, 0.0) + gloss.z * (0.30 + 0.45 * max(-nl, 0.0))) + skyLight(n) * open;
  light += uBounce * 2.0 * open * (0.5 - 0.5 * n.y) * (0.35 + 0.5 * min(dance, 4.0)) * exp(-2.0 * max(over, 0.0));
  vec3 col = c * light * 0.80;
  float nv = clamp(dot(n, v), 0.0, 1.0), fr = 0.03 + (0.97 - 0.7 * min(2.0 * gloss.y, 1.0)) * pow(1.0 - nv, 5.0);
  col += skyMirror(reflect(-v, n)) * fr * gloss.x * open;
  col += uSunColor * sun * glint(n, v, uSun, max(gloss.y, 0.08)) * gloss.x * 0.10;
  oColour = vec4(min(col, vec3(12.0)), 1.0);
  oFar = vec4(vFar, 1.0, 0.0, 0.0);
}`;
