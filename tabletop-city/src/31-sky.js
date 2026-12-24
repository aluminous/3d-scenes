// ───────────────────────── sky: ray-marched cumulus, baked once per light setting ─────────────────────────
const CLOUD_FS = `
precision highp float; precision highp sampler3D; varying vec2 vUv; uniform sampler3D tN3; uniform vec3 uS; uniform float uCover; uniform vec2 uOff;
const float B0 = 950., B1 = 3000.;
float cover(vec2 q, float r){ float c = textureLod(tN3, vec3(q / 14000., .37), 0.).r * .55 + textureLod(tN3, vec3(q / 5200. + .4, .71), 0.).r * .45; float far = smoothstep(8000., 24000., r), nr = 1. - smoothstep(3500., 8000., r); return smoothstep(uCover + .035 * far + .10 * nr, uCover + .22 + .035 * far + .06 * nr, c); }
float dens(vec3 p, bool fine){ float h = (p.y - B0) / (B1 - B0); if (h < 0. || h > 1.) return 0.; vec2 q = p.xz + uOff; float s = cover(q, length(p.xz)); if (s < .01) return -1.; vec3 o = vec3(q.x, p.y, q.y);   // a dome per cloud, then three sizes of billow on top
  float d = s * 1.02 - h * .92 - .20 + (textureLod(tN3, o / 4300., 0.).g - .42) * .95 + (textureLod(tN3, o / 1500., 0.).g - .42) * .42; if (fine) d += (textureLod(tN3, o / 520., 0.).g - .42) * .20 + (textureLod(tN3, o / 210., 0.).b - .4) * .08; d -= (1. - smoothstep(.0, .22, s)) * .8; return clamp(d * 4.2, 0., 1.) * smoothstep(0., .05, h); }
float hg(float c, float g){ return (1. - g*g) / pow(1. + g*g - 2.*g*c, 1.5) * .0796; }
void main(){
  float az = vUv.x * 6.2831853, el = vUv.y * vUv.y * 1.5708; vec3 d = vec3(sin(az) * cos(el), sin(el), -cos(az) * cos(el)); float sy = max(d.y, .012);
  float t0 = B0 / sy, t1 = min(B1 / sy, t0 + 17000.); if (t0 > 60000.) { gl_FragColor = vec4(0., 0., 1., 0.); return; }
  float j = fract(sin(dot(floor(gl_FragCoord.xy), vec2(12.9898, 78.233))) * 43758.5453), T = 1., sun = 0., amb = 0., dist = 0., wd = 0., cs = dot(d, uS), ph = mix(hg(cs, .55), hg(cs, -.18), .5) * 3.2 + .28; float t = t0 + j * max(34., t0 * .0082);
  for (int i = 0; i < 230; i++) { if (t > t1 || T < .015) break; float dt = max(34., t * .0082); vec3 p = d * t; float de = dens(p, true); if (de < .002) { t += dt * (de < 0. ? 2.2 : 1.); continue; } float od = 0., st = 38.; vec3 q = p; for (int k = 0; k < 6; k++) { q += uS * st; od += max(dens(q, k < 3), 0.) * st; st *= 1.6; }
    float sc = .021, l = max(exp(-od * sc), .42 * exp(-od * sc * .20)) * (1. - .45 * exp(-de * 6.)), h = (p.y - B0) / (B1 - B0), a = 1. - exp(-de * sc * dt); sun += T * a * l * ph * 1.75; amb += T * a * mix(.50, 1.05, smoothstep(0., .42, h)); dist += T * a * t; wd += T * a; T *= 1. - a; t += dt; }
  dist = wd > 0. ? dist / wd : 60000.; float fade = 1. - smoothstep(34000., 60000., dist); gl_FragColor = vec4(sun, amb, exp(-dist / 30000.), (1. - T) * mix(.55, 1., fade) * smoothstep(0., .014, d.y));
}`;
const SKY_GLSL = `
uniform sampler2D tCloudA, tCloudB; uniform float uCloudMix; uniform vec3 uZen[2], uMid[2], uHor[2], uCloudSun[2], uCloudAmb[2], uSunCol[2]; uniform vec3 uSun; uniform float uNight, uGlow;
vec2 skyUV(vec3 d, float drift){ return vec2(fract(atan(d.x, -d.z) / 6.2831853 + drift), sqrt(clamp(asin(clamp(d.y, 0., 1.)) / 1.5708, 0., 1.))); }
vec3 skyGrad(vec3 d, float m){ float h = max(d.y, 0.); vec3 c = mix(mix(uHor[0], uHor[1], m), mix(uMid[0], uMid[1], m), 1. - exp(-h * 9.)); c = mix(c, mix(uZen[0], uZen[1], m), smoothstep(.04, .62, h)); float s = max(dot(d, uSun), 0.); c += mix(uSunCol[0], uSunCol[1], m) * uGlow * (pow(s, 7.) * .13 + pow(s, 60.) * .25) * (1. - uNight * .8); return c; }
vec4 cloudAt(vec3 d, float drift){ vec2 u = skyUV(d, drift), e = .8 / vec2(textureSize(tCloudB, 0)); vec4 s = vec4(0.); for (int i = 0; i < 5; i++) { vec2 v = u + e * (i == 0 ? vec2(0.) : i == 1 ? vec2(1., .4) : i == 2 ? vec2(-1., -.4) : i == 3 ? vec2(-.4, 1.) : vec2(.4, -1.)); s += mix(textureLod(tCloudA, v, 0.), textureLod(tCloudB, v, 0.), uCloudMix); } return s * .2; }
vec3 skyFull(vec3 d, float m, float drift){ vec3 c = skyGrad(d, m); vec4 k = cloudAt(d, drift); vec3 cl = mix(uCloudSun[0], uCloudSun[1], m) * k.r + mix(uCloudAmb[0], uCloudAmb[1], m) * k.g; cl = mix(mix(uHor[0], uHor[1], m) * k.a, cl, mix(.35, 1., k.b)); return c * (1. - k.a) + cl; }`;

class Sky {
  constructor(renderer, tN3, w, h) {
    this.r = renderer; const mk = (w, h) => { const t = new THREE.WebGLRenderTarget(w, h, { type: THREE.HalfFloatType, depthBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, wrapS: THREE.RepeatWrapping, generateMipmaps: false }); return t; };
    this.rt = [mk(w, h), mk(w, h)]; this.w = w; this.h = h; this.cur = 0; this.job = null;
    this.env = new THREE.WebGLRenderTarget(512, 256, { type: THREE.HalfFloatType, depthBuffer: false, wrapS: THREE.RepeatWrapping, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: true });
    this.quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)); this.quad.frustumCulled = false; this.scene = new THREE.Scene(); this.scene.add(this.quad); this.cam = new THREE.Camera();
    this.mat = new THREE.ShaderMaterial({ vertexShader: FULLSCREEN_VS, fragmentShader: CLOUD_FS, uniforms: { tN3: { value: tN3 }, uS: { value: new THREE.Vector3() }, uCover: { value: 0.5 }, uOff: { value: new THREE.Vector2() } }, depthTest: false, depthWrite: false });
    this.envMat = new THREE.ShaderMaterial({ vertexShader: FULLSCREEN_VS, fragmentShader: `precision highp float; varying vec2 vUv; uniform float uEnvMode;\n${SKY_GLSL}\nvoid main(){ float az = vUv.x * 6.2831853, el = (vUv.y - .5) * 3.14159; vec3 d = vec3(sin(az) * cos(el), sin(el), -cos(az) * cos(el)); vec3 c = skyFull(normalize(vec3(d.x, max(d.y, .02), d.z)), uEnvMode, 0.); gl_FragColor = vec4(min(c, vec3(6.)), 1.); }`, uniforms: U, depthTest: false, depthWrite: false });
  }
  *bake(sun, cover, off, strips) {                  // spread over frames so the GPU never stalls
    const next = 1 - this.cur, rt = this.rt[next], u = this.mat.uniforms; u.uS.value.copy(sun); u.uCover.value = cover; u.uOff.value.set(off[0], off[1]); this.quad.material = this.mat; rt.scissorTest = true; const ac = this.r.autoClear;
    for (let i = 0; i < strips; i++) { const x0 = Math.floor(i * this.w / strips), x1 = Math.floor((i + 1) * this.w / strips); rt.scissor.set(x0, 0, x1 - x0, this.h); this.quad.material = this.mat; this.r.autoClear = false; this.r.setRenderTarget(rt); this.r.render(this.scene, this.cam); this.r.setRenderTarget(null); this.r.autoClear = ac; yield (i + 1) / strips; }
    rt.scissorTest = false; this.cur = next; U.tCloudA.value = this.rt[1 - next].texture; U.tCloudB.value = rt.texture; U.uCloudMix.value = 0;
  }
  updateEnv() { this.quad.material = this.envMat; const t = this.r.getRenderTarget(); this.r.setRenderTarget(this.env); this.r.render(this.scene, this.cam); this.r.setRenderTarget(t); }
}
