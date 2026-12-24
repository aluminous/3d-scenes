// Mist in the hollows and over the tarn. For every cell of a grid in front of us: how much light the mist up to there sends to us, and
// how much it lets through. The sun reaches it as far as the shadow maps say, so rocks and trees draw their shafts in it.
@group(2) @binding(0) var t_floor: texture_2d<f32>;
@group(2) @binding(1) var veil: texture_storage_3d<rgba16float, write>;

// how wide the map of the valley floor is: `mist.rs` has the same
const FLOOR = 6400.0;

// how much of the light a metre of it takes away
fn thickness(p: vec3f) -> f32 {
  let q = p.xz - F.wind.xy*F.wind.w*0.1;
  let wisps = nz(q/230.0).x*0.55 + nz(q/71.0 + p.y*0.006).z*0.45;
  // a sea of it over the valley floor
  let low = textureSampleLevel(t_floor, s_clamp, p.xz/FLOOR + 0.5, 0.0).x;
  var a = 0.022*exp(-max(p.y - low, 0.0)/9.0)*sstep(0.30, 0.62, wisps);
  if max(abs(p.x), abs(p.z)) < HALF {
    // a sheet over the grass
    let ground = textureLoad(t_height, vec2i((p.xz + HALF)/(2.0*HALF)*HN), 0).x;
    let over = max(p.y - ground, 0.0);
    a += 0.016*exp(-over/2.4)*sstep(0.34, 0.60, wisps);
    // some between the standing stones, and most over the tarn
    let stones = p.xz - vec2f(45.0, 10.0);
    a += 0.075*exp(-dot(stones, stones)/300.0 - over/0.9)*sstep(0.30, 0.62, nz(q/17.0 + p.y*0.04).z*0.7 + wisps*0.3);
    let near = sstep(56.0, 26.0, distance(p.xz, vec2f(-296.0, 216.0)));
    if near > 0.0 {
      let puffs = nz(q/23.0 + p.y*0.05).z*0.6 + nz(q/9.0 - p.y*0.03).x*0.4;
      a += 0.11*near*exp(-max(p.y - 7.6, 0.0)/0.8)*sstep(0.36, 0.62, puffs);
    }
  }
  // a gust that was sent off tears it open. k: metres behind its front
  let k = F.gust.w - dot(p.xz - F.cam.xz, F.gust.xy) - wisps*20.0;
  if F.gust.z > 0.0 && k > 0.0 {
    a *= 1.0 - F.gust.z*sat(k*0.1)*exp(-k*0.02);
  }
  return a*F.mist.x;
}

@compute @workgroup_size(8, 8)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let size = textureDimensions(veil);
  if any(id.xy >= size.xy) {
    return;
  }
  let u = (vec2f(id.xy) + 0.5)/vec2f(size.xy);
  let h = F.ivp*vec4f(u*2.0 - 1.0, 1.0, 1.0);
  let way = normalize(h.xyz/h.w - F.cam.xyz);
  // metres of the way to a metre ahead
  let slant = 1.0/dot(way, cross(F.up.xyz, F.right.xyz));
  // toward the sun it glows
  let toward = 0.30 + 3.0*pow(sat(dot(way, F.sun.xyz)*0.5 + 0.5), 14.0);
  let dark = mix(F.c_shade.xyz, F.c_fog.xyz, 0.55);
  let lit = mix(F.c_fog.xyz, max(F.c_hor.xyz, F.c_sun.xyz*0.9), 0.65);
  var light = vec3f(0.0);
  var through = 1.0;
  var before = 0.0;
  for (var k = 0u; k < size.z; k++) {
    let d = slice_far((f32(k) + 0.5)/f32(size.z));
    let p = F.cam.xyz + way*slant*(before + d)*0.5;
    // right before our eyes there is none
    let left = exp(-thickness(p)*sstep(1.5, 8.0, d)*(d - before)*slant);
    if left < 0.9999 {
      light += through*(1.0 - left)*mix(dark, lit, shadow_at(p)*toward);
      through *= left;
    }
    textureStore(veil, vec3u(id.xy, k), vec4f(light, through));
    before = d;
  }
}
