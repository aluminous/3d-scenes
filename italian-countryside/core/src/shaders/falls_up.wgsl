// Lays the half-size picture of water and mist over the full one, without letting it run over edges, and notes how fast the
// water falls, so that the temporal filter follows it.
@group(2) @binding(1) var t_veil: texture_2d<f32>;
@group(2) @binding(2) var g_depth: texture_depth_2d;
@group(2) @binding(3) var t_water: texture_2d<f32>;

struct Out { @location(0) col: vec4f, @location(1) vel: vec4f };

@fragment fn fs(i: Full) -> Out {
  let px = vec2i(i.pos.xy); let top = vec2i(F.res.xy) - 1;
  let ray = view_ray(i.uv); let len = length(ray); let dir = ray / len;
  let at = curtain_at(F.cam.xyz, dir);
  // whatever stands behind all of it is equally far
  var far = max(dot(F.fall.xyz - F.cam.xyz, F.fwd.xyz) + 60.0, 1.0);
  if (at > 0.0) { far = min(far, at / len + 3.0); }
  let z = min(lin_z(max(textureLoad(g_depth, px, 0), 1e-6)), far);
  let off = quarter();
  let q = vec2f(px - off) * 0.5; let b = vec2i(floor(q)); let f = fract(q);
  let last = top / 2;
  var sum = vec4f(0.0); var all = 0.0;
  for (var k = 0; k < 4; k++) {
    let o = vec2i(k & 1, k >> 1); let c = clamp(b + o, vec2i(0), last);
    let w2 = mix(1.0 - f, f, vec2f(o));
    let there = min(lin_z(max(textureLoad(g_depth, min(c * 2 + off, top), 0), 1e-6)), far);
    let w = (w2.x * w2.y + 1e-3) / (0.03 + abs(there / z - 1.0) * 6.0);
    sum += textureLoad(t_veil, c, 0) * w; all += w;
  }
  var o = Out(sum / all, vec4f(0.0));
  // it falls wherever water comes over the edge, also where the rock shows through for a moment: whatever changed with the
  // pattern would flicker. Thin veils beside a stream count as standing still.
  if (at > 0.0 && at < z * len + 2.0 && sum.a > 0.02 * all) {
    let p = F.cam.xyz + dir * at;
    if (p.y > F.fall.y && drop_at(p, stray(p)).give > 0.38) {
      let e = brink_at(p.x - F.lip.x);
      let t = max(fallen(p.y, e) - F.misc.y, 0.0);
      let was = vec3f(p.x, F.lip.y + e.x - 0.5 * GRAV * t * t, F.lip.z + e.y + e.w * t);
      o.vel = vec4f(velocity_of(i.pos.xy, (F.vp_prev * vec4f(was, 1.0)).xyw), 0.0, 1.0);
    }
  }
  return o;
}
