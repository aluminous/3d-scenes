// Bloom pyramid, eye adaptation and the final grade.
@group(1) @binding(0) var src_t: texture_2d<f32>;

@fragment fn fs_down(i: FsQuad) -> @location(0) vec4f {
  let px = 1.0 / vec2f(textureDimensions(src_t));
  let u = i.uv;
  let s = textureSampleLevel(src_t, samp, u, 0.0).rgb * 0.125;
  var c = s;
  c += (textureSampleLevel(src_t, samp, u + px * vec2f(-1.0, -1.0), 0.0).rgb + textureSampleLevel(src_t, samp, u + px * vec2f(1.0, -1.0), 0.0).rgb
      + textureSampleLevel(src_t, samp, u + px * vec2f(-1.0, 1.0), 0.0).rgb + textureSampleLevel(src_t, samp, u + px * vec2f(1.0, 1.0), 0.0).rgb) * 0.125;
  c += (textureSampleLevel(src_t, samp, u + px * vec2f(-2.0, 0.0), 0.0).rgb + textureSampleLevel(src_t, samp, u + px * vec2f(2.0, 0.0), 0.0).rgb
      + textureSampleLevel(src_t, samp, u + px * vec2f(0.0, -2.0), 0.0).rgb + textureSampleLevel(src_t, samp, u + px * vec2f(0.0, 2.0), 0.0).rgb) * 0.0625;
  c += (textureSampleLevel(src_t, samp, u + px * vec2f(-2.0, -2.0), 0.0).rgb + textureSampleLevel(src_t, samp, u + px * vec2f(2.0, -2.0), 0.0).rgb
      + textureSampleLevel(src_t, samp, u + px * vec2f(-2.0, 2.0), 0.0).rgb + textureSampleLevel(src_t, samp, u + px * vec2f(2.0, 2.0), 0.0).rgb) * 0.03125;
  return vec4f(min(c, vec3f(400.0)), 1.0);
}
@fragment fn fs_up(i: FsQuad) -> @location(0) vec4f {
  let px = 1.0 / vec2f(textureDimensions(src_t));
  var c = vec3f(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let w = (2.0 - f32(abs(x))) * (2.0 - f32(abs(y))) / 16.0;
      c += textureSampleLevel(src_t, samp, i.uv + px * vec2f(f32(x), f32(y)), 0.0).rgb * w;
    }
  }
  return vec4f(c, 1.0);
}

@fragment fn fs_stretch(i: FsQuad) -> @location(0) vec4f { return textureSampleLevel(src_t, samp, i.uv, 0.0); }

struct Eye { ev: f32 };
@group(1) @binding(1) var<storage, read_write> eye: Eye;
@compute @workgroup_size(1)
fn cs_expose() {
  // centre-weighted log average over a coarse grid
  var s = 0.0;
  var w = 0.0;
  for (var y = 0; y < 14; y++) {
    for (var x = 0; x < 24; x++) {
      let u = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(24.0, 14.0);
      let c = u - vec2f(0.5, 0.54);
      let k = exp(-dot(c, c) * 3.2);
      s += clamp(log2(max(lum(textureSampleLevel(src_t, samp, u, 0.0).rgb), 1e-5)), -9.0, 5.0) * k;
      w += k;
    }
  }
  let avg = s / w;
  // keep a little of the scene's own key so night stays night
  let t = clamp(log2(0.25) - avg * 0.86 - 0.14 * 1.3, -4.0, 6.6) + F.misc.y;
  if (F.misc.z < 0.5 || F.time.z < 3.0) { eye.ev = t; } else { eye.ev = mix(eye.ev, t, 1.0 - exp(-F.time.y * 1.6)); }
}

@group(1) @binding(2) var bloom_t: texture_2d<f32>;
@group(1) @binding(3) var<storage, read> eye_r: Eye;
struct Grade { a: vec4f, b: vec4f }; // bloom, vignette, grain, sharpen | saturation, contrast, warmth, fade
@group(1) @binding(4) var<uniform> grade: Grade;

// AgX (Troy Sobotka), Benjamin Wrensch's polynomial fit.
fn agx(cin: vec3f) -> vec3f {
  let m = mat3x3f(0.842479062253094, 0.0423282422610123, 0.0423756549057051,
                  0.0784335999999992, 0.878468636469772, 0.0784336,
                  0.0792237451477643, 0.0791661274605434, 0.879142973793104);
  var v = m * max(cin, vec3f(1e-10));
  v = clamp((log2(v) + 12.47393) / 16.5, vec3f(0.0), vec3f(1.0));
  let x2 = v * v;
  let x4 = x2 * x2;
  v = 15.5 * x4 * x2 - 40.14 * x4 * v + 31.96 * x4 - 6.868 * x2 * v + 0.4298 * x2 + 0.1191 * v - 0.00232;
  return v;
}
fn agx_end(vin: vec3f) -> vec3f {
  let m = mat3x3f(1.19687900512017, -0.0528968517574562, -0.0529716355144438,
                  -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
                  -0.0990297440797205, -0.0989611768448433, 1.15107367264116);
  return m * vin; // already display values: the 2.2 of the fit and of the screen cancel out
}

@fragment fn fs_final(i: FsQuad) -> @location(0) vec4f {
  let u = i.uv;
  let px = F.out_size.zw;
  var c = textureSampleLevel(src_t, samp, u, 0.0).rgb;
  // contrast-adaptive sharpening
  let a = textureSampleLevel(src_t, samp, u + vec2f(px.x, 0.0), 0.0).rgb;
  let b = textureSampleLevel(src_t, samp, u - vec2f(px.x, 0.0), 0.0).rgb;
  let d = textureSampleLevel(src_t, samp, u + vec2f(0.0, px.y), 0.0).rgb;
  let e = textureSampleLevel(src_t, samp, u - vec2f(0.0, px.y), 0.0).rgb;
  let mn = min(lum(c), min(min(lum(a), lum(b)), min(lum(d), lum(e))));
  let mx = max(lum(c), max(max(lum(a), lum(b)), max(lum(d), lum(e))));
  let k = grade.a.w * sqrt(sat(min(mn, 4.0) / max(mx, 1e-4)));
  c = max(c + (c * 4.0 - a - b - d - e) * k * 0.25, vec3f(0.0));

  c = mix(c, textureSampleLevel(bloom_t, samp, u, 0.0).rgb, grade.a.x);
  c *= exp2(eye_r.ev);
  let q = (u - 0.5) * vec2f(1.0, 0.92);
  c *= mix(1.0, 1.0 - smoothstep(0.18, 0.95, dot(q, q) * 2.2), grade.a.y);

  // warm lights, cool shadows
  let l = lum(c);
  let w = grade.b.z;
  c *= mix(vec3f(1.0 - 0.05 * w, 1.0, 1.0 + 0.09 * w), vec3f(1.0 + 0.09 * w, 1.0, 1.0 - 0.12 * w), smoothstep(0.02, 0.6, l));

  let by = above(c);
  var v = agx(c / by);
  v = pow(max(v, vec3f(0.0)), vec3f(grade.b.y));
  let y = lum(v);
  v = y + (v - y) * grade.b.x;
  var o = sat3(agx_end(v));
  let g = hash21(i.pos.xy + fract(F.time.z * 0.618) * 517.0) - 0.5;
  o += g * (grade.a.z * (1.0 - 0.6 * lum(o)) + 1.0 / 255.0);
  return vec4f(brighter(sat3(o * (1.0 - grade.b.w)), by), 1.0);
}
