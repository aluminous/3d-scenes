// Eye adaptation: a centre-weighted log average, eased over time.
@group(1) @binding(0) var t_in: texture_2d<f32>;
@group(1) @binding(1) var<storage, read_write> exposure: f32;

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
  // like a photographer who goes by the light more than by what it falls on: a white waterfall stays white
  let light = 0.21 * lum(F.sun_col.rgb) * (0.318 * max(F.sun.y, 0.0) + 0.055);
  let avg = exp2(mix(log2(max(light, 1e-4)), s / w, 0.45));
  // darker scenes stay a little darker, bright ones a little brighter
  let key = 0.50 * pow(clamp(avg / 1.2, 0.002, 8.0), 0.16);
  let goal = clamp(key / avg, 0.05, 14.0);
  let k = select(1.0 - exp(-F.misc.y * 1.4), 1.0, F.misc.x < 3.0 || exposure <= 0.0);
  exposure = exp2(mix(log2(max(exposure, 1e-4)), log2(goal), k));
}
