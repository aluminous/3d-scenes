// The camp fire with its sparks and smoke, and fireflies after dark. Everything follows from the clock.
struct Mote { at: vec4f, kind: vec4f }; // position, size; kind, seed
@group(2) @binding(0) var<storage, read> motes: array<Mote>;
@group(2) @binding(1) var t_depth: texture_depth_2d;

struct SOut {
  @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) wpos: vec3f,
  @location(2) @interpolate(flat) k: vec4f, // kind, seed, age, strength
};
const NONE = vec4f(2.0, 2.0, 0.0, 1.0);

@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) i: u32) -> SOut {
  let m = motes[i]; let kind = i32(m.kind.x); let seed = m.kind.y; let t = F.cam.w;
  let r = hash3(vec3u(i, u32(kind), 5u));
  let c = vec2f(f32(vi & 1u), f32(vi >> 1u)) * 2.0 - 1.0;
  let heat = F.fire.w;
  let blow = vec3f(F.wind.x, 0.0, F.wind.y) * F.wind.z;
  var o: SOut; o.clip = NONE; o.uv = c;
  var p = m.at.xyz; var size = m.at.w; var a = F.right.xyz; var b = F.up.xyz; var len = 1.0; var age = 0.0; var strength = 1.0;
  switch (kind) {
    case 0: { // the flames: a box to march through
      if (heat < 0.02) { return o; }
      p += vec3f(0.0, 0.72, 0.0);
      let to = normalize(F.cam.xyz - p);
      p += to * size;
    }
    case 1: { // sparks
      let life = 1.3 + 1.9 * r.x; let clock = t / life + seed;
      age = fract(clock); let r2 = hash3(vec3u(i, u32(floor(clock)) & 0xffffu, 7u));
      strength = heat * step(r2.z, 0.75) * smoothstep(1.0, 0.55, age) * smoothstep(0.0, 0.05, age);
      if (strength < 0.02) { return o; }
      let s = age * life; let wave = vec3f(sin(s * 5.0 + r.y * 40.0), 0.0, cos(s * 4.1 + r.z * 40.0)) * 0.09 * s;
      p += vec3f((r2.x - 0.5) * 0.36, 0.25, (r2.y - 0.5) * 0.36) + vec3f(0.0, (1.5 + r2.x) * s * (1.0 - 0.22 * age), 0.0) + wave * 1.6 + blow * (0.045 * s * s);
      let v = vec3f(wave.x * 4.0, 1.4, wave.z * 4.0) + blow * 0.09 * s;
      let to = normalize(F.cam.xyz - p); let vv = v - to * dot(v, to);
      b = normalize(vv + vec3f(1e-4)); a = normalize(cross(b, to)); len = 2.6;
    }
    case 2: { // smoke
      let life = 7.5; let clock = t / life + seed;
      age = fract(clock); let r2 = hash3(vec3u(i, u32(floor(clock)) & 0xffffu, 9u));
      let s = age * life;
      p += vec3f((r2.x - 0.5) * 0.2, 0.45 + 0.75 * s * (1.0 - 0.25 * age), (r2.y - 0.5) * 0.2)
         + vec3f(sin(s * 0.9 + seed * 30.0), 0.0, cos(s * 0.8 + seed * 50.0)) * 0.12 * s * 0.4 + blow * (0.055 * s + 0.010 * s * s);
      size *= 0.35 + 2.6 * age;
      strength = smoothstep(0.0, 0.12, age) * sq(1.0 - age) * mix(0.5, 1.0, sat(heat));
      let turn = (r2.z - 0.5) * 2.0 * s * 0.35 + seed * 6.0;
      let ca = cos(turn); let sa = sin(turn);
      a = F.right.xyz * ca + F.up.xyz * sa; b = F.up.xyz * ca - F.right.xyz * sa;
    }
    default: { // fireflies
      let night = F.key_col.w;
      let blink = pow(sat(sin(t * (0.9 + 0.9 * r.x) + seed * 70.0)), 6.0);
      strength = night * blink;
      if (strength < 0.01) { return o; }
      let q = t * (0.22 + 0.2 * r.y) + seed * 60.0;
      p += vec3f(sin(q) + 0.5 * sin(q * 2.3 + 1.0), 0.45 * sin(q * 1.7 + r.z * 9.0), cos(q * 0.9) + 0.5 * sin(q * 1.9)) * 0.9;
    }
  }
  let dist = distance(p, F.cam.xyz);
  if (kind == 1 || kind >= 3) { // never thinner than a pixel, but fainter
    let least = dist * F.up.w * 2.0 * F.res.w * 0.9;
    let grown = max(size, least); strength *= sq(size / grown); size = grown;
  }
  p += (a * c.x + b * (c.y * len)) * size;
  o.clip = F.vp * vec4f(p, 1.0); o.wpos = p; o.k = vec4f(f32(kind), seed, age, strength);
  return o;
}

fn fnoise(uv: vec2f) -> vec4f { return textureSampleLevel(t_noise, s_rep, uv, 0.0); }

// A wood fire is a handful of tongues, each rooted somewhere among the logs. They reach up, narrow, break off and
// begin again. For one of them: where its foot stands, how tall it is just now, and how wide.
const TONGUES = 7u;
fn tongue(k: u32, t: f32) -> vec4f {
  let h = hash3(vec3u(k, 3u, 11u)); let a = f32(k) * 2.399 + h.x;
  let first = k == 0u;
  let slow = fnoise(vec2f(t * 0.13 + h.z, f32(k) * 0.37 + 0.1)).r;
  let beat = sin(t * (6.5 + 4.0 * h.y) + h.x * 40.0);
  let tall = select(0.50 + 0.25 * h.y, 0.92, first) * (0.40 + 1.05 * slow + 0.13 * beat);
  return vec4f(vec2f(cos(a), sin(a)) * select(0.09 + 0.07 * h.y, 0.02, first), tall, select(0.070, 0.105, first) * (0.85 + 0.3 * h.z));
}

// How deep a point above the logs lies inside the nearest tongue, in metres, and how far up that tongue.
fn flame(p: vec3f, t: f32, tongues: ptr<function, array<vec4f, 7>>) -> vec2f {
  var best = vec2f(-1.0, 0.0);
  let lean = F.wind.xy * (F.wind.z * 0.030 * p.y * p.y);
  for (var k = 0u; k < TONGUES; k += 1u) {
    let g = (*tongues)[k]; let x = p.y / g.z;
    if (x >= 1.0 || x < 0.0) { continue; }
    // bends and bulges that climb with the hot air
    let ph = f32(k) * 1.7;
    let sway = vec2f(sin(p.y * 7.5 - t * 9.5 + ph), cos(p.y * 6.3 - t * 8.3 + ph * 2.3)) * (0.13 * p.y);
    let neck = 1.0 + 0.42 * sin(p.y * 11.0 - t * 14.5 + ph * 3.1) * smoothstep(0.15, 0.75, x);
    let r = g.w * (0.60 + 1.60 * x) * pow(1.0 - x, 1.1) * neck;
    let d = r - distance(p.xz, g.xy * (1.0 - 0.7 * x) + sway + lean);
    if (d > best.x) { best = vec2f(d, x); }
  }
  return best;
}

const SPARK = -0.01; // alpha that marks a pixel for the temporal filter; as good as nothing when blended

@fragment fn fs(i: SOut) -> @location(0) vec4f {
  let r2 = dot(i.uv, i.uv);
  if (r2 > 1.0) { discard; }
  let kind = i32(i.k.x);
  let zs = lin_z(textureLoad(t_depth, vec2i(i.clip.xy), 0));
  let ray = i.wpos - F.cam.xyz; let dist = length(ray); let v = ray / dist;
  let gap = zs - lin_z(i.clip.z);
  if (kind == 0) {
    // march through the upright cylinder that holds the fire
    let o = F.cam.xyz - F.fire.xyz - vec3f(0.0, 0.05, 0.0); let t = F.cam.w;
    let oc = o.xz - F.wind.xy * (F.wind.z * 0.012);
    let a = max(dot(v.xz, v.xz), 1e-5); let b = dot(oc, v.xz) / a; let q = b * b - (dot(oc, oc) - 0.16) / a;
    if (q <= 0.0) { discard; }
    let h = sqrt(q); let up = 1.0 / select(v.y, 1e-4, abs(v.y) < 1e-4);
    let y0 = -o.y * up; let y1 = (1.45 - o.y) * up;
    let near = max(max(-b - h, min(y0, y1)), 0.05);
    let far = min(min(-b + h, max(y0, y1)), zs * length(view_ray(i.clip.xy * F.res.zw)));
    if (far <= near) { discard; }
    var tongues: array<vec4f, 7>;
    for (var k = 0u; k < TONGUES; k += 1u) { tongues[k] = tongue(k, t); }
    let steps = 32.0; let ds = (far - near) / steps;
    var e = vec3f(0.0); var thick = 0.0;
    var s = near + ds * grain(i.clip.xy);
    for (var k = 0.0; k < steps; k += 1.0) {
      let p = o + v * s; let y = p.y / (0.55 + 0.45 * sat(F.fire.w));
      let f = flame(vec3f(p.x, y, p.z), t, &tongues);
      let full = smoothstep(0.0, max(0.014, ds * 0.8), f.x + 0.004);
      if (full > 0.0) {
        // brightest in the thin sheet around each tongue, redder where it cools towards the tip
        let cool = sat(f.y * 1.05 - 0.15);
        let g = full * ds * mix(1.0, 0.5, smoothstep(0.015, 0.06, f.x));
        e += mix(vec3f(1.0, 0.46, 0.115), vec3f(1.0, 0.24, 0.035), cool) * (g * mix(2.6, 1.7, cool));
        thick += g;
      }
      s += ds;
    }
    // the eye opens up at night: less is enough then, and keeps the tongues of flame apart
    let k = F.fire.w * mix(0.85, 5.2, smoothstep(-0.04, 0.40, F.sun.y));
    return vec4f(e * k, 1.0 - exp(-thick * 7.0));
  }
  if (kind == 2) {
    let n = fnoise(i.uv * 0.16 + i.k.y * 7.0 + i.k.z * 0.10);
    let n2 = fnoise(i.uv * 0.40 + i.k.y * 3.0 - i.k.z * 0.13);
    let a = sq(1.0 - r2) * smoothstep(0.28, 0.72, n.r * 0.65 + n2.b * 0.35 + 0.05) * i.k.w * 0.20 * sat(gap / 0.4) * smoothstep(0.3, 1.2, dist);
    let c = dot(v, F.key.xyz);
    let sun = F.key_col.rgb * shadow_hard(i.wpos) * cloud_shade(i.wpos);
    let l = sun * (0.05 + 0.30 * pow(sat(0.5 + 0.5 * c), 5.0)) + ambient(vec3f(0.0, 1.0, 0.0)) * 0.7 + fire_at(i.wpos, normalize(F.fire.xyz - i.wpos)) * 0.10;
    return vec4f(l * vec3f(0.92, 0.95, 1.0) * a, a);
  }
  if (gap < -0.02) { discard; }
  let soft = smoothstep(1.0, 0.0, r2);
  if (kind == 1) { return vec4f(vec3f(1.0, 0.42, 0.08) * (i.k.w * soft * 9.0 * (1.0 - 0.6 * i.k.z)), SPARK); }
  return vec4f(vec3f(0.55, 1.0, 0.16) * (i.k.w * (soft * soft) * 0.55), SPARK);
}
