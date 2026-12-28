// Temporal anti-aliasing that also upscales: jittered low-resolution samples
// accumulate into an output-resolution history.
@group(1) @binding(0) var cur_t: texture_2d<f32>;
@group(1) @binding(1) var vel_t: texture_2d<f32>;
@group(1) @binding(2) var depth_t: texture_depth_2d;
@group(1) @binding(3) var hist_t: texture_2d<f32>;

fn tm(c: vec3f) -> vec3f { return c / (1.0 + lum(c) * 0.35); }
fn itm(c: vec3f) -> vec3f { return c / max(1.0 - lum(c) * 0.35, 0.02); }
fn ycc(c: vec3f) -> vec3f { return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), dot(c, vec3f(0.5, 0.0, -0.5)), dot(c, vec3f(-0.25, 0.5, -0.25))); }
fn rgb(c: vec3f) -> vec3f { let t = c.x - c.z; return vec3f(t + c.y, c.x + c.z, t - c.y); }

fn history(uv: vec2f) -> vec3f {
  // five-tap Catmull-Rom
  let sz = F.out_size.xy;
  let p = uv * sz;
  let c = floor(p - 0.5) + 0.5;
  let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2;
  let p0 = (c - 1.0) / sz;
  let p3 = (c + 2.0) / sz;
  let p12 = (c + w2 / w12) / sz;
  var r = vec4f(0.0);
  r += vec4f(tm(textureSampleLevel(hist_t, samp, vec2f(p12.x, p0.y), 0.0).rgb), 1.0) * (w12.x * w0.y);
  r += vec4f(tm(textureSampleLevel(hist_t, samp, vec2f(p0.x, p12.y), 0.0).rgb), 1.0) * (w0.x * w12.y);
  r += vec4f(tm(textureSampleLevel(hist_t, samp, vec2f(p12.x, p12.y), 0.0).rgb), 1.0) * (w12.x * w12.y);
  r += vec4f(tm(textureSampleLevel(hist_t, samp, vec2f(p3.x, p12.y), 0.0).rgb), 1.0) * (w3.x * w12.y);
  r += vec4f(tm(textureSampleLevel(hist_t, samp, vec2f(p12.x, p3.y), 0.0).rgb), 1.0) * (w12.x * w3.y);
  return max(r.rgb / r.a, vec3f(0.0));
}

@fragment fn fs_main(i: FsQuad) -> @location(0) vec4f {
  let uv = i.pos.xy * F.out_size.zw;
  let juv = F.jitter.xy * vec2f(0.5, -0.5);
  let q = (uv + juv) * F.size.xy;
  let base = vec2i(floor(q));
  let mx = vec2i(F.size.xy) - 1;
  let ratio = F.out_size.x / F.size.x;
  let sharp = 2.29 * mix(1.0, ratio, 0.75);

  var col = vec3f(0.0);
  var ws = 0.0;
  var best = 0.0;
  var m1 = vec3f(0.0);
  var m2 = vec3f(0.0);
  var lo = vec3f(1e9);
  var hi = vec3f(-1e9);
  var near = -1.0;
  var np = base;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let t = clamp(base + vec2i(x, y), vec2i(0), mx);
      let c = ycc(tm(textureLoad(cur_t, t, 0).rgb));
      let dl = vec2f(t) + 0.5 - q;
      let w = exp(-sharp * dot(dl, dl));
      col += c * w;
      ws += w;
      best = max(best, w);
      m1 += c;
      m2 += c * c;
      if (abs(x) + abs(y) < 2) {
        lo = min(lo, c);
        hi = max(hi, c);
        let d = textureLoad(depth_t, t, 0);
        if (d > near) { near = d; np = t; }
      }
    }
  }
  col /= ws;
  m1 /= 9.0;
  let sd = sqrt(max(m2 / 9.0 - m1 * m1, vec3f(0.0)));

  var vel = textureLoad(vel_t, np, 0).xy;
  if (near <= 0.0) { // sky moves with camera rotation only
    let far = F.cam.xyz + view_ray(uv + juv) * 4000.0;
    vel = uv - to_uv(F.prev_view_proj * vec4f(far, 1.0));
  }
  let pu = uv - vel;
  if (F.misc.z < 0.5 || any(pu < vec2f(0.0)) || any(pu > vec2f(1.0))) { return vec4f(itm(rgb(col)), 1.0); }

  let speed = length(vel * F.out_size.xy);
  var h = ycc(history(pu));
  let k = mix(1.5, 0.95, sat(speed * 0.25));
  let a = max(m1 - sd * k, min(lo, m1));
  let b = min(m1 + sd * k, max(hi, m1));
  // clip toward the middle of the box instead of clamping per channel
  let ctr = (a + b) * 0.5;
  let ext = (b - a) * 0.5 + 1e-4;
  let v = h - ctr;
  let u = abs(v / ext);
  let mu = max(u.x, max(u.y, u.z));
  if (mu > 1.0) { h = ctr + v / mu; }

  var alpha = mix(0.055, 0.14, sat(speed * 0.12));
  alpha *= mix(0.35, 1.0, sat(best * 1.15)); // trust samples that land on this pixel
  // settle flicker from sub-pixel leaves
  let dl = abs(col.x - h.x) / max(col.x, max(h.x, 0.12));
  alpha *= mix(1.0, 0.62, sat(dl));
  return vec4f(max(itm(rgb(mix(h, col, alpha))), vec3f(0.0)), 1.0);
}

// Where MetalFX takes the place of all this, it wants to know the way of the sky, too
@fragment fn fs_ways(i: FsQuad) -> @location(0) vec4f {
  let t = vec2i(i.pos.xy);
  if (textureLoad(depth_t, t, 0) > 0.0) { return vec4f(textureLoad(vel_t, t, 0).xy, 0.0, 0.0); }
  let uv = i.pos.xy / F.size.xy;
  let far = F.cam.xyz + view_ray(uv) * 4000.0;
  return vec4f(uv - F.jitter.xy * vec2f(0.5, -0.5) - to_uv(F.prev_view_proj * vec4f(far, 1.0)), 0.0, 0.0);
}
