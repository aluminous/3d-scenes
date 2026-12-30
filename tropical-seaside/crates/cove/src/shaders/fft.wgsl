// Wind waves: a directional spectrum advanced in time and turned into three tiling patches by
// inverse FFT. Each complex pair packs two real fields.
//   a.xy: horizontal displacement x + i z,  a.zw: height + i squeeze

@group(1) @binding(0) var<storage, read_write> h0: array<vec4f>;    // amplitude, angular frequency, used
@group(1) @binding(1) var<storage, read_write> data: array<vec4f>;
@group(1) @binding(2) var<uniform> P: vec4u;                        // patch, axis, first line to transform

fn band(c: u32) -> vec2f { // wave numbers each patch is responsible for
  return array<vec2f, 3>(vec2f(1.9, 400.0), vec2f(0.32, 1.9), vec2f(0.075, 0.32))[c];
}
fn wave(i: vec2u) -> vec2f { let n = vec2i(i); return vec2f(select(n, n - i32(N), n >= vec2i(i32(N) / 2))); }

fn gauss(p: vec3u) -> vec2f {
  let r = hash3(p);
  let m = sqrt(-2.0 * log(max(r.x, 1e-6))); let a = TAU * r.y;
  return m * vec2f(cos(a), sin(a));
}

@compute @workgroup_size(8, 8, 3)
fn cs_init(@builtin(global_invocation_id) id: vec3u) {
  let c = id.z; let l = tile(i32(c));
  let k = wave(id.xy) * TAU / l; let km = length(k);
  let b = band(c);
  var o = vec4f(0.0);
  if (km >= b.x && km < b.y) {
    let g = 9.81; let u = max(F.wind.z, 0.6);
    // capillary ripples travel faster than gravity alone allows
    var w = sqrt(g * km * (1.0 + km * km / 134000.0));
    // young wind sea over a short fetch
    let fetch = 9000.0;
    let wp = 22.0 * pow(g * g / (u * fetch), 1.0 / 3.0);
    let alpha = 0.076 * pow(u * u / (fetch * g), 0.22);
    let sig = select(0.09, 0.07, w <= wp);
    let r = exp(-sq(w - wp) / (2.0 * sig * sig * wp * wp));
    var s = alpha * g * g / pow(w, 5.0) * exp(-1.25 * pow(wp / w, 4.0)) * pow(3.3, r);
    // short waves keep some energy even in a light breeze: that sparkle is what makes caustics
    s += 0.00055 * g * g / pow(w, 5.0) * smoothstep(1.2, 4.5, w) * smoothstep(0.0, 2.0, u) * 6.0;
    let dir = dot(k / km, F.wind.xy);
    let spread = select(4.0, 1.6, w > wp * 2.5);
    let dd = pow(max(0.5 + 0.5 * dir, 0.0), spread) * (spread * 0.35 + 0.6) / PI;
    let dk = TAU / l;
    // a little swell from elsewhere, so the open sea never looks combed
    s += 0.018 * exp(-sq(w - 0.95) / 0.03);
    let s2 = s * dd * (0.5 * g / w) / km * exp(-km * km * 0.0005);
    w = max(round(w * LAP / TAU), 1.0) * TAU / LAP; // every wave goes round in a lap
    o = vec4f(gauss(vec3u(id.xy, c + 71u)) * sqrt(s2) * dk * 0.5, w, 1.0);
  }
  h0[(c * N + id.y) * N + id.x] = o;
}

@compute @workgroup_size(8, 8, 3)
fn cs_time(@builtin(global_invocation_id) id: vec3u) {
  let c = id.z; let l = tile(i32(c));
  let i = (c * N + id.y) * N + id.x;
  let m = (c * N + ((N - id.y) % N)) * N + ((N - id.x) % N);
  let a = h0[i]; let b = h0[m];
  if (a.w == 0.0) { data[i] = vec4f(0.0); return; } // not a wave this patch has
  let k = wave(id.xy) * TAU / l; let km = max(length(k), 1e-4);
  let t = F.cam.w;
  let cs = vec2f(cos(a.z * t), sin(a.z * t)); let cm = vec2f(cos(b.z * t), sin(b.z * t));
  // h(k) = h0(k) e^{-iwt} + conj(h0(-k)) e^{iwt}
  let h = vec2f(a.x * cs.x + a.y * cs.y, a.y * cs.x - a.x * cs.y) + vec2f(b.x * cm.x + b.y * cm.y, b.x * cm.y - b.y * cm.x);
  let ih = vec2f(-h.y, h.x);
  // points crowd towards crests: displacement i k/|k| h, whose convergence is |k| h
  let dx = ih * (k.x / km); let dz = ih * (k.y / km);
  let sq_ = h * km;
  data[i] = vec4f(dx.x - dz.y, dx.y + dz.x, h.x - sq_.y, h.y + sq_.x);
}

var<workgroup> line: array<vec4f, N>;

fn cmul2(a: vec4f, w: vec2f) -> vec4f {
  return vec4f(a.x * w.x - a.y * w.y, a.x * w.y + a.y * w.x, a.z * w.x - a.w * w.y, a.z * w.y + a.w * w.x);
}

// One line of the patch per workgroup, radix 2, in place.
@compute @workgroup_size(HALF)
fn cs_fft(@builtin(workgroup_id) g: vec3u, @builtin(local_invocation_index) li: u32) {
  let base = P.x * N * N; let row = P.y == 0u;
  let y = (g.x + P.z) % N;
  for (var k = 0u; k < 2u; k++) {
    let i = li * 2u + k;
    let r = reverseBits(i) >> (32u - LOG);
    line[i] = data[base + select(r * N + y, y * N + r, row)];
  }
  workgroupBarrier();
  for (var s = 0u; s < LOG; s++) {
    let h = 1u << s;
    let j = li & (h - 1u);
    let i0 = ((li >> s) << (s + 1u)) + j;
    let a = TAU * f32(j) / f32(h * 2u);
    let t = cmul2(line[i0 + h], vec2f(cos(a), sin(a)));
    let q = line[i0];
    line[i0] = q + t; line[i0 + h] = q - t;
    workgroupBarrier();
  }
  for (var k = 0u; k < 2u; k++) {
    let i = li * 2u + k;
    data[base + select(i * N + y, y * N + i, row)] = line[i];
  }
}
