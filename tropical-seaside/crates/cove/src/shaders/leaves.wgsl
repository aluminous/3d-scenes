// Paints sprays of leaves into an atlas: colour with coverage, and normal with translucency and gloss.
struct Leaf {
  a: vec4f, // base, angle, length
  b: vec4f, // half width, shape, bend, height above the card
  c: vec4f, // tone, kind of colour, tilt
};
@group(0) @binding(0) var<storage, read> leaves: array<Leaf>;
@group(0) @binding(1) var<storage, read> bins: array<u32>; // per cell: first, count; then leaf numbers
@group(0) @binding(2) var out_c: texture_storage_2d_array<rgba8unorm, write>;
@group(0) @binding(3) var out_n: texture_storage_2d_array<rgba8unorm, write>;

fn hash(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2f) -> f32 {
  let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), u.x), u.y);
}

fn outline(v: f32, shape: i32) -> f32 {
  switch (shape) {
    case 0: { return pow(sin(3.14159 * pow(v, 0.80)), 0.85); }                       // elliptic, pointed
    case 1: { return pow(v, 0.72) * sqrt(max(1.0 - pow(v, 7.0), 0.0)) * 1.05; }      // widest near a round tip
    case 2: { return pow(sin(3.14159 * pow(v, 0.62)), 0.75); }                       // lance
    case 3: { return sqrt(max(1.0 - sq(v * 2.0 - 1.0), 0.0)) * (0.55 + 0.45 * v); }  // petal
    case 4: { return pow(sin(3.14159 * pow(v, 0.52)), 0.62) * (1.0 - 0.35 * v); }    // heart
    default: { return 1.0 - 0.55 * v; }                                              // stem
  }
}
fn sq(x: f32) -> f32 { return x * x; }

struct Local { d: f32, u: f32, v: f32 };
fn local(l: Leaf, p: vec2f) -> Local {
  let q = p - l.a.xy; let s = sin(l.a.z); let c = cos(l.a.z); let len = l.a.w;
  let y = dot(q, vec2f(c, s)); let v = y / len;
  let x = dot(q, vec2f(-s, c)) - l.b.z * len * v * v;
  let shape = i32(l.b.y);
  if (v <= 0.0) { return Local(-length(vec2f(y, x)), 0.0, 0.0); }
  if (v >= 1.0) { return Local(-length(vec2f(y - len, x)), 0.0, 1.0); }
  let w = l.b.x * outline(v, shape);
  return Local((w - abs(x)) * 0.9, x / max(w, 1e-4), v);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let n = f32(textureDimensions(out_c).x);
  let p = vec2f(f32(id.x) + 0.5, n - f32(id.y) - 0.5) / n;
  let cell = min(vec2u(p * f32(BINS)), vec2u(BINS - 1u));
  let at = ((id.z * BINS + cell.y) * BINS + cell.x) * 2u;
  let r = vec2u(bins[at], bins[at] + bins[at + 1u]);
  if (r.x == r.y) { // nothing near: leave a dark green under the empty part so edges do not fringe
    textureStore(out_c, id.xy, i32(id.z), vec4f(0.20, 0.30, 0.14, 0.0));
    textureStore(out_n, id.xy, i32(id.z), vec4f(0.5, 0.5, 0.5, 0.3));
    return;
  }
  var top = -1; var top_h = -1e9; var near = i32(bins[r.x]); var near_d = -1e9; var a = 0.0;
  for (var j = r.x; j < r.y; j++) {
    let i = bins[j];
    let q = local(leaves[i], p);
    a = max(a, clamp(q.d * n * 0.8 + 0.5, 0.0, 1.0));
    if (q.d > 0.0 && leaves[i].b.w > top_h) { top = i32(i); top_h = leaves[i].b.w; }
    if (q.d > near_d) { near_d = q.d; near = i32(i); }
  }
  if (top < 0) { top = near; top_h = leaves[near].b.w; }
  let l = leaves[top]; let q = local(l, p);
  // leaves above cast soft shade on those below
  var dark = 0.0;
  for (var j = r.x; j < r.y; j++) {
    let i = bins[j];
    let h = leaves[i].b.w - top_h;
    if (h <= 0.0 || i32(i) == top) { continue; }
    let e = -local(leaves[i], p + vec2f(-0.006, 0.010)).d;
    dark = max(dark, (1.0 - smoothstep(-0.004, 0.030, e)) * min(h * 3.0 + 0.35, 1.0));
  }
  let u = clamp(q.u, -1.0, 1.0); let v = q.v; let au = abs(u);
  let kind = i32(l.c.y); let hue = fract(l.c.y); let tone = l.c.x;
  let mott = noise(p * 46.0) * 0.6 + noise(p * 118.0) * 0.4;
  let freq = 34.0;
  let vein = smoothstep(0.80, 1.0, cos((v - au * 0.22) * freq)) * (1.0 - au * 0.7) * smoothstep(0.02, 0.1, v);
  let rib = smoothstep(0.13, 0.03, au);
  var c: vec3f; var through = 0.85; var gloss = 0.75;
  switch (kind) {
    case 0: { // living green, from deep to young and yellowing
      let deep = vec3f(0.022, 0.062, 0.018); let mid = vec3f(0.056, 0.118, 0.028); let young = vec3f(0.140, 0.205, 0.042); let old = vec3f(0.38, 0.29, 0.050);
      c = mix(deep, mid, smoothstep(0.0, 0.5, tone)); c = mix(c, young, smoothstep(0.5, 1.0, tone));
      c = mix(c, old, smoothstep(0.55, 1.0, hue));
      c *= 0.84 + 0.32 * mott;
      c = mix(c, c * 1.7 + vec3f(0.035, 0.045, 0.008), max(rib * 0.65 * (1.0 - v * 0.6), vein * 0.22));
      c = mix(c, c * vec3f(1.25, 1.05, 0.75), smoothstep(0.75, 1.0, au) * 0.6);
      // the odd blemish
      c = mix(c, vec3f(0.17, 0.10, 0.04), smoothstep(0.80, 0.90, noise(p * 23.0 + tone * 50.0)) * 0.55);
      through -= 0.35 * rib + 0.12 * vein;
    }
    case 1: { // white petals, blushing at the base
      c = mix(vec3f(0.80, 0.72, 0.62), vec3f(0.93, 0.92, 0.88), smoothstep(0.05, 0.45, v)) * (0.90 + 0.10 * mott); through = 0.6; gloss = 0.1;
    }
    case 2: { c = vec3f(0.80, 0.55, 0.08) * (0.7 + 0.5 * mott); through = 0.3; gloss = 0.1; } // stamens
    case 3: { c = mix(vec3f(0.10, 0.070, 0.045), vec3f(0.20, 0.155, 0.095), tone) * (0.7 + 0.6 * mott); through = 0.0; gloss = 0.1; } // twig
    case 4: { // dry leaf
      c = mix(vec3f(0.17, 0.095, 0.045), vec3f(0.46, 0.30, 0.13), tone) * (0.7 + 0.6 * mott);
      c = mix(c, c * 0.6, vein * 0.5); through = 0.45; gloss = 0.15;
    }
    default: { c = mix(vec3f(0.09, 0.15, 0.03), vec3f(0.17, 0.22, 0.06), tone) * (0.8 + 0.4 * mott); through = 0.2; gloss = 0.4; } // green stem
  }
  c *= 1.0 - 0.62 * dark;
  if (id.z >= CLUMPS) { c *= mix(0.30, 1.12, smoothstep(0.1, 2.0, top_h)) * (1.0 - 0.25 * dark); }
  c *= mix(0.80, 1.05, smoothstep(0.0, 0.35, v)); // darker where leaves crowd at the twig
  // shape: folded along the rib, arching towards the tip, tilted as a whole
  let s = sin(l.a.z); let k = cos(l.a.z);
  let across = vec2f(-s, k); let along = vec2f(k, s);
  var g = l.c.zw + across * (sign(u) * 0.26 + u * 0.22) + along * (v - 0.35) * 0.55;
  if (kind == 3 || kind == 5) { g = across * u * 0.9; }
  g += across * sin((v - au * 0.22) * freq) * 0.10 * (1.0 - au) * f32(kind == 0);
  g += (vec2f(noise(p * 90.0), noise(p * 90.0 + 31.0)) - 0.5) * 0.18;
  let nn = normalize(vec3f(g, 1.0));
  textureStore(out_c, id.xy, i32(id.z), vec4f(sqrt(clamp(c, vec3f(0.0), vec3f(1.0))), a));
  textureStore(out_n, id.xy, i32(id.z), vec4f(nn.x * 0.5 + 0.5, 0.5 - nn.y * 0.5, clamp(through, 0.0, 1.0) * (1.0 - 0.25 * dark), gloss));
}
