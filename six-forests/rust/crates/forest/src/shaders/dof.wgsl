// Lens blur: gathers whatever around a pixel is out of focus far enough to spill over it
#include common
#include screen
@group(1) @binding(0) var t: texture_2d<f32>;  // colour, and blur from -1 to 1 as a share of F.max_coc
fn most(v: vec4f) -> f32 { return max(max(v.x, v.y), max(v.z, v.w)); }

// The widest blur in each square of F.tile pixels
@fragment fn fs_widest(v: Screen) -> @location(0) vec4f {
  let corner = floor(v.pos.xy) * F.tile;
  var widest = 0.0;
  for (var y = 1.0; y < F.tile; y += 2.0) {
    for (var x = 1.0; x < F.tile; x += 2.0) {
      widest = max(widest, most(abs(textureGather(3, t, s_lin, (corner + vec2f(x, y)) * F.px))));
    }
  }
  return vec4f(widest);
}

@group(1) @binding(1) var t_widest: texture_2d<f32>;
@fragment fn fs_dof(v: Screen) -> @location(0) vec4f {
  let c = textureLoad(t, vec2i(v.pos.xy), 0);
  const N = 42;
  // In most pictures most things are sharp. The four squares around a pixel hold all that could reach it: if even the
  // nearest sample would hardly count there, none does
  let nearest = sqrt(0.5 / f32(N)) * F.max_coc;
  let around = textureGather(0, t_widest, s_lin, v.pos.xy / (F.tile * vec2f(textureDimensions(t_widest))));
  if (smoothstep(nearest - 1.0, nearest + 1.0, most(around) * F.max_coc) < 0.04) { return vec4f(c.rgb, 1.0); }
  let own = abs(c.a) * F.max_coc;
  let turn = ign_fixed(v.pos.xy) * 6.283;
  var sum = c.rgb;
  var weight = 1.0;
  for (var i = 0; i < N; i++) {
    let r = sqrt((f32(i) + 0.5) / f32(N));
    let a = f32(i) * 2.39996 + turn;
    let q = textureSampleLevel(t, s_lin, v.uv + vec2f(cos(a), sin(a)) * r * F.max_coc * F.px, 0.0);
    let blur = abs(q.a) * F.max_coc;
    let reach = select(blur, min(blur, own), q.a > c.a); // what lies behind does not spill over sharp things in front
    var k = smoothstep(r * F.max_coc - 1.0, r * F.max_coc + 1.0, reach) / (1.0 + reach * reach * 0.02);
    k *= 1.0 + min(dot(q.rgb, vec3f(0.33)), 30.0) * 0.05; // bright spots show as discs
    sum += q.rgb * k;
    weight += k;
  }
  return vec4f(sum / weight, 1.0);
}
