// Lakes and puddles, painted over the picture of the land. What they mirror is looked up in that same picture. On the
// land, this also puts in the shadows of small things. The alpha of the result is the distance to what is seen, negative
// where rain beats the water: the anti-aliasing keeps the rings sharp there
#include night
#include view
#include screen
@group(1) @binding(0) var t_scene: texture_2d<f32>;  // alpha: above 1 in puddles, below 1 in the sun, see `in_scene`
@group(1) @binding(1) var t_depth: texture_2d<f32>;
@group(1) @binding(2) var t_ao: texture_2d<f32>;

fn depth_at(uv: vec2f) -> f32 { return textureLoad(t_depth, texel(uv, F.res), 0).r; }
fn scene_at(uv: vec2f) -> vec3f { return textureSampleLevel(t_scene, s_lin, uv, 0.0).rgb; }

// Where a point relative to the camera falls on the picture; w = 0 makes it a direction. A little past the left or
// right edge the wood goes on much as it was, so uv is folded back inside, and `over` says how far out it was
struct Spot { uv: vec2f, over: f32, ahead: bool }
fn spot(p: vec4f) -> Spot {
  let q = F.vp * p;
  var uv = q.xy / max(q.w, 1e-4) * 0.5 + 0.5;
  let over = max(-uv.x, uv.x - 1.0);
  if (over > 0.0) { uv.x = select(2.0 - uv.x, -uv.x, uv.x < 0.0); }
  return Spot(uv, over, q.w > 0.0);
}
// How much of the sky trees hide along a ray r that leaves the water at W
fn tree_line(W: vec3f, r: vec3f, dither: f32) -> f32 {
  let h = normalize(r.xz + 1e-5);
  let climb = r.y / max(length(r.xz), 0.01);
  var hidden = 0.0;
  for (var i = 0; i < 8; i++) {
    let q = 6.0 * pow(1.7, f32(i)) * (0.97 + 0.06 * dither);
    let p = W.xz + h * q;
    let top = max(hills(p).y, 0.0) + 11.0 + 38.0 * biome_a(p).r;
    hidden = max(hidden, smoothstep(0.03, 0.25, biome_b(p).b) * ramp(1.15, 0.75, (W.y + climb * q) / top));
  }
  return hidden;
}
// Steps back and forth along a ray to settle on the surface it met somewhere between a and b
fn settle(start: vec3f, r: vec3f, a: f32, b: f32, met: vec2f) -> vec2f {
  var near = a;
  var far = b;
  var uv = met;
  for (var k = 0; k < 4; k++) {
    let mid = (near + far) * 0.5;
    let p = start + r * mid;
    let s = spot(vec4f(p, 1.0)).uv;
    let z = depth_at(s);
    if (z < 1.0 && length(place(s, z)) < length(p)) {
      far = mid;
      uv = s;
    } else {
      near = mid;
    }
  }
  return uv;
}
// What still water at W, `far` metres away, reflects along r: the picture where the ray meets it, otherwise the sky and
// the trees in front of it
fn mirror(W: vec3f, r: vec3f, far: f32, at: vec2f) -> vec3f {
  let ahead = spot(vec4f(r, 0.0)); // what the camera itself sees in that direction
  let shown = ahead.ahead && ahead.over < 0.45 && ahead.uv.y > 0.0 && ahead.uv.y < 1.0;
  var z = 1.0;
  if (shown) { z = depth_at(ahead.uv); }
  let land = shown && z < 1.0;
  var trees = 0.0;
  if (!shown || z < 1.0) { trees = tree_line(W, r, ign(at.yx)); }
  if (land) { trees = max(trees, 0.97 * ramp(0.45, 0.3, ahead.over)); }

  let air = F.fog_amb + F.sun * 0.07 * (1.0 - 0.8 * F.cover); // the reflected ray crosses the same fog
  let murk = F.fog.x + F.fog.z * 0.35;
  var sky = sky_mirrored(r);
  if (F.dark > 0.03 && trees < 0.98) { sky += night_sky(r, 1.7) * cloud_dome(r).a; }
  let sides = F.amb[0].rgb + F.amb[1].rgb + F.amb[4].rgb + F.amb[5].rgb;
  let wood = (F.amb[3].rgb + sides * 0.03) * vec3f(0.6, 0.72, 0.45);
  let reach = min(mix(F.fog.y / max(r.y, 0.04), 45.0, trees), 1500.0);
  var c = mix(air, mix(sky, wood, trees * 0.92), exp(-murk * reach));
  if (land) { // far scenery looks the same from the water as from here
    let ds = length(place(ahead.uv, z));
    let same = smoothstep(0.9, 2.2, ds / max(far, 2.0)) * ramp(0.45, 0.2, ahead.over) * 0.95;
    c = mix(c, mix(air, scene_at(ahead.uv), exp(-murk * ds)), same);
  }

  let start = W - F.cam;
  var st = 0.35 + far * 0.02;
  var t = st * ign(at + 3.0) + 0.05;
  for (var i = 0; i < 34; i++) {
    let p = start + r * t;
    let s = spot(vec4f(p, 1.0));
    if (!s.ahead || s.over > 0.45 || s.uv.y < 0.0 || s.uv.y > 1.0) { break; }
    let zs = depth_at(s.uv);
    if (zs < 1.0) {
      let gap = length(p) - length(place(s.uv, zs)); // how far the ray has gone behind the picture
      if (gap > 0.0 && gap < st * 2.6 + 0.6) {
        let uv = settle(start, r, max(t - st, 0.0), t, s.uv);
        let sure = ramp(0.45, 0.2, s.over) * smoothstep(0.0, 0.05, uv.y) * ramp(1.0, 0.91, uv.y);
        return mix(c, mix(air, scene_at(uv), exp(-murk * t)), sure);
      }
    }
    t += st;
    st *= 1.13;
  }
  return c;
}
// Share of the light that water throws back; c is the cosine of the angle it arrives at
fn fresnel(c: f32) -> f32 { return 0.02 + 0.98 * p5(1.0 - c); }
fn upwards(d: vec3f, N: vec3f) -> vec3f {
  let r = reflect(d, N);
  return normalize(vec3f(r.x, abs(r.y) + 0.002, r.z));
}
// Rings too far away to draw one by one still roughen the water
fn beaten(at: vec2f) -> vec2f { return vec2f(ign(at), ign(at.yx + 9.0)) - 0.5; }

fn puddle(color: vec3f, share: f32, W: vec3f, d: vec3f, dist: f32, at: vec2f) -> vec3f {
  var ring = vec3f(0.0);
  if (F.rain > 0.02 && dist < 45.0) { ring = rings(W.xz, F.rain) * ramp(45.0, 18.0, dist); }
  let n0 = noise(vec3f(W.xz * 0.9 + F.time * 0.05, F.time * 0.11)).r;
  let n1 = noise(vec3f(W.xz * 0.9 + 0.37 - F.time * 0.05, F.time * 0.09)).r;
  let g = ring.xy * 0.6 + (vec2f(n0, n1) - 0.5) * (0.03 + 0.14 * F.wind.z * gust(W.xz))
    + beaten(at) * F.rain * 0.05 * smoothstep(28.0, 45.0, dist);
  let N = normalize(vec3f(-g.x, 1.0, -g.y));
  let shine = fresnel(max(dot(-d, N), 0.02));
  return mix(color, mirror(W, upwards(d, N), dist, at), shine * share) + ring.z * share * F.amb[2].rgb * 0.6;
}

fn waves(p: vec2f) -> f32 {
  let a = noise(vec3f(p * 0.045 + F.time * 0.007, F.time * 0.03)).r;
  let b = noise(vec3f(p * 0.17 - F.time * 0.012, F.time * 0.06 + 0.3)).r;
  return a * 1.2 + b * 0.42;
}
// Tilt of the lake's surface in xy, and in z the bright flecks where drops hit
fn ripples(p: vec2f, far: f32, swamp: f32, breeze: f32, at: vec2f) -> vec3f {
  let still = 1.0 - 0.86 * F.night * ramp(0.62, 0.32, F.wind.z); // no wind after dark, and the lake becomes a mirror
  let amp = (0.035 + 0.16 * F.wind.z) * (1.0 - 0.75 * swamp) * (breeze * 0.9 + 0.35) * still;
  let e = 0.12 + far * 0.006;
  let h = waves(p);
  var g = vec2f(waves(p + vec2f(e, 0.0)) - h, waves(p + vec2f(0.0, e)) - h) / e * amp / (1.0 + far * 0.006);
  var fleck = 0.0;
  if (F.rain > 0.02) {
    if (far < 80.0) {
      let ring = rings(p, F.rain) * ramp(80.0, 25.0, far);
      g += ring.xy * 0.95;
      fleck = ring.z;
    }
    g += beaten(at) * F.rain * F.rain * 0.22 * smoothstep(38.0, 70.0, far) / (1.0 + far * 0.012);
  }
  return vec3f(g, fleck);
}
fn lamp_glints(W: vec3f, N: vec3f, V: vec3f) -> vec3f {
  var c = vec3f(0.0);
  for (var i = 0; i < 4; i++) {
    let l = F.lamp[i].xyz - W;
    let q = length(l);
    let shine = ggx(max(dot(N, normalize(V + l / q)), 0.0), 0.09);
    c += vec3f(1.0, 0.5, 0.2) * F.lamp_on * F.lamp[i].w * shine * 0.02 / (1.0 + q * 0.3) * ramp(26.0, 10.0, q);
  }
  return c;
}
// The lake at W, `far` metres away along d, over land seen `dist` metres away
fn lake(v: Screen, color: vec3f, W: vec3f, d: vec3f, far: f32, dist: f32) -> vec3f {
  let swamp = biome_b(W.xz).r;
  let breeze = gust(W.xz);
  let g = ripples(W.xz, far, swamp, breeze, v.pos.xy);
  let N = normalize(vec3f(-g.x, 1.0, -g.y));
  let nv = max(dot(-d, N), 0.001);

  // the bed, bent by the waves and tinted by the water in between
  var uv = v.uv + g.xy * 0.35 / (1.0 + far * 0.04);
  var bed = length(place(uv, depth_at(uv)));
  if (bed < far) { // something that stands out of the water
    uv = v.uv;
    bed = dist;
  }
  let path = max(bed - far, 0.0);
  let clear = exp(-mix(vec3f(0.42, 0.13, 0.10), vec3f(0.75, 0.42, 0.62), swamp) * 0.95 * path * 1.15);
  let vis = cloud_shadow(W) * terrain_shadow(W)
    * cascade(W + vec3f(0.0, 0.05, 0.0), 0.0014, 0.002, ign(v.pos.xy) * 6.28);
  let deep = mix(vec3f(0.010, 0.030, 0.029), vec3f(0.020, 0.028, 0.029), F.cover * F.cover);
  let body = mix(deep, vec3f(0.030, 0.034, 0.012), swamp)
    * (F.amb[2].rgb * 2.0 + F.sun * max(F.l.y, 0.0) * vis * 0.5 + F.flash * 0.5);
  let below = scene_at(uv) * clear + body * (1.0 - clear);

  let V = -d;
  let H = normalize(V + F.l);
  let glint = ggx(max(dot(N, H), 0.0), 0.02 + 0.05 * F.wind.z + far * 0.00012) * 0.25 * fresnel(max(dot(V, H), 0.0))
    / max(nv * max(F.l.y, 0.05), 0.05) * max(F.l.y, 0.0);
  var c = mix(below, mirror(W, upwards(d, N), far, v.pos.xy), fresnel(nv)) + F.sun * vis * min(glint, 60.0)
    + g.z * F.amb[2].rgb * 0.7
    + F.amb[2].rgb * F.rain * F.rain * 0.05 * smoothstep(10.0, 80.0, far) * (0.5 + breeze); // spray
  if (F.lamp_on > 0.01) { c += lamp_glints(W, N, V); }

  let deepness = path * abs(d.y);
  let bubbles = smoothstep(0.45, 0.6, noise(vec3f(W.xz * 0.6, F.time * 0.05)).g);
  let foam = ramp(0.10, 0.0, deepness) * ramp(60.0, 15.0, far) * bubbles * 0.22 * (1.0 - swamp)
    * smoothstep(0.15, 0.75, F.wind.z);
  c += foam * (F.amb[2].rgb + F.sun * vis * 0.15);
  return mix(color, c, smoothstep(0.0, 0.05, deepness + 0.012));
}

// Whether something small keeps the sun away from R, `dist` metres off: the shadow maps know nothing of grass and litter,
// and are too coarse for single leaves. Follows a short ray towards the sun through the picture of the depths
fn contact(R: vec3f, dist: f32, at: vec2f) -> f32 {
  const STEPS = 8;
  let start = F.vp * vec4f(R, 1.0);
  let way = F.vp * vec4f(F.l * min(0.10 + dist * 0.05, 0.7), 0.0);
  let dither = ign(at + 5.0);
  for (var i = 0; i < STEPS; i++) {
    let t = (f32(i) + dither) / f32(STEPS);
    let q = start + way * t * t;
    let uv = q.xy / q.w * 0.5 + 0.5;
    if (any(abs(uv - 0.5) > vec2f(0.5))) { break; }
    let behind = q.w - 1.0 / (F.inv[2].w * depth_at(uv) + F.inv[3].w); // metres that the ray is behind what is seen
    if (behind > 0.004 + dist * 0.0025 && behind < 0.06 + dist * 0.03) { return ramp(1.0, 0.4, t); }
  }
  return 0.0;
}
// What is left of a light without the `share` of it that comes straight from the sun, in whose colour
fn without_sun(light: vec3f, share: f32) -> vec3f {
  let sun = F.sun / max(luminance(F.sun), 1e-6) * share;
  let sky = F.amb[2].rgb / max(luminance(F.amb[2].rgb), 1e-6) * (1.0 - share);
  return light * sky / max(sky + sun, vec3f(1e-6));
}
@fragment fn fs_water(v: Screen) -> @location(0) vec4f {
  let at = vec2i(v.pos.xy);
  let z = textureLoad(t_depth, at, 0).r;
  let R = place(v.uv, z);
  let d = normalize(R);
  let land = textureLoad(t_scene, at, 0);
  var color = land.rgb;
  var dist = 9000.0;
  var rained = 0.0; // how much of what is seen is water struck by rain
  if (z < 1.0) {
    dist = length(R);
    let wet = saturate(land.a - 1.0);
    let sun_share = saturate((1.0 - land.a) * 8.0);
    let close = F.ao_on * ramp(32.0, 16.0, dist);
    if (sun_share * close > 0.03) {
      color = mix(color, without_sun(color, sun_share), contact(R, dist, v.pos.xy) * close);
    }
    let open = textureSampleLevel(t_ao, s_lin, v.uv, 0.0).r;
    color *= mix(1.0, open, F.ao_on * ramp(44.0, 12.0, dist) * (1.0 - wet));
    if (wet > 0.02 && dist < 110.0) {
      color = puddle(color, wet, F.cam + R, d, dist, v.pos.xy);
      rained = wet * step(dist, 30.0);
    }
  }
  let far = select(1e9, -F.cam.y / d.y, d.y < -1e-4);
  let W = F.cam + d * far;
  if (far < dist && max(abs(W.x), abs(W.z)) < 640.0) {
    color = lake(v, color, W, d, far, dist);
    dist = far;
    rained = step(far, 45.0);
  }
  return vec4f(min(color, vec3f(600.0)), select(dist, -dist, rained * F.rain > 0.03));
}
