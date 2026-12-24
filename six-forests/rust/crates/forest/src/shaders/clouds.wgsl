// The clouds as a dome over the forest: rgb is the light they send down, alpha how much of the sky shows through
#include haze
#include screen
fn cloud_density(p: vec3f, fine: bool) -> f32 {
  let h = (p.y - CB) / (CT - CB);
  if (h < 0.0 || h > 1.0) { return 0.0; }
  let cover = (cover_at(p.xz) - 0.28) * 1.39;
  if (cover < 0.01) { return 0.0; }
  let q = p - vec3f(F.gust.x, 0.0, F.gust.z) * 6.0;
  let profile = smoothstep(0.0, 0.08, h) * (1.0 - smoothstep(0.22, 1.0, h / (0.22 + 0.78 * cover)));
  let s = cover * profile * 1.06 - (1.0 - noise(q * 0.0011).r) * 0.62;
  if (s <= 0.0) { return 0.0; }
  var e = noise(q * 0.0052 + F.time * 0.0008).g;
  if (fine) {
    let curl = vec3f(noise(q * 0.0031).r, noise(q * 0.0031 + 0.5).r, 0.0) - 0.5;
    e = e * 0.62 + 0.38 * noise((q + curl * 90.0) * 0.0165 + F.time * 0.002).g;
  }
  return saturate(s * 1.9 - (1.0 - e) * 0.62 * (1.0 - s * 0.75));
}
// Light sent to the eye from inside a cloud: the sun through what lies in front of it, and the sky above and below
fn cloud_light(p: vec3f, ph: f32, above: vec3f, below: vec3f) -> vec3f {
  var od = 0.0;
  for (var j = 1; j < 5; j++) {
    od += cloud_density(p + F.cloud_l * f32(j * j) * 13.0, false) * 13.0 * f32(2 * j - 1);
  }
  od *= 0.034;
  let beam = exp(-od) * 0.72 + exp(-od * 0.22) * 0.28;
  let powder = 1.0 - exp(-od * 2.0 - 0.35);
  let h = (p.y - CB) / (CT - CB);
  let sky = mix(below, above, smoothstep(0.0, 0.9, h)) * (0.55 + 0.45 * h) * (1.0 - 0.45 * F.cover);
  return F.cloud_sun * beam * ph * powder * 2.4 + sky;
}
fn cumulus(d: vec3f, t0: f32, ph: f32, dither: f32) -> vec4f {
  const N = 30;
  let ds = (min((CT - 20.0) / d.y, t0 + 2600.0) - t0) / f32(N);
  let patches = noise(vec3f((F.cam.xz + d.xz / d.y * 900.0 - F.gust.xz * 6.0) * 0.00045, 0.62)).r;
  let above = F.amb[2].rgb * 1.7 * (0.5 + 1.1 * smoothstep(0.3, 0.7, patches));
  let below = mix(F.amb[0].rgb + F.amb[1].rgb, F.amb[4].rgb + F.amb[5].rgb, 0.5) * 0.75;
  var light = vec3f(0.0);
  var clear = 1.0;
  var t = t0 + ds * dither;
  for (var i = 0; i < N; i++) {
    let p = vec3f(F.cam.x, 20.0, F.cam.z) + d * t;
    let k = cloud_density(p, true);
    if (k > 0.003) {
      let e = exp(-k * ds * 0.034);
      light += clear * (1.0 - e) * cloud_light(p, ph, above, below);
      clear *= e;
      if (clear < 0.01) { break; }
    }
    t += ds;
  }
  return vec4f(light, clear);
}
// Eight kilometres up: combed into fibres by the wind, and still in the sun after the valley has lost it
fn cirrus(d: vec3f) -> f32 {
  let far = F.cam.xz + d.xz / max(d.y, 0.03) * 5200.0;
  let p = vec2f(dot(far, vec2f(0.86, 0.51)), dot(far, vec2f(-0.51, 0.86))) + F.gust.xz * 7.0;
  let c1 = noise(oblique(p * vec2f(0.00005, 0.00012)) + 0.15).r;
  let q = p + vec2f(0.0, c1 * 1500.0);
  let c2 = noise(oblique(q * vec2f(0.00010, 0.00056)) + 0.52).r;
  let c3 = noise(oblique((q + vec2f(0.0, c2 * 260.0)) * vec2f(0.00026, 0.0018)) + 0.81).r;
  let fibres = smoothstep(0.22, 0.80, c2 * 0.62 + c3 * 0.38 + 0.10);
  return smoothstep(0.40, 0.72, c1) * fibres * 0.62 * (1.0 - F.cover * 0.95);
}
@fragment fn fs_clouds(v: Screen) -> @location(0) vec4f {
  let q = v.uv * 2.0 - 1.0;
  let r2 = dot(q, q);
  if (r2 > 1.06) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  let d = normalize(vec3f(2.0 * q.x, max(1.0 - r2, 0.02), 2.0 * q.y));
  let c = dot(d, F.cloud_l);
  let ph = mix(hg(c, 0.72), hg(c, -0.2), 0.35) + 0.6 * hg(c, 0.94) * 0.4;
  let t0 = (CB - 20.0) / d.y;
  var cloud = vec4f(0.0, 0.0, 0.0, 1.0);
  if (F.cover > 0.02) { cloud = cumulus(d, t0, ph, ign(v.pos.xy)); }
  let near = exp(-max(t0 - 1500.0, 0.0) / 9000.0); // far ones fade into the sky
  var light = mix(sky_lut(d) * (1.0 - cloud.a), cloud.rgb, near);
  let high = cirrus(d);
  light += cloud.a * high * (F.cirrus * (0.06 + ph * 0.42) + F.amb[2].rgb * 0.55) * smoothstep(0.02, 0.16, d.y);
  light *= mix(vec3f(1.0), vec3f(0.90, 0.99, 1.10), F.cover * F.cover);
  return vec4f(light, cloud.a * (1.0 - high * 0.62));
}
