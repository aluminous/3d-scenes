// ───────────────────────── surface shaders ─────────────────────────
// Every surface computes both looks. uWipe sweeps a circle across the map; inside it the new look applies.
const V3 = (...a) => new THREE.Vector3(...a);
const U = {
  uTime: { value: 0 }, uSun: { value: V3(0, 1, 0) }, uSunCol: { value: [V3(), V3()] }, uAmbS: { value: [V3(), V3()] }, uAmbG: { value: [V3(), V3()] }, uZen: { value: [V3(), V3()] }, uMid: { value: [V3(), V3()] }, uHor: { value: [V3(), V3()] }, uCloudSun: { value: [V3(), V3()] }, uCloudAmb: { value: [V3(), V3()] },
  uNight: { value: 0 }, uLit: { value: 0 }, uGlow: { value: 1 }, uFog: { value: new THREE.Vector2(1500, 5600) }, uWipe: { value: new THREE.Vector4(0, 0, 1e6, 0) }, uFrom: { value: 0 }, uTo: { value: 0 }, uSkyMode: { value: 0 }, uEnvMode: { value: 0 }, uView: { value: 0 }, uPom: { value: 520 },
  tAlb: { value: null }, tNor: { value: null }, tOrm: { value: null }, tN3: { value: null }, tHm: { value: null }, uHm: { value: new THREE.Vector4() }, tEnv: { value: null }, tCloudA: { value: null }, tCloudB: { value: null }, uCloudMix: { value: 0 }, uDrift: { value: 0 },
  tSh0: { value: null }, tSh1: { value: null }, uEye: { value: V3() }, uShade: { value: 0 }, uClock: { value: 0 }, uShM0: { value: new THREE.Matrix4() }, uShM1: { value: new THREE.Matrix4() }, uShT: { value: new THREE.Vector4(1, 1, 1, 1) }, tShore: { value: null }, uShore: { value: new THREE.Vector4(0, 0, 1e-4, 1e-4) }, uSea: { value: -5 }, tLamp: { value: null }, uShoreOn: { value: 0 }, uRelief: { value: new THREE.Vector4(5, 1e5, 0, 0) }, uBoats: { value: Array.from({ length: 8 }, () => new THREE.Vector4(1e5, 1e5, 0, 1)) }
};
const COMMON_FS = `
precision highp float; precision highp sampler2DArray; precision highp sampler3D; precision highp sampler2DShadow;
uniform float uTime, uLit, uFrom, uTo, uPom, uDrift, uShade; uniform int uView; uniform vec3 uAmbS[2], uAmbG[2]; uniform vec2 uFog; uniform vec4 uWipe, uHm, uShT;
uniform sampler2DArray tAlb, tNor, tOrm; uniform sampler3D tN3; uniform sampler2D tHm, tEnv, tShore, tLamp; uniform vec4 uShore, uRelief; uniform float uSea, uShoreOn; uniform sampler2DShadow tSh0, tSh1; uniform mat4 uShM0, uShM1;
${SKY_GLSL}
float hash1(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float modeAt(vec3 p, out float edge){ float d = length(p.xz - uWipe.xy) + p.y * .4 + 16. * sin(p.x * .021) * sin(p.z * .017); float k = 1. - smoothstep(uWipe.z - 14., uWipe.z, d); edge = uWipe.w * exp(-abs(d - uWipe.z) / 9.); return mix(uFrom, uTo, k); }
float pcf(sampler2DShadow t, vec3 c, float e){ float s = 0.; s += texture(t, c) * .2; for (int i = 0; i < 8; i++) { float a = float(i) * .7854 + .4; s += texture(t, vec3(c.xy + vec2(cos(a), sin(a)) * e * ((i & 1) == 0 ? 1.35 : .75), c.z)) * .1; } return s; }
float shadow(vec3 p, vec3 n){ float nl = clamp(dot(n, uSun), 0., 1.); vec4 a = uShM0 * vec4(p + n * uShT.x * (1. + 1.6 * (1. - nl)), 1.); vec2 e = abs(a.xy - .5); float w = smoothstep(.5, .45, max(e.x, e.y)); float s1 = 1., s0 = 1.;
  if (w < 1.) { vec4 b = uShM1 * vec4(p + n * uShT.y * (1. + 1.6 * (1. - nl)), 1.); vec2 f = abs(b.xy - .5); if (max(f.x, f.y) < .5) s1 = pcf(tSh1, b.xyz, uShT.w); } if (w > 0.) s0 = pcf(tSh0, a.xyz, uShT.z); return mix(s1, s0, w); }
float cloudShade(vec3 p){ vec2 q = (p.xz - uSun.xz / max(uSun.y, .2) * p.y) / 5200. + vec2(uTime * .0011, uTime * .0004); return 1. - .42 * smoothstep(.47, .62, textureLod(tN3, vec3(q, .5), 0.).r) * (1. - uNight); }
vec3 hmap(vec2 xz){ return textureLod(tHm, (xz - uHm.xy) * uHm.zw, 0.).rgb * 360.; }   // skyline, average building height, land height
vec2 shoreAt(vec2 xz){ return textureLod(tShore, (xz - uShore.xy) * uShore.zw, 0.).rg * vec2(330., 1.); }   // distance inland, natural shore
float canyon(vec3 p, vec3 n){ vec3 k = hmap(p.xz + n.xz * 14.); float b = k.g; float o = clamp((b * 1.15 - (p.y - k.b)) / (b + 9.), 0., 1.); return 1. - .68 * o * o * (1.2 - .2 * o) ; }
vec3 envAt(vec3 r, float rough){ vec2 u = vec2(fract(atan(r.x, -r.z) / 6.2831853), asin(clamp(r.y, -1., 1.)) / 3.14159 + .5); return textureLod(tEnv, u, rough * 6.).rgb; }
vec3 fog(vec3 c, vec3 p, vec3 v, float m){ float d = length(cameraPosition - p); float k = 1. - exp(-pow(max(d - uFog.x, 0.) / uFog.y, 1.25) * 1.9); vec3 dir = -v; dir.y = max(dir.y, .015); vec3 h = skyGrad(normalize(dir), m); return mix(c, h, clamp(k, 0., 1.)); }
float D_ggx(float nh, float r){ float a = r * r; a *= a; float d = nh * nh * (a - 1.) + 1.; return a / (3.14159 * d * d + 1e-5); }
float ln(float d, float w){ float a = fwidth(d) + 1e-4; return clamp((w - abs(d)) / a + .5, 0., 1.) * min(1., w * 2. / a); }`;

const CITY_VS = `
attribute vec4 aMat, aCol; varying vec3 vW, vN; varying vec2 vF; flat varying vec4 vM; varying vec4 vC; uniform float uTime;
#ifdef VEHICLE
attribute vec4 iA, iB, iCol; uniform float uNight;      // place and size; heading and lamps; paint
#endif
#ifdef WALKER
attribute vec4 iA, iB, iC, iD;                          // place and size; heading, stride, gait (-1 sits); top and skin; legs, hair and extras
vec2 turn(vec2 p, float a){ float c = cos(a), s = sin(a); return vec2(c * p.x - s * p.y, s * p.x + c * p.y); }
#endif
#ifdef TREE
attribute vec2 iTree;
#endif
#ifdef LEAF
attribute vec3 aOff; uniform vec3 uEye;
#endif
void main(){
  vec4 p = vec4(position, 1.); vec3 n = normal; vF = uv; vM = aMat; vC = aCol;
#ifdef VEHICLE
  vec3 t = normalize(iB.xyz), s = normalize(vec3(-t.z, 0., t.x)), u = cross(s, t); float st = floor(iB.w + .5), lamp = floor(aMat.w + .5);
  p.xyz = iA.xyz + (t * position.x + u * position.y + s * position.z) * iA.w * (lamp == 9. && st < 7.5 ? 0. : 1.); n = t * normal.x + u * normal.y + s * normal.z; if (aMat.y > .5) vC.rgb = iCol.rgb;
  if (lamp == 6.) vM.y = mod(st, 2.) * (1.5 + uNight) + uNight * 1.1; else if (lamp == 7. || lamp == 8.) vM.y = mod(floor(st / (lamp == 7. ? 2. : 4.)), 2.) * step(.5, fract(uTime * 1.4 + iCol.a)) * 2.6; else if (lamp == 9.) vM.y = .25 + uNight * 1.5; else if (lamp > 9.5) { float w = floor(st / 8.); vM.y = (lamp < 12.5 ? mod(floor(st / (lamp < 10.5 ? 1. : lamp < 11.5 ? 2. : 4.)), 2.) : lamp < 13.5 ? step(w, .5) : w > 1.5 ? step(.5, fract(uTime * 1.3)) : w) * (2.4 + 2.6 * uNight); }
#elif defined(WALKER)
  int part = int(aMat.y + .5), limb = int(aMat.w + .5), bits = int(iD.a * 255. + .5); float g = max(iB.w, 0.), sit = step(iB.w, -.5), ph = iB.z; vec3 q = position, m = normal; vec2 hip = vec2(uv.x, .92), knee = vec2(uv.x, .5), arm = vec2(0., 1.4);
  if (limb > 0 && limb < 5) { float a = ph + ((limb & 1) == 0 ? 3.14159 : 0.), th = mix(g * .46 * sin(a) + g * .04, 1.48, sit), kn = mix(g * (.12 + .95 * max(0., cos(a + .25))), 1.44, sit); if (limb > 2) { q.xy = turn(q.xy - knee, -kn) + knee; m.xy = turn(m.xy, -kn); } q.xy = turn(q.xy - hip, th) + hip; m.xy = turn(m.xy, th); }
  else if (limb > 4) { float a = ph + (limb == 5 ? 3.14159 : 0.), th = mix(g * .42 * sin(a) + .04, .55, sit); q.xy = turn(q.xy - arm, th) + arm; m.xy = turn(m.xy, th); } else if (part != 7) q.x += (q.y - .9) * .05 * g;
  if ((part == 7 && (bits & 8) == 0) || (part == 8 && (bits & 16) == 0) || (part == 9 && (bits & 32) == 0) || (part == 10 && (bits & 64) == 0) || (part == 7 && sit > .5)) q = vec3(0., 1.2, 0.); if (part == 7) q.x += (1. - q.y) * .22 * g * sin(ph) * sign(normal.x) * .3;
  if (iA.w < .85 && q.y > 1.46) q = vec3(0., 1.46, 0.) + (q - vec3(0., 1.46, 0.)) * 1.32; q.y -= .075 * g * g * sin(ph) * sin(ph) + sit * .36;
  vec3 ah = vec3(iB.x, 0., iB.y), rt = vec3(-iB.y, 0., iB.x); p.xyz = iA.xyz + (ah * q.x + vec3(0., q.y, 0.) + rt * q.z) * iA.w; n = ah * m.x + vec3(0., m.y, 0.) + rt * m.z;
  vec3 skin = mix(mix(vec3(.95, .79, .69), vec3(.80, .60, .46), smoothstep(0., .5, iC.a)), vec3(.38, .25, .18), smoothstep(.5, 1., iC.a)); int hc = bits & 7; vec3 hair = hc < 2 ? vec3(.13, .10, .09) : hc < 4 ? vec3(.27, .18, .12) : hc == 4 ? vec3(.44, .30, .18) : hc == 5 ? vec3(.76, .62, .40) : hc == 6 ? vec3(.62, .61, .60) : vec3(.50, .24, .12);
  int cut = int(iC.r * 97. + iC.g * 53. + iC.b * 31.) + bits; float blue = float(cut - cut / 4 * 4); vC.rgb = part == 1 ? iC.rgb : part == 3 ? skin : part == 4 || part == 10 ? hair : part == 5 ? vec3(.16, .15, .15) : part == 8 ? (blue < .5 ? vec3(.16, .17, .20) : blue < 1.5 ? vec3(.20, .30, .46) : blue < 2.5 ? vec3(.62, .30, .18) : vec3(.52, .47, .38)) : part == 9 ? mix(iC.rgb, vec3(.86, .80, .66), .6) : part == 11 && (bits & 128) != 0 ? skin : iD.rgb; vM = vec4(255., 0., 0., part == 1 || part == 7 ? (blue < .5 ? 20. : blue < 1.5 ? 21. : blue < 2.5 ? 22. : 0.) : part == 2 || part == 5 || (part == 11 && (bits & 128) == 0) ? (blue < 1.5 && part != 5 ? 24. : 23.) : part == 4 || part == 10 ? 25. : part == 8 ? 23. : part == 9 ? 22. : 0.); vC.a = part == 4 || part == 10 || part == 8 ? .93 : .985;
#elif defined(USE_INSTANCING)
#ifdef LEAF
  { vec3 o = instanceMatrix[3].xyz; float k = 1. - smoothstep(105., 175., distance(o, uEye)); p.xyz += aOff * k - normal * .3 * (1. - k); p.xyz += vec3(sin(uTime * 1.6 + position.y * 1.7 + o.x), sin(uTime * 2.1 + position.x * 1.3), cos(uTime * 1.3 + position.y * 1.1 + o.z)) * .035 * k; }
#endif
  p = instanceMatrix * p; n = mat3(instanceMatrix) * n;
#endif
#ifdef TREE
  vC.rg = iTree;
#endif
  p = modelMatrix * p; vW = p.xyz; vN = mat3(modelMatrix) * n; gl_Position = projectionMatrix * viewMatrix * p;
}`;
const DEPTH_FS = `void main(){ gl_FragColor = vec4(1.); }`;

const CITY_FS = `${COMMON_FS}
varying vec3 vW, vN; varying vec2 vF; flat varying vec4 vM; varying vec4 vC;
vec3 cityReflect(vec3 p, vec3 r, float rough){            // walk the skyline height map to find what the glass mirrors
  vec3 q = normalize(vec3(r.x, r.y * .16 + .10, r.z)); float t = 14.; vec3 sky = envAt(normalize(vec3(r.x, abs(r.y) * .45 + .05 + p.y * .0011, r.z)), rough * .6) * 1.25; float hit = 0.; vec3 h = p;
  for (int i = 0; i < 9; i++) { h = p + q * t; float b = hmap(h.xz).r; if (b > h.y) { hit = 1.; break; } t *= 1.42; }
  if (hit < .5) return sky; float s = hash1(floor(h.xz / 34.)); vec3 c = mix(vec3(.46, .42, .37), vec3(.26, .32, .38), s) * (.55 + .8 * s) * (uAmbS[1] * 1.1 + uSunCol[1] * .32 * step(.4, s)); float w = smoothstep(.3, .5, abs(fract(h.y / 4.4) - .5) * 1.4) * .5 + .5; c *= w; c += vec3(1., .62, .3) * uLit * .5 * step(.72, hash1(floor(vec2(h.y / 4.4, dot(h.xz, vec2(.23)))))); return mix(c, sky, smoothstep(40., 330., t) * .55 + .12); }
vec3 tarmac(vec3 c, vec2 x, vec2 y, float dist){          // up close the clouds in the asphalt give way to its grain
  if (dist > 330.) return c; vec3 m = textureLod(tAlb, vec3(.5, .5, 18.), 12.).rgb, f = textureGrad(tAlb, vec3(vW.xz * .29, 18.), x * .29, y * .29).rgb; return mix(c, mix(m, c, .34) * mix(vec3(1.), f / m, .85), smoothstep(330., 130., dist)); }
void main(){
  float edge, m = modeAt(vW, edge); vec3 V = cameraPosition - vW; float dist = length(V); V /= dist; vec3 N = normalize(vN), Ng = N;
  int L = int(vM.x + .5), K = int(vM.z + .5), F = int(vM.w + .5); vec2 wx = dFdx(vW.xz), wy = dFdy(vW.xz); vec3 tint = vC.rgb * vC.rgb; float tone = vC.a;
  vec3 alb = tint, pap = vec3(tone * tone * .95); vec3 wob = vec3(0.); float rough = .8, refl = 0., glass = 0., ao = 1., selfS = 1., emi = 0.; vec3 emc = vec3(1., .62, .30);
  if (tone < .62) pap = L < 32 ? tint * .32 + vec3(.42, .34, .25) : pap * vec3(.86, .95, 1.08);
  pap *= mix(vec3(1.), tint / max(max(tint.r, tint.g), max(tint.b, .05)), .07);
#ifdef LAND
  // open ground: K 14 is the smooth relief, K 15 the same relief as stacked card
  if ((K == 15) == (m > .5)) discard;
  vec2 so = shoreAt(vW.xz); float y = vW.y, sl = 1. - Ng.y, woods = vC.r, fld = vC.g; vec3 n1 = textureLod(tN3, vec3(vW.xz / 1700., .13), 0.).rgb, n2 = textureLod(tN3, vec3(vW.xz / 260., .47), 0.).rgb, n3 = textureLod(tN3, vec3(vW.xz / 41., .71), 0.).rgb, n4 = mix(vec3(.5), textureLod(tN3, vec3(vW.xz / 9., .9), 0.).rgb, smoothstep(900., 200., dist));
  vec2 fp = mat2(.93, .37, -.37, .93) * vW.xz / vec2(210., 126.); fp.x += floor(fp.y) * .37; vec2 fc = floor(fp), ff = fract(fp); float fh = hash1(fc + 3.), row = fh > .5 ? ff.y * 126. : ff.x * 210., hedge = max(1. - smoothstep(.006, .016, min(ff.x, 1. - ff.x) * 1.), 1. - smoothstep(.01, .028, min(ff.y, 1. - ff.y))); fld *= step(woods, .5);
  float beach = smoothstep(50., 32., so.x + (n3.g - .5) * 18.) * smoothstep(.35, .7, so.y) * smoothstep(.16, .07, sl) * smoothstep(6., 1., y);
  if (K == 15) { float lay = floor(y / uRelief.x + .5); pap = vec3(.90, .905, .90) * (.955 + .05 * hash1(vec2(lay, 3.7))) * (1. - .05 * (n2.g - .5)); float st = smoothstep(.35, .65, fract(row / 11.)); pap = mix(pap, pap * mix(vec3(1.), mix(vec3(.93, .955, .98), vec3(.985), step(.4, fh)), 1.) * (.97 + .03 * st), fld * .9); pap = mix(pap, vec3(.90, .87, .80), beach * .6); pap = mix(pap, vec3(.80, .84, .86), smoothstep(.3, .75, woods) * .42); if (Ng.y < .5) pap = vec3(.955); }
  else {
    vec3 grass = mix(vec3(.105, .150, .042), vec3(.205, .205, .080), smoothstep(.35, .68, n1.r + (n2.r - .5) * .5)); grass *= .72 + .32 * n3.g + .26 * n4.g; alb = grass; rough = .92;
    vec3 crop = fh < .28 ? vec3(.34, .285, .115) : fh < .52 ? vec3(.115, .175, .045) : fh < .72 ? vec3(.175, .215, .065) : fh < .88 ? vec3(.20, .145, .092) : vec3(.42, .35, .055); crop *= .86 + .28 * smoothstep(.3, .7, fract(row / 7.)) * smoothstep(2600., 700., dist) + .1 * n3.g; crop = mix(crop, vec3(.055, .085, .028), hedge * .85); alb = mix(alb, crop, smoothstep(.35, .6, fld));
    float wd = smoothstep(.28, .55, woods + (n3.r - .5) * .35); vec3 leaf = mix(vec3(.052, .092, .030), vec3(.030, .064, .034), uRelief.z) * (.45 + 1.15 * n3.g * (.6 + .8 * n4.g)); alb = mix(alb, leaf, wd); N = normalize(N + vec3(n3.r - .5, 0., n4.b - .5) * vec3(1.5, 0., 1.5) * wd * smoothstep(3200., 900., dist)); ao = mix(1., .55 + .8 * n3.g, wd);
    float rk = smoothstep(.20 + uRelief.w, .34 + uRelief.w, sl + (n2.g - .5) * .16 + (n3.g - .5) * .10); vec3 rs = textureLod(tN3, vec3(vW.x / 70., y / 34., vW.z / 70.), 0.).rgb; float bed = y / 17. + (n2.r - .5) * 6. + (rs.r - .5) * 1.5, near = smoothstep(2600., 900., dist), seam = mix(1., .58 + .42 * smoothstep(0., .17, fract(bed)), near), crack = mix(1., .66 + .46 * smoothstep(.36, .60, textureLod(tN3, vec3(vW.x / 27., y / 190., vW.z / 27.), 0.).g), near); vec3 rock = mix(vec3(.150, .138, .126), vec3(.405, .375, .335), smoothstep(.24, .76, rs.g * .62 + hash1(vec2(floor(bed), 5.)) * .38)) * (.75 + .5 * n4.g) * seam * crack; rock = mix(rock, vec3(.30, .235, .165), so.y * smoothstep(40., 5., y) * .5); alb = mix(alb, rock, rk); N = normalize(N + (rs - .5).rgb * vec3(1., .5, 1.) * rk * 1.1);
    alb = mix(alb, mix(vec3(.60, .505, .345), vec3(.33, .265, .175), smoothstep(9., 3., so.x)) * (.9 + .2 * n4.g), beach); float sn = smoothstep(uRelief.y - 50., uRelief.y + 60., y + (n2.r - .5) * 300. + (n3.g - .5) * 60. - smoothstep(.26, .55, sl) * 260.); alb = mix(alb, vec3(.80, .835, .885), sn); rough = mix(rough, .55, sn); ao = mix(ao, 1., sn);
  }
#elif defined(TREE)
  float rnd = vC.r, kind = vC.g; bool trunk = vF.y > .5; float own = .5;
#ifdef LEAF
  trunk = false; own = vF.y;
#endif
  vec3 q = vW * .62 + rnd * 40.; vec3 g = vec3(textureLod(tN3, q / 9., 0.).g, textureLod(tN3, q / 9. + .33, 0.).g, textureLod(tN3, q / 9. + .66, 0.).g) - .5; float nf = smoothstep(1300., 200., dist);
  if (!trunk) { N = normalize(N + g * 2.1 * nf); alb = mix(mix(vec3(.065, .125, .035), vec3(.135, .175, .05), rnd), vec3(.035, .085, .045), min(kind, 1.)); if (kind > 1.5) alb = mix(vec3(.10, .175, .04), vec3(.19, .23, .06), rnd) * (.55 + .6 * vF.x); alb = mix(alb, vec3(.30, .16, .05), step(.95, fract(rnd * 7.3)) * max(0., 1. - kind)); alb *= .75 + .8 * (g.x + .5); alb *= .66 + .68 * own; pap = mix(vec3(.90, .895, .88), vec3(.80, .74, .64), .55 * step(.78, fract(rnd * 13.7))); pap *= .92 + .22 * g.y * nf; pap *= .955 + .09 * own; } else { alb = vec3(.16, .11, .07); pap = vec3(.7); }
  ao = mix(.42, 1., vF.x); rough = .9;
#ifdef LEAF
  ao = mix(mix(.68, .42, m), 1., vF.x);
#endif
#else
  if (K > 0 && K < 10) {                                 // streets, rails and other painted ground
    float x = vF.x, y = vF.y, hw = vM.y, wear = textureLod(tN3, vec3(vW.xz / 60., .2), 0.).r; vec4 t = texture(tAlb, vec3(vW.xz * .06, L < 20 ? float(L) : 18.)); if (L == 18 || L > 20) t.rgb = tarmac(t.rgb, wx, wy, dist); alb = tint * (t.rgb * t.rgb) * 1.75 * (.8 + .4 * wear); rough = .8; float w = 0., yel = 0., lit = 0.;
    if (K == 1) { w = ln(x, .09) * step(fract(y / 9.), .5) * .9; w += ln(abs(x) - hw + (hw < 5.5 ? .5 : 2.4), .06) * .6; lit = 1.; }
    else if (K == 2) { yel = ln(abs(x) - .32, .1); float a = abs(x); if (hw > 11.) { yel *= .8; w = (ln(a - 4.5, .1) + ln(a - 7.8, .1)) * step(fract(y / 10.), .45) + ln(a - 11.1, .09) + ln(a - 1.3, .06) * .7; if (a > 11.1) { alb *= mix(vec3(1.), vec3(1.25, .86, .74), .55); pap *= vec3(.965, .98, 1.); } } else w = ln(a - hw * .5, .1) * step(fract(y / 10.), .45) + ln(a - hw + .8, .09); lit = 1.; }
    else if (K == 3) { w = (ln(abs(x) - 4.3, .12) + ln(abs(x) - 8., .12)) * step(fract(y / 14.), .42); w += ln(abs(x) - 11.6, .13) + ln(abs(x) - .9, .13); lit = .8; }
    else if (K == 4) { float a = abs(abs(x) - 2.5); float sl = step(fract(y / 1.3), .34) * step(a, 1.3); float fa = smoothstep(900., 250., dist); alb = mix(alb * 1.2, vec3(.10, .085, .07), sl * .75 * fa); w = 0.; float r = ln(a - .75, .09); alb = mix(alb, vec3(.42), r); refl = r * .5; pap *= 1. - .13 * sl * fa; pap = mix(pap, vec3(.42, .5, .6), r * .8); }
    else if (K == 5) { w = step(fract(x / 1.25 + .25), .5) * smoothstep(700., 300., dist) + .5 * smoothstep(300., 700., dist); w *= .85; lit = 1.; }
    else if (K == 6) { alb = tint * .62 * (.85 + .3 * wear); }
    else if (K == 7) { vec2 s = vec2(x, y); float st = step(.5, fract(x / 13.)); alb = tint * mix(.42, .55, st); pap *= mix(.95, 1.02, st); vec2 a = abs(s); w = ln(max(a.x - 50., a.y - 32.), .22) + ln(x, .2) * step(a.y, 32.) + ln(length(s) - 9., .2) + ln(max(abs(a.x - 42.) - 8., a.y - 18.), .2); if (a.x > 50.6 || a.y > 32.6) w = 0.; rough = .95; }
    else if (K == 8) { vec2 a = abs(vF); alb = tint * .5; w = ln(length(vF) - 6.8, .3) + step(a.x, 2.4) * step(a.y, 2.8) * max(step(1.5, a.x), step(a.y, .45)); }
    else { float c = textureLod(tN3, vec3(vW.xz / 700., .6), 0.).r; float far = smoothstep(2400., 3600., length(vW.xz + vec2(0., 250.))); alb *= mix(vec3(1.), mix(vec3(1.5, 1.4, 1.2), vec3(.9, 1.15, .7), smoothstep(.4, .6, c)), far); }
    if (K < 3 && dist < 260.) {                          // covers and mended patches in the lanes
      float k = smoothstep(260., 170., dist), h = hash1(vec2(floor(y / 37.), floor(dot(vW.xz, vec2(.004, .0031))))), lx = K == 1 ? hw * .36 : hw * .5; vec2 q = vec2(x - (h > .5 ? lx : -lx), (fract(y / 37.) - .5) * 37. - (h - .5) * 22.); float r = length(q), cov = (1. - smoothstep(.33, .36, r)) * k, rim = ln(r - .40, .045) * k; vec2 b = abs(fract(q * 7.) - .5);
      alb = mix(alb, vec3(.075, .073, .07) * (.7 + .9 * step(.3, max(b.x, b.y))), cov); alb = mix(alb, vec3(.02), rim * .7); refl = cov * .3; rough = mix(rough, .45, cov); pap *= 1. - .16 * rim - .07 * cov;
      vec2 pq = abs(vec2(x + (h > .5 ? lx : -lx) * 1.02, (fract(y / 37. + .31) - .5) * 37.)) - vec2(1.05, 1. + 3.4 * h); float pd = max(pq.x, pq.y); alb *= 1. - .24 * k * step(.45, h) * (1. - smoothstep(-.03, .03, pd)); alb = mix(alb, vec3(.02), ln(pd, .035) * .5 * k * step(.45, h)); }
    w = clamp(w, 0., 1.); if (dist < 300.) w *= 1. - .42 * smoothstep(300., 120., dist) * smoothstep(.44, .78, textureLod(tN3, vec3(vW.xz * .23, .37), 0.).g * .45 + textureLod(tN3, vec3(vW.xz * 1.9, .61), 0.).r * .55); alb = mix(alb, vec3(.62), w * .85); alb = mix(alb, vec3(.72, .48, .08), clamp(yel, 0., 1.) * .8); pap = mix(pap, vec3(.94), clamp(w + yel, 0., 1.) * .85); if (K != 7) glass = 0.;
    if (lit > 0.) { vec2 lp = vec2(abs(x) - (K == 3 ? 9.5 : hw - 1.2), mod(y, 26.) - 13.); emi = lit * exp(-dot(lp, lp) / 46.) * .55 * uNight; emi *= .8; alb = max(alb, vec3(.05)); }
  } else if (L < 32) {                                    // textured: walls and roofs from the baked maps
    vec3 up = vec3(0., 1., 0.), T, B; if (abs(N.y) > .96) { T = vec3(1., 0., 0.); B = vec3(0., 0., 1.); } else { T = normalize(cross(up, N)); B = cross(N, T); }
    vec2 uv = vF * .25; vec2 gx = dFdx(uv), gy = dFdy(uv); float lay = float(L), near = smoothstep(uPom, uPom * .55, dist); vec3 Vt = vec3(dot(V, T), dot(V, B), dot(V, N)), St = vec3(dot(uSun, T), dot(uSun, B), dot(uSun, N));
    if (near > 0. && L < 13) {                            // relief: march the height map, then again toward the sun
      vec2 st = -Vt.xy / max(Vt.z, .22) * .046 * near; float h = 1., s; vec2 o = vec2(0.); s = textureGrad(tNor, vec3(uv, lay), gx, gy).b; for (int i = 0; i < 9; i++) { if (s >= h) break; h -= 1. / 9.; o += st / 9.; s = textureGrad(tNor, vec3(uv + o, lay), gx, gy).b; } float over = clamp((s - h) * 9., 0., 1.); o -= st / 9. * over; uv += o;
      if (St.z > .02) { vec2 sl = St.xy / max(St.z, .2) * .046; float h0 = textureGrad(tNor, vec3(uv, lay), gx, gy).b, k = 0.; for (int i = 1; i <= 5; i++) { float f = float(i) / 5. * (1. - h0); k = max(k, textureGrad(tNor, vec3(uv + sl * f, lay), gx, gy).b - h0 - f - .02); } selfS = mix(1., 1. - clamp(k * 7., 0., 1.), near); }
    }
    vec4 A = textureGrad(tAlb, vec3(uv, lay), gx, gy), O = textureGrad(tOrm, vec3(uv, lay), gx, gy), R = textureGrad(tNor, vec3(uv, lay), gx, gy); 
    if (L == 17 && dist < 420.) { float z = F == 2 ? 3. : 2., k = smoothstep(420., 230., dist); vec3 q = vec3(uv * z, lay); A = mix(A, textureGrad(tAlb, q, gx * z, gy * z), k); O = mix(O, textureGrad(tOrm, q, gx * z, gy * z), k); R = mix(R, textureGrad(tNor, q, gx * z, gy * z), k); }
    if (L == 18) A.rgb = tarmac(A.rgb, wx, wy, dist);
    A.rgb *= A.rgb; vec2 nx = (R.xy * 2. - 1.); N = normalize(N + (T * nx.x + B * nx.y) * 1.5); ao = R.a; rough = O.r; refl = O.g; glass = O.b;
    alb = A.rgb * mix(vec3(1.), tint * 1.12, A.a); vec2 cell = floor(uv * 4.); float id = mix(hash1(cell + vM.y * 3.1), .5, smoothstep(.35, 1.1, max(length(gx), length(gy)) * 4.)), id2 = hash1(cell.yx + vM.y * 1.7 + 9.);
    if (glass > .02 && L < 13) { wob = (T * (id - .5) + B * (id2 - .5)) * .075 * smoothstep(1500., 200., dist); vec2 pf = fract(uv * 4.); float bl = step(1. - id2 * .75, pf.y) * step(.45, id); float det = smoothstep(900., 300., dist); alb = mix(alb, vec3(.42, .39, .33) * (.6 + .5 * id), bl * glass * .55 * det * step(1.5, lay)); rough = mix(rough, .35, bl * .5 * det); alb *= mix(1., .7 + .6 * id, glass * .5); if (L < 2) alb *= mix(1., .55, glass);
      float occ = L < 2 ? .30 : L == 12 ? .9 : .30; float px = max(length(gx), length(gy)) * 4., avg = smoothstep(.35, 1.1, px), own = .35 + 1.1 * hash1(vec2(vM.y, 4.)); occ *= own; float on = step(hash1(cell + vM.y * 5.3 + 2.), occ * uLit); if (L < 3) on = max(on * .8, step(hash1(vec2(cell.y, vM.y)), .13 * own * uLit)); on = mix(on, occ * uLit * .95, avg); id2 = mix(id2, .5, avg); emi = on * glass * (.35 + .95 * id2); emc = mix(vec3(1., .56, .24), vec3(.86, .92, 1.), step(.8, id2) * .8); if (L == 12) emc = mix(emc, vec3(1., .75, .45), .5); }
    vec3 wc = mix(vec3(.20, .30, .43), vec3(.42, .52, .64), id * .6); pap = mix(pap * (.955 + .1 * O.a), wc, glass * (L < 2 ? .5 : .84)); if (L >= 13) { float l2 = dot(A.rgb, vec3(.33)); pap *= .93 + .16 * l2; } if (L == 19) pap = vec3(dot(pap, vec3(.333))) * vec3(1., .995, .97); if (L == 12) pap = mix(pap, A.rgb * .5 + .35, .15 * (1. - A.a));
    if (L == 17 && F == 2) { vec2 lp = vec2(abs(vF.x * 4.) - 3.4, mod(vF.y * 4., 21.) - 10.5); emi = (.22 + .78 * exp(-dot(lp, lp) / 50.)) * .3 * uNight; }   // lamps along brick lanes
  } else {
    if (K == 11) { rough = .38; refl = .55; } if (K == 13) { rough = .08; refl = .8; glass = .8; pap = mix(pap, vec3(.62, .74, .86), .7); alb *= .4; vec2 g = abs(fract(vF * vec2(3., 1.)) - .5); float l = smoothstep(.46, .475, max(g.x, g.y)) * step(.5, vM.y); pap = mix(pap, vec3(.93), l); alb = mix(alb, vec3(.6), l); refl *= 1. - l * .8; } if (K == 10) { vec2 g = fract(vF * 2.); float l = 1. - step(.06, g.x) * step(.06, g.y); alb = mix(alb, vec3(.45), l * .6); refl = .7; rough = .2; pap = mix(vec3(.36, .47, .62), vec3(.75), l); }
    if (F == 1) { pap = tint * 1.05; } if (F > 19) pap = F == 20 ? vec3(.035, .24, .66) : F == 21 ? vec3(.06, .38, .80) : F == 22 ? vec3(.30, .60, .88) : F == 23 ? vec3(.05, .15, .34) : F == 24 ? vec3(.40, .52, .68) : vec3(.33, .43, .57); else if (F > 9) { emi = vM.y; emc = F == 10 || F == 13 ? vec3(1., .05, .03) : F == 11 ? vec3(1., .50, .04) : vec3(.05, .95, .38); alb = emc * .10; pap = mix(vec3(.26, .30, .36), emc, .2); } if (F == 2) { emi = uLit; } if (F == 3) { emi = uNight * 3.; emc = vec3(1., .12, .06); pap = mix(pap, vec3(.9, .5, .45), .5); } if (F == 4) { emi = uNight * 1.7; emc = tint * 1.6; } if (F == 5) { emi = uNight * 2.6; emc = tint; } if (F > 5 && F < 10) { emi = vM.y; emc = F == 6 ? vec3(1., .07, .04) : F == 9 ? vec3(1., .86, .5) : vec3(1., .46, .05); pap = mix(pap, F == 6 ? vec3(.88, .46, .42) : vec3(.95, .80, .58), .6); }
  }
#endif
  if (uView > 0) { vec3 o = uView == 1 ? sqrt(mix(pap, alb, m)) : uView == 2 ? N * .5 + .5 : mix(vec3(.02, .04, .10), mix(vec3(.05, .45, .85), vec3(.92, .98, 1.), smoothstep(.4, 1., refl * (1. - rough * .6))), smoothstep(0., .5, refl)) + .14 * (1. - rough) + .06 * max(Ng.y, 0.); gl_FragColor = vec4(o, 0.); return; }
  float can = mix(canyon(vW, Ng), 1., uShade * .5), sh = shadow(vW, Ng); vec3 col = vec3(0.), H = normalize(V + uSun); float nl = max(dot(N, uSun), 0.), ngl = smoothstep(-.02, .12, dot(Ng, uSun)); float vis = sh * selfS * ngl * cloudShade(vW), sky = N.y * .5 + .5; vec3 hm = hmap(vW.xz), glowG = vec3(1., .52, .2) * uNight * exp(-max(vW.y - hm.b, 0.) / 10.) * smoothstep(1., 9., hm.g);
  if (uNight > .01 && dist < 640. && (K < 1 || K > 5) && !(L == 17 && F == 2)) glowG += vec3(1., .64, .32) * uNight * smoothstep(640., 380., dist) * textureLod(tLamp, (vW.xz + vec2(0., 250.)) / 3840. + .5, 0.).r * exp(-pow(max(vW.y - hm.b - 1.5, 0.) / 5.5, 2.)) * (.42 + .58 * max(N.y, 0.)) * (L == 18 ? 4.6 : 1.9);
  if (m < .999) {                                         // folded card: matte, bright, soft sky bounce
    float gr = (textureLod(tN3, vW * .43, 0.).g - .5) * smoothstep(420., 60., dist); vec3 a = pap * (1. + gr * .05); float d = max(dot(normalize(mix(Ng, N, .85)), uSun), 0.); vec3 amb = mix(uAmbG[0], uAmbS[0], sky) * can * mix(1., ao, .9) * (1. + .3 * uShade); vec3 bounce = uSunCol[0] * .085 * (1. - .6 * sky) * can; vec3 c = a * (uSunCol[0] * d * vis + amb + bounce + glowG * .34 * ao);
    vec3 thru = F > 5 && F < 15 && L > 32 ? emc : mix(vec3(1., .60, .30), emc, .35); c += thru * emi * .8 + a * thru * uNight * .05 * (1. - glass); col += c * (1. - m); }
  if (m > .001) {                                         // photographic: albedo, relief and reflectivity maps
    vec3 F0 = mix(vec3(.04), mix(vec3(.55), tint, .3), refl * (1. - glass)); F0 = mix(F0, mix(vec3(.09), vec3(.10) + tint * .42, step(vM.x, 1.5)), glass); vec3 amb = mix(uAmbG[1], uAmbS[1], sky) * can * ao; amb = mix(amb, vec3(1.05, 1., .93) * dot(amb, vec3(.3, .45, .25)), .45 * uShade) * (1. + .4 * uShade); vec3 bounce = uSunCol[1] * vec3(.075, .066, .055) * (1. - .7 * sky) * can; float nv = max(dot(N, V), .02); vec3 Fr = F0 + (1. - F0) * pow(max(1. - nv, 0.), 5.) * (1. - rough) * .85; float spD = D_ggx(max(dot(N, H), 0.), max(rough, .13)) * .25;
#ifdef TREE
    nl = mix(nl, max(dot(N, uSun) * .5 + .5, 0.), .35); float back = pow(max(dot(-V, uSun), 0.), 3.) * .35; amb += uSunCol[1] * back * vis * .4;
#endif
    vec3 c = alb * (1. - refl * .5 * (1. - glass)) * (uSunCol[1] * nl * vis + amb + bounce + glowG * .62) + uSunCol[1] * min(spD, 9.) * Fr * nl * vis;
    if (refl > .05) { vec3 r = reflect(-V, normalize(mix(Ng, N, .35) + wob)); vec3 e = glass > .3 && dist < 2200. ? cityReflect(vW, r, rough) : envAt(normalize(vec3(r.x, abs(r.y) * .6 + .05, r.z)), max(rough, .25)); c += e * Fr * mix(1., can, .5) * smoothstep(.0, .35, refl); } else c += envAt(vec3(N.x, abs(N.y), N.z), .9) * Fr * .25 * can;
    c += emc * emi * 1.15; col += c * m; }
  col += edge * mix(vec3(.25, .62, 1.), vec3(1., .86, .6), uTo) * 1.4; col = fog(col, vW, V, m); gl_FragColor = vec4(min(col, vec3(14.)), 0.);
}`;

const WAVE_GLSL = `
vec3 waveN(vec2 p, float t, float amp, float fp){ float e = 1.2, k1 = exp(-fp * fp * .05), k2 = exp(-fp * fp * .6) * .5; vec3 a = vec3(t * .021, t * .013, t * .03); vec2 q = p / 46., r = p / 17.; vec2 g; float h0 = textureLod(tN3, vec3(q + a.xy, a.z), 0.).r * 1.4 * k1 + textureLod(tN3, vec3(r - a.yx * 2., a.z * 1.7), 0.).g * k2;
  g.x = textureLod(tN3, vec3(q + a.xy + vec2(e / 46., 0.), a.z), 0.).r * 1.4 * k1 + textureLod(tN3, vec3(r - a.yx * 2. + vec2(e / 17., 0.), a.z * 1.7), 0.).g * k2 - h0; g.y = textureLod(tN3, vec3(q + a.xy + vec2(0., e / 46.), a.z), 0.).r * 1.4 * k1 + textureLod(tN3, vec3(r - a.yx * 2. + vec2(0., e / 17.), a.z * 1.7), 0.).g * k2 - h0; return normalize(vec3(-g.x * amp, 1., -g.y * amp)); }`;
const WATER_FS = `${COMMON_FS}
varying vec3 vW, vN; varying vec2 vF; flat varying vec4 vM; varying vec4 vC; uniform vec4 uBoats[8]; ${WAVE_GLSL}
void main(){ float edge, m = modeAt(vW, edge); vec3 V = cameraPosition - vW; float dist = length(V); V /= dist; float near = smoothstep(2600., 300., dist); vec2 fw = fwidth(vW.xz); vec3 N = waveN(vW.xz, uTime, 1.35, max(fw.x, fw.y)); float foam = 0.;
  for (int i = 0; i < 8; i++) { vec4 b = uBoats[i]; vec2 r = vW.xz - b.xy; float s = length(b.zw); vec2 d = b.zw / s; float x = -dot(r, d), y = abs(dot(r, vec2(-d.y, d.x))); if (x < -s * 14. || x > 210. || y > 60.) continue; float w = x * .2 + s * 2.6; float tail = exp(-max(x, 0.) / 85.) * smoothstep(-s * 13., s * 2., x); float arm = exp(-pow((y - w) / (1.1 + x * .022), 2.)); float churn = exp(-pow(y / (s * 2.2 + x * .012), 2.)) * smoothstep(0., 12., x) * .8; foam += (arm * .75 + churn) * tail; N.xz += vec2(-d.y, d.x) * sign(dot(r, vec2(-d.y, d.x))) * arm * tail * .25; }
  bool pond = uShoreOn < .5 || vW.y > uSea + .2; vec2 so = pond ? vec2(0.) : shoreAt(vW.xz); float bank = pond ? vF.x : max(-so.x, 0.), wild = so.y; float lap = smoothstep(.0, 1., 1. - bank / (2.2 + 1.4 * textureLod(tN3, vec3(vW.xz / 22., uTime * .03), 0.).g)); foam += lap * .55 * step(uSea + .1, vW.y); if (wild > .02) { float sw = textureLod(tN3, vec3(vW.xz / 70., .3 + uTime * .006), 0.).g, br = bank + (sw - .5) * 22.; foam += wild * (smoothstep(5., 0., br) * .8 + smoothstep(.80, .97, sin(br * .30 + uTime * .55)) * exp(-br / 20.) * smoothstep(.30, .55, sw) * .9); } foam *= .55 + .9 * textureLod(tN3, vec3(vW.xz / 9., uTime * .05), 0.).g; foam = clamp(foam, 0., 1.); N = normalize(N);
  if (uView > 0) { gl_FragColor = vec4(uView == 1 ? mix(vec3(.05, .50, .84), vec3(.12, .30, .38), m) : uView == 2 ? N.xzy * .5 + .5 : vec3(.92, .98, 1.), 0.); return; }
  float sh = shadow(vW, vec3(0., 1., 0.)) * cloudShade(vW), nl = max(dot(N, uSun), 0.), fr = .02 + .98 * pow(clamp(1. - dot(N, V), 0., 1.), 5.); vec3 r = reflect(-V, N); r.y = abs(r.y); vec3 e = envAt(r, .12), H = normalize(V + uSun); float sp = D_ggx(max(dot(N, H), 0.), .16) * .25; vec3 col = vec3(0.); float shoal = mix(exp(-bank / 13.), exp(-bank / 46.) * 1.05, wild);
  if (m < .999) { vec3 c = mix(vec3(.0, .235, .61), vec3(.004, .36, .74), smoothstep(-.10, .22, N.x + N.z * .5) * .8); c = mix(c, mix(vec3(.05, .52, .82), vec3(.16, .66, .86), wild), shoal * mix(.5, .85, wild)); c *= uSunCol[0] * (nl * .55 * mix(.45, 1., sh) + .28) + uAmbS[0] * .62; c = mix(c, vec3(.9) * (uSunCol[0] * nl * sh + uAmbS[0]), foam * .85); c += e * fr * .30 + uSunCol[0] * min(sp, 3.) * .05 * near * sh; col += c * (1. - m); }
  if (m > .001) { vec3 c = mix(vec3(.006, .043, .062), mix(vec3(.03, .115, .115), vec3(.045, .24, .225), wild), shoal * .8 + .22 * smoothstep(.35, .7, textureLod(tN3, vec3(vW.xz / 260., .4), 0.).r)); c = mix(c, vec3(.30, .30, .20), wild * smoothstep(12., 0., bank) * .7); c *= (uSunCol[1] * nl * mix(.4, 1., sh) + uAmbS[1] * 1.3) * 1.5; c = mix(c, vec3(.75) * (uSunCol[1] * nl * sh + uAmbS[1]), foam * .7); c += e * fr * (1. - foam) + uSunCol[1] * min(sp, 8.) * fr * 3. * near * sh; col += c * m; }
  col += edge * vec3(.6, .8, 1.); float ssr = fr * mix(.5, 1., m) * (1. - foam); gl_FragColor = vec4(fog(col, vW, V, m), clamp(ssr * 1.3 + .04, 0., 1.)); }`;
const SKY_VS = `varying vec3 vD; void main(){ vD = position; vec4 p = projectionMatrix * mat4(mat3(viewMatrix)) * vec4(position, 1.); gl_Position = p.xyww; }`;
const SKY_FS = `precision highp float; varying vec3 vD; uniform float uSkyMode, uDrift; uniform int uView; float hs(vec3 p){ return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5); }
${SKY_GLSL}
void main(){ vec3 d = normalize(vD); d = normalize(vec3(d.x, d.y + .042, d.z)); vec3 c = skyFull(vec3(d.x, max(d.y, .004), d.z), uSkyMode, uDrift); if (uNight > .01 && d.y > 0.) { vec3 q = floor(d * 190.); float s = step(.9965, hs(q)); vec3 f = fract(d * 190.) - .5; c += s * exp(-dot(f, f) * 26.) * uNight * .8 * (1. - cloudAt(d, uDrift).a) * smoothstep(.03, .25, d.y); } if (uView > 0) c = vec3(.03, .05, .09); gl_FragColor = vec4(c, 0.); }`;
