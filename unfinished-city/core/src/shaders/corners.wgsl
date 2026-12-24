// How closed in every place is, at a wide and at a narrow reach, and how much light windows shed on it at night. Half the page's size.
@group(2) @binding(0) var depth: texture_depth_2d;
@group(2) @binding(1) var forms: texture_2d<f32>;

fn pixel(t: vec2f) -> vec2i {
  return clamp(vec2i(floor(t * frame.size)), vec2i(0), vec2i(frame.size) - 1);
}
fn glow(t: vec2f, cell: vec2i) -> f32 {
  var g = 0.0;
  let a = h2(cell, 5) * 6.2832;
  for (var i = 0; i < 16; i++) {
    let k = (f32(i) + 0.5) / 16.0;
    let b = a + k * 17.6;
    let what = i32(textureLoad(forms, pixel(t + vec2f(cos(b), sin(b)) * k * 30.0 * frame.px / frame.size), 0).a * 255.0 + 0.5);
    g += select(0.0, 1.0 - k * 0.8, what >= 128);
  }
  return saturate(g / 7.0);
}
@fragment
fn corners(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let t = at.xy / ceil(frame.size / 2.0);
  if bare(t * frame.size, 6.0 * frame.px) {
    return vec4f(1.0, 1.0, 0.0, 1.0);
  }
  let cell = vec2i(at.xy) & vec2i(3);
  var light = 0.0;
  if frame.night > 0.5 {
    light = glow(t, cell);
  }
  let d = textureLoad(depth, pixel(t), 0);
  if d >= 1.0 {
    return vec4f(1.0, 1.0, light, 1.0);
  }
  let w = metres(d);
  let p = ray(t) * w;
  let n = unfold(textureLoad(forms, pixel(t), 0).xy);
  let mpp = w * frame.fine;
  let start = h2(cell, 7) * 6.2832;
  let wide = clamp(26.0 / mpp, 10.0, 90.0) * frame.px;
  let narrow = clamp(5.0 / mpp, 3.0, 26.0) * frame.px;
  var closed = vec2f(0.0);
  for (var i = 0; i < 14; i++) {
    let k = (f32(i) + 0.5) / 14.0;
    let a = start + k * 17.6;
    let far = (i & 1) == 0;
    let reach = select(narrow, wide, far);
    let q = t + vec2f(cos(a), sin(a)) * sqrt(k) * reach / frame.size;
    let v = ray(q) * metres(min(textureLoad(depth, pixel(q), 0), 0.999999)) - p;
    let r = reach / frame.px * mpp;
    let l = dot(v, v);
    let c = max(0.0, dot(v, n) - 0.02 * r - mpp * 0.7) / (sqrt(l) + 0.02 * r) * saturate(1.6 - l / (r * r) * 0.9);
    closed += select(vec2f(0.0, c), vec2f(c, 0.0), far);
  }
  return vec4f(saturate(1.0 - closed.x / 7.0 * 1.7), saturate(1.0 - closed.y / 7.0 * 1.9), light, 1.0);
}
