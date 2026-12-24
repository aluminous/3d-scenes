// Eye adaptation: a centre-weighted log average, eased over time.
@group(1) @binding(0) var t_in: texture_2d<f32>;
@group(1) @binding(1) var<storage, read_write> ev: array<f32, 4>;

@compute @workgroup_size(1)
fn cs() {
  var s = 0.0; var w = 0.0;
  for (var y = 0; y < 18; y++) { for (var x = 0; x < 32; x++) {
    let uv = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(32.0, 18.0);
    let l = lum(textureSampleLevel(t_in, s_clamp, uv, 0.0).rgb);
    let q = uv - vec2f(0.5, 0.52);
    let k = exp(-dot(q, q) * 3.0);
    s += log2(max(l, 1e-4)) * k; w += k;
  } }
  let avg = exp2(s / w);
  // darker scenes stay a little darker, bright ones a little brighter
  let key = 0.435 * pow(clamp(avg / 1.2, 0.002, 8.0), 0.16);
  let goal = clamp(key / avg, 0.05, 14.0);
  let prev = ev[0];
  let k = select(1.0 - exp(-F.misc.y * 1.4), 1.0, F.misc.x < 3.0 || prev <= 0.0);
  ev[0] = exp2(mix(log2(max(prev, 1e-4)), log2(goal), k));
  ev[1] = avg;
}
