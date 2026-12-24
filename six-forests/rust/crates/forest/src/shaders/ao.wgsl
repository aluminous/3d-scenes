// Soft shade where things meet, found from the depth picture at half size; then a blur that stops at edges
#include view
#include screen
@group(1) @binding(0) var t_depth: texture_2d<f32>;

fn seen(uv: vec2f) -> vec3f { return place(uv, textureLoad(t_depth, texel(uv, F.res), 0).r); }
// How the surface runs along one axis of the picture, judged by the nearer of its two neighbours; w tells how much they
// differ
fn slope(uv: vec2f, by: vec2f, p: vec3f) -> vec4f {
  let a = seen(uv + by) - p;
  let b = p - seen(uv - by);
  let bend = length(a - b) / (length(a) + length(b) + 1e-4);
  return vec4f(select(a, b, dot(b, b) < dot(a, a)), bend);
}
// x: how open the place is, y: how far away
@fragment fn fs_ao(v: Screen) -> @location(0) vec2f {
  let z = textureLoad(t_depth, texel(v.uv, F.res), 0).r;
  if (z >= 1.0) { return vec2f(1.0, 9e3); }
  let p = place(v.uv, z);
  let d = length(p);
  let a = slope(v.uv, vec2f(F.px.x, 0.0), p);
  let b = slope(v.uv, vec2f(0.0, F.px.y), p);
  let n = normalize(cross(a.xyz, b.xyz));
  let R = clamp(d * 0.05, 0.35, 1.6);
  let spread = min(F.half_cot * R / max(dot(p, F.fwd), 0.1), 0.16);
  let turn = ign_fixed(v.pos.xy) * 6.283;
  var o = 0.0;
  for (var i = 0; i < 10; i++) {
    let t = turn + f32(i) * 2.4;
    let to = vec2f(cos(t) * F.px.x / F.px.y, sin(t)) * spread * sqrt((f32(i) + 0.5) / 10.0);
    let q = seen(v.uv + to) - p;
    let far = dot(q, q);
    o += max(dot(q, n) - 0.012 * d * 0.3 - 0.02, 0.0) / (far + 0.04) * ramp(R * R * 2.5, 0.0, far) * R;
  }
  let leafy = smoothstep(0.25, 0.75, max(a.w, b.w)); // foliage carries its own shading; here it would only be noise
  return vec2f(mix(saturate(1.0 - o * 0.26), 1.0, leafy * 0.85), d);
}

@group(1) @binding(0) var t_ao: texture_2d<f32>;
@fragment fn fs_soften(v: Screen) -> @location(0) vec2f {
  let at = vec2i(v.pos.xy);
  let last = vec2i(textureDimensions(t_ao)) - 1;
  let far = textureLoad(t_ao, at, 0).g;
  var sum = 0.0;
  var weight = 0.0;
  for (var y = -1; y <= 2; y++) {
    for (var x = -1; x <= 2; x++) {
      let q = textureLoad(t_ao, clamp(at + vec2i(x, y), vec2i(0), last), 0).rg;
      let k = exp(-abs(q.g - far) * 6.0 / (1.0 + far * 0.12));
      sum += q.r * k;
      weight += k;
    }
  }
  return vec2f(sum / max(weight, 1e-4), far);
}
