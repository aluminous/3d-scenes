// The exposure meter: the mean brightness of the smallest picture, mostly of its middle, which the eye follows slowly
#include common
@group(1) @binding(0) var t: texture_2d<f32>;
@group(1) @binding(1) var<storage, read_write> brightness: f32;
@compute @workgroup_size(1) fn cs_meter() {
  var sum = 0.0;
  var weight = 0.0;
  for (var y = 0; y < 12; y++) {
    for (var x = 0; x < 20; x++) {
      let u = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(20.0, 12.0);
      let k = exp(-dot(u - 0.5, u - 0.5) * 3.0);
      let c = textureSampleLevel(t, s_lin, u, 0.0).rgb;
      sum += log(max(dot(c, vec3f(0.2126, 0.7152, 0.0722)), 1e-5)) * k;
      weight += k;
    }
  }
  let now = clamp(exp(sum / weight), F.meter_hint * 0.3, F.meter_hint * 6.0);
  let before = brightness;
  let known = before > 0.0 && before < 1e4;
  brightness = select(now, exp(mix(log(max(before, 1e-9)), log(now), F.meter_k)), known);
}
