// Heights of the open country round the detailed ground: `crops.rs` has the same numbers
const WIDE = 624.0;
const CELLS = 156.0;
const CELL = 2.0*WIDE/CELLS;
@group(2) @binding(5) var t_beyond: texture_2d<f32>;

// like `h_grad`
fn ground_at(p: vec2f, out: bool) -> vec3f {
  if !out {
    return h_grad(p);
  }
  let g = clamp((p + WIDE)/CELL, vec2f(0.0), vec2f(CELLS - 0.001));
  let i = vec2i(g);
  let f = g - vec2f(i);
  let a = textureLoad(t_beyond, i, 0).x;
  let b = textureLoad(t_beyond, i + vec2i(1, 0), 0).x;
  let c = textureLoad(t_beyond, i + vec2i(0, 1), 0).x;
  let d = textureLoad(t_beyond, i + vec2i(1, 1), 0).x;
  return vec3f(mix(mix(a, b, f.x), mix(c, d, f.x), f.y), mix(b - a, d - c, f.y)/CELL, mix(c - a, d - b, f.x)/CELL);
}

// how much of the open country is meadow there
fn meadow(p: vec2f, h: f32, b: f32) -> f32 {
  if h < -36.0 || river_at(p) < 24.0 {
    return 0.0;
  }
  var id: vec2i;
  var nb: vec2i;
  var e: f32;
  var g: vec2f;
  plates2(field_warp(p)/SF, SF, 5, &id, &nb, &e, &g);
  return meadow_at(p, b)*(1.0 - wood_at(p, id, e));
}

fn grow(U: Tile, ii: i32) {
  let r = rnd3(vec3i(ii, U.tile.x + 4096, U.tile.y*8 + 32768 + U.tile.z));
  let p = (vec2f(U.tile.xy) + r.xy)*U.lod.x;
  let rim = max(abs(p.x), abs(p.y));
  let out = rim > HALF - 2.0;
  if rim > select(HALF - 2.0, WIDE - 4.0, U.wide > 0u) {
    return;
  }
  let hg = ground_at(p, out);
  let d = eye_to(p, hg.x);
  let k1 = mix(0.78, 1.0, r.z);
  var win = 1.0 - sstep(U.lod.z*k1, U.lod.z*k1*1.18, d);
  if U.lod.y >= 0.01 {
    win *= sstep(U.lod.y*k1, U.lod.y*k1*1.18 + 0.001, d);
  }
  let root = vec3f(p.x, hg.x - 0.03, p.y);
  if win < 0.02 || !in_sight(root, U.height*3.0) {
    return;
  }
  let s = rnd3(vec3i(ii + 77777, U.tile.x + 99, U.tile.y + U.tile.z*512 + 5555));
  let mk = select(mask4(p), vec4f(8.0, 4.0, 0.0, 0.0), out);
  // the same roughened field as the path
  let edge = sstep(0.70, 1.12, rough_path(p, mk));
  if edge < 0.12 && s.y > 0.10 {
    return;
  }
  if mk.y < 0.03 || (edge < 0.98 && on_slab(p) > 0.5) {
    return;
  }
  if bare(p, hg) {
    return;
  }
  let N1 = nz(p/select(3.3, 61.0, U.lod.y > 90.0));
  let N2 = nz(p/21.0);
  var h = U.height*(0.45 + 0.75*s.x)*(0.55 + 0.55*N1.x + 0.45*N2.z)*mix(0.16, 1.0, edge)*win;
  var bank = 0.0;
  let B = nz(p/430.0);
  if U.wide == 0u {
    h *= mix(0.12, 1.0, sstep(396.0, 350.0, rim_of(p)));
  } else {
    if out {
      let k = meadow(p, hg.x, B.x);
      if k < 0.1 {
        return;
      }
      h *= k;
    }
    // far off single blades say little: there they stand in banks
    bank = (sstep(0.40, 0.60, N2.z) - 0.5)*sstep(200.0, 340.0, d);
    h *= 1.0 + 0.6*bank;
  }
  // longer against the rocks, and none in the lens
  h *= mix(1.35, 1.0, sstep(0.1, 0.9, mk.y))*sstep(0.12, 0.60, distance(p, F.cam.xz));
  // and among the poppies
  let pf = sstep(9.5, 4.3, distance(p, POPPIES));
  if U.lod.x < 8.0 {
    h *= (1.0 + 0.45*pf)*mix(1.0, sstep(0.42, 0.95, distance(p, F.cam.xz)), pf);
  }
  let n = normalize(vec3f(-hg.y, 1.0, -hg.z));
  // right before the eye every tremble of the wind would show
  let w = calm_wind_at(p, sstep(3.5, 2.0, d));
  let ph = s.z*6.283;
  let fl = sin(F.cam.w*(3.2 + s.y*2.4) + ph + dot(p, vec2f(0.7, 0.4)))*(0.05 + 0.13*w.z)*(0.4 + F.wind.z);
  let ca = (N1.z + s.y*0.45)*9.0;
  var lean = w.xy + F.wind.xy*fl + vec2f(cos(ca), sin(ca))*(0.22 + 0.25*s.z) - n.xz*-0.35;
  let o = stirred(p).xy;
  lean += o;
  h *= 1.0 - 0.23*min(length(o), 1.5);
  lean *= min(1.0, 1.5/(length(lean) + 0.001));
  let V_ = normalize(root - F.cam.xyz);
  let sd = normalize(cross(V_, vec3f(0, 1, 0)) + vec3f(cos(ph), 0.0, sin(ph))*0.55);
  let wd = max(U.lod.w*(0.6 + 0.8*s.y), d*F.right.w*0.55)*min(1.0, win*2.0);

  let lit = sstep(-0.06, 0.14, dot(n, F.sun.xyz))*shadow_at(root + vec3f(0.0, h*0.55, 0.0))*mix(mix(0.25, 0.50, sstep(60.0, 240.0, d)), 1.0, cloud_shade_v(p));
  let broad = nz(p/170.0);
  var b = grass_col(broad.x, nz(p/43.0).x, broad.z);
  b = strokes(b, p, hg.x, sstep(70.0, 210.0, d)*grazing(root));
  if out {
    b *= fold_tone(p, dot(normalize(vec3f(-hg.y*2.6, 1.0, -hg.z*2.6)), F.sun.xyz), B.z, nz(p/88.0).x);
  }
  let tone = mix(floor(s.z*4.0)/3.0, 0.6, sstep(90.0, 240.0, d)*0.7);
  b *= mix(0.80, 1.16, tone)*(1.0 + 0.26*bank);
  b = mix(b, vec3f(0.86, 0.80, 0.34), step(0.955, s.y)*mix(0.75, 0.2, sstep(180.0, 320.0, d)*f32(U.wide)));
  // some blades are pen strokes, not lights
  let farK = sstep(12.0, 150.0, d);
  let dark = step(s.x, 0.13)*(1.0 - 0.45*farK);
  let k2 = mix(vec3f(1.0), vec3f(0.42, 0.52, 0.50), dark)*mix(0.62, 1.0, sstep(0.0, 1.1, mk.y));
  // backlit translucency when the sun is low and ahead
  let bk = pow(sat(dot(V_, F.sun.xyz)), 5.0)*(1.0 - F.sun.w);
  let low = b*mix(vec3f(0.40, 0.52, 0.48), vec3f(0.84, 0.90, 0.8), farK);
  let high = (b*(1.12 + 0.34*w.z) + vec3f(0.05, 0.045, 0.0)*w.z)*(1.0 + bk*0.7*lit);
  keep(U, blade(root, h, wd, lean, n, sd, fog_it(light(low*k2, lit), root), fog_it(light(high*k2, lit), root)));
}

@compute @workgroup_size(64)
fn sow_grass(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) k: u32) {
  sow(id.x, k);
}
