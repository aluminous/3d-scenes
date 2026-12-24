// ───────────────────────── material maps, baked on the GPU at start-up ─────────────────────────
// 20 layers × 3 texture arrays: colour + tint mask, normal + height + occlusion, roughness + reflectivity + glass mask.
const FULLSCREEN_VS = `varying vec2 vUv; void main(){ vUv = position.xy * .5 + .5; gl_Position = vec4(position.xy, 0., 1.); }`;
const FACADE_FS = `
precision highp float; varying vec2 vUv; uniform float uLayer; uniform int uOut; uniform float uRes;
float h1(vec2 p){ p = fract(p * vec2(.1031, .1030)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.y * 41.7); }
float vn(vec2 p, float per){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); vec2 j = mod(i, per), k = mod(i + 1., per);
  return mix(mix(h1(j), h1(vec2(k.x, j.y)), f.x), mix(h1(vec2(j.x, k.y)), h1(k), f.x), f.y); }
float fbm(vec2 p, float per){ float a = 0., w = .5; for (int i = 0; i < 4; i++) { a += w * vn(p, per); p *= 2.; per *= 2.; w *= .5; } return a; }
float bx(vec2 p, vec2 c, vec2 h, float s){ vec2 d = abs(p - c) - h; return 1. - smoothstep(-s, s, max(d.x, d.y)); }
float band(float x, float a, float b, float s){ return smoothstep(a - s, a + s, x) * (1. - smoothstep(b - s, b + s, x)); }
struct S { vec3 a; float h, r, m, g, t; };       // albedo, height, roughness, metal/reflectivity, glass, tint mask
void win(inout S s, float k, float depth, vec3 c){ s.h = mix(s.h, depth, k); s.a = mix(s.a, c, k); s.r = mix(s.r, .07, k); s.g = max(s.g, k); s.t *= 1. - k; s.m = mix(s.m, .55, k); }
void trim(inout S s, float k, float h, vec3 c, float t){ s.h = mix(s.h, h, k); s.a = mix(s.a, c, k); s.g *= 1. - k; s.r = mix(s.r, .6, k); s.m *= 1. - k; s.t = mix(s.t, t, k); }
S facade(vec2 u){
  int L = int(uLayer + .5); vec2 c = floor(u), p = fract(u); float e = .006; float n = fbm(u * 8., 32.), fine = vn(u * 64., 256.), rnd = h1(c + uLayer * 7.);
  S s; s.a = vec3(.80 + .16 * (n - .5) + .08 * (fine - .5)); s.h = .8; s.r = .82; s.m = 0.; s.g = 0.; s.t = 1.;
  s.a *= 1. - .16 * smoothstep(.55, .9, fbm(vec2(u.x * 14., u.y * 1.), 4.));       // rain streaks
  vec3 gl = vec3(.055, .075, .09), fr = vec3(.16, .17, .18), wf = vec3(.78);
  if (L == 0) { s.a = vec3(.62); float hp = fract(p.x * 2.); win(s, 1., .5, gl * 1.5); float sp = band(p.y, .02, .24, e); s.a = mix(s.a, vec3(.20), sp); s.t = mix(.55, .8, sp); s.r = mix(.06, .16, sp); s.g = mix(1., .35, sp); s.m = mix(.8, .5, sp);
    float mu = 1. - band(hp, .035, .965, .012); trim(s, mu, .95, vec3(.55), .25); trim(s, 1. - band(p.y, .02, .985, e), 1., vec3(.55), .25); trim(s, band(p.y, .235, .262, e), .85, vec3(.5), .25); s.m = max(s.m, .35 * mu); }
  else if (L == 1) { win(s, 1., .35, gl); s.t = .45; s.m = .7; float sp = band(p.y, 0., .16, e); s.a = mix(s.a, vec3(.1), sp); s.g = mix(1., .3, sp); float hp = fract(p.x * 2.); trim(s, 1. - band(hp, .07, .93, .012), 1., vec3(.5), .7); trim(s, band(p.y, .15, .18, e), .6, vec3(.4), .5); }
  else if (L == 2) { float w = band(p.y, .3, .84, e); win(s, w, .18, gl); trim(s, w * (1. - band(fract(p.x * 3.), .035, .965, .015)), .42, fr, 0.); trim(s, band(p.y, .26, .305, e) + band(p.y, .84, .875, e), 1., vec3(.86), .9); s.h -= .06 * (1. - band(p.x, .008, .992, .004)) * (1. - w); }
  else if (L == 3) { float in1 = band(p.x, .17, .83, e); s.h = mix(1., .42, in1); s.a *= mix(1., .82, in1); float w = band(p.x, .21, .79, e) * band(p.y, .3, .9, e); win(s, w, .14, gl); trim(s, w * (1. - band(fract((p.x - .21) / .58 * 2.), .04, .96, .015)), .28, fr, 0.); s.h += .16 * in1 * (1. - w) * band(p.y, .05, .22, e) * band(fract(p.x * 6.), .2, .8, .05); s.h -= .22 * (1. - in1) * band(abs(fract(p.x + .5) - .5), 0., .035, .008); }
  else if (L == 4) { vec2 b = vec2(u.x * 8., u.y * 18.); b.x += .5 * mod(floor(b.y), 2.); vec2 bp = fract(b); float br = band(bp.x, .05, .95, .03) * band(bp.y, .1, .9, .06); float bh = h1(mod(floor(b), vec2(32., 72.)) + 3.); s.a = mix(vec3(.92), vec3(.66 + .34 * bh), br); s.t = mix(.35, 1., br); s.h = mix(.66, .78, br); s.r = .9;
    float w = bx(p, vec2(.5, .54), vec2(.225, .285), e); trim(s, bx(p, vec2(.5, .86), vec2(.28, .038), e), .92, vec3(.9), .25); trim(s, bx(p, vec2(.5, .228), vec2(.275, .026), e), 1., vec3(.9), .25); win(s, w, .22, gl); trim(s, w * (1. - bx(p, vec2(.5, .54), vec2(.195, .258), e)), .4, wf, 0.); trim(s, w * max(bx(p, vec2(.5, .54), vec2(.2, .014), e), bx(p, vec2(.5, .54), vec2(.01, .26), e)), .36, wf, 0.); }
  else if (L == 5) { float w = bx(p, vec2(.5), vec2(.39, .385), e); s.h = 1.; win(s, w, .0, gl); trim(s, w * max(bx(p, vec2(.5), vec2(.012, .4), e), bx(p, vec2(.5, .3), vec2(.4, .012), e)), .12, fr, 0.); trim(s, bx(p, vec2(.5, .19), vec2(.39, .075), e), .3, vec3(.62), .8); }
  else if (L == 6) { s.h = .72; vec2 q = vec2(fract(p.x * 2.), p.y); s.h -= .05 * (1. - band(fract(u.y * 8.), .06, .94, .03)); float w = bx(q, vec2(.5, .54), vec2(.25, .29), .01); trim(s, bx(q, vec2(.5, .55), vec2(.34, .355), .01), .9, vec3(.88), .8); win(s, w, .2, gl); trim(s, w * max(bx(q, vec2(.5, .6), vec2(.25, .014), .01), bx(q, vec2(.5, .54), vec2(.016, .29), .01)), .32, wf, 0.); trim(s, band(p.y, 0., .055, e), 1., vec3(.9), .85); }
  else if (L == 7) { s.h = .62; float w = bx(p, vec2(.36, .46), vec2(.27, .38), e); win(s, w, .22, gl); trim(s, w * (1. - band(fract((p.x - .09) / .54 * 2.), .05, .95, .015)), .36, wf, 0.); float w2 = bx(p, vec2(.82, .58), vec2(.09, .2), e); win(s, w2, .25, gl); trim(s, band(p.y, 0., .05, e), .95, vec3(.9), .6); }
  else if (L == 8) { float j = 1. - band(p.x, .012, .988, .005) * band(p.y, .012, .988, .005); s.h = .8 - .2 * j; s.a *= 1. - .25 * j; s.a *= .93 + .1 * rnd; vec2 d = abs(p - vec2(.5, .54)) - vec2(.2, .2); float r = length(max(d, 0.)) - .055; trim(s, 1. - smoothstep(-e, e, r - .035), .95, vec3(.82), .7); win(s, 1. - smoothstep(-e, e, r), .25, gl); }
  else if (L == 9) { s.h = .74 - .07 * (1. - band(fract(u.y * 6.), .05, .95, .025)); trim(s, 1. - band(p.x, .1, .9, e), .98, vec3(.86), .9); vec2 q = p - vec2(.5, .56); float ar = q.y > 0. ? length(q * vec2(1., 1.)) : abs(q.x); float k = step(.14 - .56, q.y); trim(s, (1. - smoothstep(.285 - e, .285 + e, ar)) * k, .9, vec3(.88), .85); float w = (1. - smoothstep(.215 - e, .215 + e, ar)) * smoothstep(-.4, -.39, q.y); win(s, w, .12, gl); trim(s, w * max(bx(q, vec2(0.), vec2(.012, .5), e), bx(q, vec2(0.), vec2(.3, .012), e)), .26, wf, 0.); trim(s, band(p.y, .93, 1.1, e) + band(p.y, -.1, .04, e), 1., vec3(.92), .85); }
  else if (L == 10) { s.a = vec3(.84 + .22 * (n - .5)); s.h = .72; float w = bx(p, vec2(.5, .53), vec2(.13, .27), e); trim(s, bx(p, vec2(.5, .53), vec2(.17, .31), e), .82, vec3(.9), .3); win(s, w, .3, gl); trim(s, w * max(bx(p, vec2(.5, .53), vec2(.009, .3), e), bx(p, vec2(.5, .6), vec2(.13, .009), e)), .38, wf, 0.); float sh = max(bx(p, vec2(.265, .53), vec2(.068, .275), e), bx(p, vec2(.735, .53), vec2(.068, .275), e)); vec3 sc = mix(vec3(.12, .24, .22), vec3(.26, .20, .15), step(.5, h1(vec2(3., uLayer)))); trim(s, sh, .92 - .12 * fract(p.y * 24.), sc, 0.); trim(s, bx(p, vec2(.5, .225), vec2(.2, .022), e), 1., vec3(.9), .4); }
  else if (L == 11) { float l = fract(p.y * 10.); s.h = .3 + .65 * l; s.a = vec3(.7 + .12 * l); s.r = .45; s.m = .45; trim(s, 1. - band(p.x, .03, .97, e), 1., vec3(.72), .8); }
  else if (L == 12) { win(s, bx(p, vec2(.5, .36), vec2(.42, .29), e), .1, gl * 1.6); trim(s, bx(p, vec2(.5, .36), vec2(.01, .3), e) + bx(p, vec2(.5, .5), vec2(.42, .008), e), .3, fr, 0.); float sg = band(p.y, .7, .86, e) * band(p.x, .06, .94, e); float ci = mod(c.x + 2. * c.y, 4.); vec3 sc = ci < .5 ? vec3(.44, .10, .07) : ci < 1.5 ? vec3(.06, .15, .27) : ci < 2.5 ? vec3(.62, .54, .38) : vec3(.07, .22, .15); trim(s, sg, .95, sc, 0.); float aw = band(p.y, .62, .7, e) * step(.35, rnd); trim(s, aw, 1., mix(vec3(.85), sc * 1.3, step(.5, fract(p.x * 7.))), 0.); trim(s, band(p.y, .88, 1.1, e), 1., vec3(.85), .8); s.h -= .06 * (1. - s.g) * (1. - band(p.x, .02, .98, e)); }
  else if (L == 13) { s.a = vec3(.66 + .5 * (fbm(u * 6., 24.) - .5) + .35 * (h1(floor(vUv * uRes)) - .5)); float j = 1. - band(fract(u.x * .5), .006, .994, .003) * band(fract(u.y * .5), .006, .994, .003); s.a *= 1. - .3 * j; s.a *= 1. - .35 * smoothstep(.56, .7, fbm(u * 1.5 + 3., 6.)); s.h = .5 + .16 * fine + .2 * j; s.r = mix(.95, .35, smoothstep(.6, .72, fbm(u * 2. + 1., 8.))); }
  else if (L == 14) { vec2 b = vec2(u.x * 8., u.y * 7.); vec2 bp = fract(b); float id = h1(mod(floor(b), vec2(32., 28.)) + 11.); float cv = sqrt(max(0., 1. - pow(abs(bp.x - .5) * 2., 2.))); s.a = vec3(.62 + .5 * id) * (.72 + .28 * cv); s.h = .3 + .45 * cv + .25 * (1. - bp.y); s.r = .75; }
  else if (L == 15) { float rx = fract(u.x * 3.); s.h = .4 + .55 * (1. - band(rx, .07, .93, .02)); s.a = vec3(.8 + .25 * (fbm(vec2(u.x * 3., u.y) * 2., 24.) - .5)); s.r = .38; s.m = .6; s.a *= 1. - .2 * (1. - band(p.y, .01, .99, .005)); }
  else if (L == 16) { float j = 1. - band(p.x, .01, .99, .005) * band(fract(u.y * 1.), .012, .988, .006); s.h = .8 - .16 * j; s.a *= 1. - .2 * j; }
  else if (L == 17) { vec2 b = u * 3.; b.x += .5 * mod(floor(b.y), 2.); vec2 bp = fract(b); float j = 1. - band(bp.x, .03, .97, .02) * band(bp.y, .03, .97, .02); s.a = vec3(.74 + .24 * (h1(mod(floor(b), 12.)) - .5) + .16 * (n - .5)) * (1. - .22 * j); s.h = .7 - .25 * j; }
  else if (L == 18) { s.a = vec3(.62 + .55 * (fbm(u * 5., 20.) - .5) + .3 * (h1(floor(vUv * uRes)) - .5)); s.h = .5 + .12 * fine; s.r = .88 - .2 * n; }
  else if (L == 19) { float g = fbm(u * 16., 64.), big = fbm(u * 2., 8.); s.a = vec3(.62, .66, .55) * (.62 + .5 * g + .45 * big); s.h = .3 + .6 * g; s.r = .95; }
  s.h = clamp(s.h, 0., 1.); return s;
}
void main(){
  vec2 u = vUv * 4.; S s = facade(u);
  if (uOut == 0) { gl_FragColor = vec4(sqrt(clamp(s.a, 0., 1.)), s.t); return; }
  gl_FragColor = vec4(s.r, s.m, s.g, s.h);
}`;

// normals and occlusion are derived from the height kept in the reflectivity map's alpha
const NORMAL_FS = `
precision highp float; precision highp sampler2DArray; varying vec2 vUv; uniform sampler2DArray tH3; uniform float uLayer, uRes;
float H(vec2 d){ return textureLod(tH3, vec3(vUv + d, uLayer), 0.).a; }
void main(){ float e = 1. / uRes, h = H(vec2(0.)); vec2 d = vec2(H(vec2(e, 0.)) - H(vec2(-e, 0.)), H(vec2(0., e)) - H(vec2(0., -e))); vec2 n = clamp(-d * 1.3, -1., 1.);
  float o = 0.; for (int i = 0; i < 24; i++) { float a = float(i) * 2.4, r = .004 + .0019 * float(i); o += clamp((H(r * vec2(cos(a), sin(a))) - h) * 1.6, 0., 1.); } gl_FragColor = vec4(n * .5 + .5, h, 1. - o / 24. * .9); }`;

const NOISE3_FS = `
precision highp float; varying vec2 vUv; uniform float uZ;
vec3 h3(vec3 p){ p = vec3(dot(p, vec3(127.1, 311.7, 74.7)), dot(p, vec3(269.5, 183.3, 246.1)), dot(p, vec3(113.5, 271.9, 124.6))); return fract(sin(p) * 43758.5453); }
float gn(vec3 p, float per){ vec3 i = floor(p), f = fract(p), u = f*f*f*(f*(f*6.-15.)+10.); float r = 0.; for (int k = 0; k < 8; k++) { vec3 o = vec3(k & 1, (k >> 1) & 1, (k >> 2) & 1); vec3 g = h3(mod(i + o, per)) * 2. - 1.; vec3 w = mix(1. - u, u, o); r += w.x * w.y * w.z * dot(g, f - o); } return r; }
float wo(vec3 p, float per){ vec3 i = floor(p), f = fract(p); float d = 1.; for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) for (int z = -1; z <= 1; z++) { vec3 o = vec3(x, y, z), q = o + h3(mod(i + o, per) + 17.) - f; d = min(d, dot(q, q)); } return 1. - sqrt(d); }
void main(){ vec3 p = vec3(vUv, uZ); float pf = 0., a = .5; float per = 4.; for (int i = 0; i < 4; i++) { pf += a * gn(p * per, per); per *= 2.; a *= .5; } pf = clamp(pf * .9 + .5, 0., 1.);
  float w1 = wo(p * 4., 4.), w2 = wo(p * 8., 8.), w3 = wo(p * 16., 16.), wf = w1 * .625 + w2 * .25 + w3 * .125; gl_FragColor = vec4(clamp((pf - (wf - 1.) * .55) / 1.55, 0., 1.), w1 * .6 + w2 * .4, w2 * .6 + w3 * .4, pf); }`;

function bakeMaps(renderer, res) {
  const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)), scene = new THREE.Scene(), cam = new THREE.Camera(); scene.add(quad); quad.frustumCulled = false;
  const out = {}, mat = new THREE.ShaderMaterial({ vertexShader: FULLSCREEN_VS, fragmentShader: FACADE_FS, uniforms: { uLayer: { value: 0 }, uOut: { value: 0 }, uRes: { value: res } }, depthTest: false, depthWrite: false }); quad.material = mat;
  const nmat = new THREE.ShaderMaterial({ vertexShader: FULLSCREEN_VS, fragmentShader: NORMAL_FS, uniforms: { tH3: { value: null }, uLayer: { value: 0 }, uRes: { value: res } }, depthTest: false, depthWrite: false });
  ['tAlb', 'tOrm', 'tNor'].forEach((name, k) => {
    const rt = new THREE.WebGLArrayRenderTarget(res, res, NLAYERS, { depthBuffer: false }); const t = rt.texture; t.format = THREE.RGBAFormat; t.type = THREE.UnsignedByteType; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.magFilter = THREE.LinearFilter; t.minFilter = THREE.LinearMipmapLinearFilter; t.anisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy()); t.generateMipmaps = false;
    const mm = k === 2 ? nmat : mat; quad.material = mm; if (k === 2) nmat.uniforms.tH3.value = out.tOrm; mat.uniforms.uOut.value = k; for (let i = 0; i < NLAYERS; i++) { mm.uniforms.uLayer.value = i; if (i === NLAYERS - 1) t.generateMipmaps = true; renderer.setRenderTarget(rt, i); renderer.render(scene, cam); } out[name] = t;
  });
  const N = 64, r3 = new THREE.WebGL3DRenderTarget(N, N, N, { depthBuffer: false }), t3 = r3.texture; t3.format = THREE.RGBAFormat; t3.type = THREE.HalfFloatType; t3.wrapS = t3.wrapT = t3.wrapR = THREE.RepeatWrapping; t3.minFilter = t3.magFilter = THREE.LinearFilter; t3.generateMipmaps = false;
  const m3 = new THREE.ShaderMaterial({ vertexShader: FULLSCREEN_VS, fragmentShader: NOISE3_FS, uniforms: { uZ: { value: 0 } }, depthTest: false, depthWrite: false }); quad.material = m3; for (let i = 0; i < N; i++) { m3.uniforms.uZ.value = (i + 0.5) / N; renderer.setRenderTarget(r3, i); renderer.render(scene, cam); } out.tN3 = t3;
  renderer.setRenderTarget(null); mat.dispose(); nmat.dispose(); m3.dispose(); return out;
}
