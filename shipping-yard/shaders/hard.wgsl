struct VIn {
  @location(0) pos: vec3f,
  @location(1) nrm: vec4f,
  @location(2) uv: vec2f,
  @location(3) mat: vec4u,
  @location(4) id: u32,
};
struct VOut {
  @builtin(position) clip: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) uv: vec2f,
  @location(3) lp: vec4f, // object position, recess
  @location(4) @interpolate(flat) mat: vec4u,
  @location(5) @interpolate(flat) a: vec4f,
  @location(6) @interpolate(flat) b: vec4f,
  @location(7) prev: vec3f,
};

fn dent(v: VIn, i: Inst) -> vec3f {
  var p = v.pos;
  if (v.mat.x == MAT_PANEL && i.b.w > 1.0) {
    // knocks and bowing in the thin sheet, zero at the frame; the whole
    // section moves along the panel's own outward axis so it never splits
    var out = vec3f(0.0, 0.0, sign(p.z));
    var e = sat(p.y / 0.7) * sat((2.45 - p.y) / 0.6) * sat((i.b.w * 0.5 - abs(p.x)) / 0.7);
    if (v.mat.y == PART_END) { out = vec3f(sign(p.x), 0.0, 0.0); e = sat(p.y / 0.7) * sat((2.45 - p.y) / 0.6) * sat((1.16 - abs(p.z)) / 0.5); }
    if (v.mat.y == PART_ROOF) { out = vec3f(0.0, 1.0, 0.0); e = sat((1.16 - abs(p.z)) / 0.5) * sat((i.b.w * 0.5 - abs(p.x)) / 0.7) * 0.8; }
    let q = textureSampleLevel(noise_tex, samp_rep, vec2f(p.x * 0.055 + p.z * 0.09, p.y * 0.085) + i.a.x * 5.3, 4.0);
    p -= out * (0.060 * smoothstep(0.50, 0.78, q.x) - 0.008 + 0.016 * q.x) * e;
  }
  return p;
}

@vertex fn vs_main(v: VIn) -> VOut {
  let i = insts[v.id];
  var o: VOut;
  let own = dent(v, i);
  o.p = xf_point(i, own);
  o.n = normalize(xf_dir(i, v.nrm.xyz));
  if (v.mat.x == MAT_CABLE) { // cables: never thinner than a pixel
    let half_px = length(o.p - F.cam.xyz) * F.up.w * F.size.w;
    o.p += o.n * max(0.0, half_px - 0.0055);
  }
  var was = o.p;
  if (i.c.w != 0.0) { // a door on its hinge
    let turn = vec2f(cos(i.c.w), sin(i.c.w));
    was = xf_point(i, vec3f(own.x * turn.x + own.z * turn.y, own.y, own.z * turn.x - own.x * turn.y));
  }
  o.uv = v.uv;
  o.lp = vec4f(v.pos, v.nrm.w);
  o.mat = v.mat;
  o.a = i.a;
  o.b = i.b;
  o.clip = F.view_proj * vec4f(o.p, 1.0);
  o.prev = was_at(was);
  return o;
}
@vertex fn vs_shadow(v: VIn) -> @builtin(position) vec4f {
  let i = insts[v.id];
  return view.vp * vec4f(xf_point(i, dent(v, i)), 1.0);
}

struct Surf { alb: vec3f, rough: f32, metal: f32, g: vec2f, emis: f32, ao: f32 };

fn nz(uv: vec2f, dx: vec2f, dy: vec2f, k: f32) -> vec4f {
  return textureSampleGrad(noise_tex, samp_rep, uv * k, dx * k, dy * k);
}
fn gr(uv: vec2f, dx: vec2f, dy: vec2f, k: f32) -> vec4f {
  return textureSampleGrad(grad_tex, samp_rep, uv * k, dx * k, dy * k);
}
fn rust_tone(a: f32, b: f32) -> vec3f {
  let c0 = vec3f(0.075, 0.030, 0.016);
  let c1 = vec3f(0.245, 0.088, 0.030);
  let c2 = vec3f(0.420, 0.180, 0.060);
  return mix(mix(c0, c1, sat(a * 1.9)), c2, sat(a * 2.0 - 1.15) * b);
}

// Weathered paint over steel: fading, chalking, run-off streaks, chips, rust.
fn painted(uv: vec2f, dx: vec2f, dy: vec2f, lp: vec3f, base: vec3f, seed: f32, rust: f32, recess: f32, edge: f32, mark: vec4f) -> Surf {
  var s: Surf;
  let so = vec2f(seed * 17.31, seed * 9.73);
  let u = uv + so;
  let a = nz(u, dx, dy, 0.16);
  let b = nz(u.yx + 3.1, dx.yx, dy.yx, 0.61);
  let c = nz(u, dx, dy, 2.3);
  let st = nz(vec2f(u.x * 1.0, u.y * 0.055), vec2f(dx.x, dx.y * 0.055), vec2f(dy.x, dy.y * 0.055), 1.15);

  // paint
  var col = mix(base, mark.rgb, mark.a);
  let fade = sat(a.x * 1.3 - 0.25 + (b.x - 0.5) * 0.6);
  let grey = vec3f(lum(col));
  col = mix(col, mix(grey, vec3f(0.46, 0.45, 0.42), 0.40) * 1.05, 0.10 + 0.24 * fade);
  col *= 0.80 + 0.34 * a.x + 0.14 * (c.z - 0.5);
  // sooty run-off in the valleys and below ledges
  let streak = smoothstep(0.46, 0.80, st.x + (1.0 - recess) * 0.10);
  col *= 1.0 - 0.42 * streak * (0.55 + 0.45 * sat(lp.y / 2.6));
  col *= mix(0.60, 1.0, recess * 0.55 + 0.45);

  // rust eats in from edges, low corners and streaks down from the top rail
  let low = 1.0 - smoothstep(0.05, 0.95, lp.y);
  let field = a.x * 0.52 + b.x * 0.40 + c.x * 0.16 + (c.z - 0.5) * 0.10;
  let push = edge * 0.20 + low * 0.10 + (st.x - 0.5) * 0.42 + (recess - 0.5) * 0.05;
  let th = mix(0.98, 0.56, rust);
  let r = field + push;
  let m = smoothstep(th, th + 0.045, r);
  let halo = smoothstep(th - 0.16, th + 0.02, r);
  // small chips on ridges that show bare primer and steel
  let chip = smoothstep(0.80, 0.84, c.x * 0.55 + b.z * 0.5 + recess * 0.10) * (1.0 - m);
  let rc = rust_tone(sat(b.x * 0.9 + (c.x - 0.5) * 0.9 + 0.08), c.z);
  col = mix(col, col * vec3f(0.92, 0.66, 0.48) + vec3f(0.035, 0.012, 0.003), halo * 0.75);
  col = mix(col, rc, m);
  col = mix(col, mix(rc, vec3f(0.30, 0.28, 0.26), 0.35), chip * 0.8);

  s.alb = col;
  s.rough = mix(mix(0.42, 0.66, fade), 0.88, max(m, halo * 0.5));
  s.metal = 0.0;
  // flaking edge relief plus orange peel
  let g1 = gr(u, dx, dy, 2.3);
  let g2 = gr(u.yx + 3.1, dx.yx, dy.yx, 0.61);
  s.g = (g1.xy * 0.0040 + g1.zw * 0.0011) * (0.25 + 1.2 * m) + g2.yx * 0.005 * halo;
  s.emis = 0.0;
  s.ao = mix(0.62, 1.0, recess);
  return s;
}

fn ink(layer: i32, uv: vec2f, dx: vec2f, dy: vec2f, k: vec2f) -> f32 {
  let t = textureSampleGrad(livery, samp, uv, layer, dx * k, dy * k).x;
  return sat((t - 0.5) * 3.2 + 0.5);
}

@fragment fn fs_main(i: VOut) -> GOut {
  let dpx = dpdx(i.p);
  let dpy = dpdy(i.p);
  let dx = dpdx(i.uv);
  let dy = dpdy(i.uv);
  let id = i.mat.x;
  let flag = i.mat.y;
  let part = f32(i.mat.z) / 255.0;
  let seed = i.a.x;
  let lp = i.lp.xyz;
  let recess = i.lp.w;
  var n = face_viewer(normalize(i.n), i.p, dpx, dpy);
  let inside = dot(n, i.n) < 0.0 && id == MAT_PANEL;

  var s: Surf;
  s.alb = vec3f(0.5); s.rough = 0.7; s.metal = 0.0; s.g = vec2f(0.0); s.emis = 0.0; s.ao = 1.0;
  let so = vec2f(seed * 7.7, seed * 3.1);
  let hw = max(i.b.w * 0.5, 1.0);

  switch id {
    case MAT_PANEL, MAT_FRAME, MAT_METAL, MAT_RUST: {
      var base = i.a.yzw;
      var mark = vec4f(0.0);
      var edge = 0.0;
      let layer = i32(i.b.y);
      if (id == MAT_PANEL) {
        if (flag == PART_SIDE) {
          let ex = min(abs(abs(lp.x) - hw), 3.0);
          edge = max(1.0 - smoothstep(0.0, 0.55, ex), 1.0 - smoothstep(0.0, 0.34, 2.52 - lp.y));
          // line name on the long side
          let sgn = sign(i.lp.z);
          let q = vec2f(lp.x * sgn / (hw * 1.72) + 0.5, 0.5 - (lp.y - 1.45) / (hw * 1.72 * 0.25) );
          let k = vec2f(1.0 / (hw * 1.72), 0.5 / (hw * 1.72 * 0.25));
          let guv = vec2f(q.x, q.y * 0.5);
          let t = ink(layer, clamp(guv, vec2f(0.0), vec2f(1.0, 0.499)), dx, dy, k);
          let ok = step(0.0, q.x) * step(q.x, 1.0) * step(0.0, q.y) * step(q.y, 1.0);
          mark = vec4f(0.80, 0.78, 0.72, t * ok * step(0.5, fract(seed * 13.7) + 0.35));
          // tag sprayed over some of them
          if (fract(seed * 5.13) > 0.72) {
            let c = vec2f((fract(seed * 3.3) - 0.5) * hw, 1.05);
            let w = vec2f(lp.x * sgn - c.x, lp.y - c.y) / vec2f(2.7, 1.35);
            let guv2 = vec2f(0.75 + w.x * 0.5, 0.75 - w.y * 0.5);
            let t2 = ink(layer, clamp(guv2, vec2f(0.502), vec2f(1.0)), dx, dy, vec2f(0.5 / 2.7, 0.5 / 1.35));
            let hueg = fract(seed * 23.0);
            let gc = select(select(vec3f(0.72, 0.06, 0.05), vec3f(0.05, 0.42, 0.40), hueg > 0.4), vec3f(0.85, 0.83, 0.78), hueg > 0.75);
            mark = mix(mark, vec4f(gc, 1.0), t2 * step(abs(w.x), 0.5) * step(abs(w.y), 0.5));
          }
        } else if (flag == PART_DOOR_R || flag == PART_DOOR_L) {
          let dx0 = select(lp.x, lp.x + 1.128, flag == PART_DOOR_R); // from the leaf's left edge
          let e = min(min(dx0, 1.128 - dx0), min(lp.y, 2.262 - lp.y));
          edge = 1.0 - smoothstep(0.0, 0.16, e);
          let q = vec2f((dx0 - 0.10) / 0.98, 1.0 - (lp.y - 1.20) / 0.98);
          if (flag == PART_DOOR_R) {
            let t = ink(layer, clamp(vec2f(q.x * 0.5, 0.5 + q.y * 0.5), vec2f(0.0, 0.502), vec2f(0.498, 1.0)), dx, dy, vec2f(0.5 / 0.98));
            let ok = step(0.0, q.x) * step(q.x, 1.0) * step(0.0, q.y) * step(q.y, 1.0);
            mark = vec4f(0.80, 0.79, 0.74, t * ok);
          } else if (fract(seed * 7.9) > 0.62) {
            let w = vec2f(dx0 / 1.128, 1.0 - (lp.y - 0.62) / 0.80);
            let t = ink(layer, clamp(vec2f(0.5 + w.x * 0.5, 0.5 + w.y * 0.5), vec2f(0.502), vec2f(1.0)), dx, dy, vec2f(0.5 / 1.128, 0.5 / 0.80));
            mark = vec4f(0.74, 0.07, 0.05, t * step(0.0, w.y) * step(w.y, 1.0));
          }
        } else if (flag == PART_END) {
          edge = 1.0 - smoothstep(0.0, 0.3, 1.13 - abs(lp.z));
        } else if (flag == PART_ROOF) {
          edge = 0.35;
        }
      } else if (id == MAT_FRAME) {
        base *= 0.86;
        edge = 0.62;
        if (flag == PART_HAZARD) { // hazard chevrons on the header
          let t = fract((i.uv.x + i.uv.y) * 5.2);
          let haz = select(vec3f(0.025, 0.024, 0.022), vec3f(0.66, 0.45, 0.03), t > 0.5);
          mark = vec4f(haz, step(0.72, abs(lp.z)) * step(1.0, i.b.w));
        }
      } else if (id == MAT_RUST) {
        base = select(vec3f(0.23, 0.12, 0.06), vec3f(0.36, 0.20, 0.045), flag == PART_YELLOW);
        edge = 0.45;
      } else {
        edge = 0.25;
      }
      var rust = i.b.x;
      if (id == MAT_RUST) { rust = 0.86; }
      if (id == MAT_FRAME) { rust = min(rust + 0.10, 1.0); }
      var at = i.uv;
      var own = seed;
      let wall = step(abs(n.y), 0.5);
      if (inside) { // pale lining, rusting from the floor up
        base = vec3f(0.40, 0.39, 0.34) * (0.88 + 0.2 * fract(seed * 7.3));
        rust = sat(rust * 0.72 + 0.22 * (1.0 - smoothstep(0.0, 0.85, lp.y)) * wall);
        edge = max(edge * 0.7, 1.0 - wall);
        mark = vec4f(0.0);
        at += 4.7;
        own = fract(seed + 0.37);
      }
      s = painted(at, dx, dy, lp, base, own, rust, recess, edge, mark);
      if (inside) { // a tide line of damp, and mould under the roof
        let a = nz(i.uv + so, dx, dy, 0.47);
        let tide = 0.30 + 0.20 * a.x;
        s.alb *= mix(1.0, 0.62, (smoothstep(tide + 0.05, tide - 0.02, lp.y) + 0.35 * smoothstep(tide + 0.42, tide + 0.36, lp.y)) * wall);
        let mould = smoothstep(0.56, 0.70, a.x * 0.6 + nz(i.uv + so, dx, dy, 3.1).x * 0.4 + 0.16 * smoothstep(1.7, 2.6, lp.y));
        s.alb = mix(s.alb, vec3f(0.050, 0.056, 0.042), mould * 0.62);
        s.rough = max(s.rough, 0.6);
      }
    }
    case MAT_GALV: { // galvanised steel
      let a = nz(i.uv + so, dx, dy, 1.7);
      let r = smoothstep(0.50, 0.70, a.x + (a.z - 0.5) * 0.2 + i.b.x * 0.16 - 0.04);
      s.alb = mix(vec3f(0.42, 0.42, 0.40) * (0.65 + 0.5 * a.y), rust_tone(a.x, a.z), r);
      s.metal = 0.72 * (1.0 - r);
      s.rough = mix(0.40 + 0.2 * a.y, 0.85, r);
      s.g = gr(i.uv + so, dx, dy, 1.7).xy * 0.004 * r;
    }
    case MAT_RUBBER: {
      s.alb = vec3f(0.018, 0.018, 0.017);
      s.rough = 0.78;
      if (flag == PART_TREAD) { // tyre with tread blocks and dust
        let a = nz(i.uv + so, dx, dy, 0.9);
        s.alb = mix(vec3f(0.020), vec3f(0.12, 0.095, 0.070), smoothstep(0.45, 0.8, a.x) * 0.6);
      }
    }
    case MAT_WOOD: { // timber
      let k = vec2f(5.0, 0.55);
      let a = textureSampleGrad(noise_tex, samp_rep, i.uv * k + part * 7.0, dx * k, dy * k);
      let b = nz(i.uv + so, dx, dy, 0.8);
      let grain = a.x * 0.6 + a.z * 0.4;
      var c = mix(vec3f(0.115, 0.078, 0.046), vec3f(0.33, 0.255, 0.175), grain) * (0.68 + 0.5 * part);
      c = mix(c, vec3f(lum(c)) * vec3f(1.02, 1.0, 0.94), 0.45);
      c = mix(c, vec3f(0.055, 0.075, 0.025), smoothstep(0.56, 0.78, b.x) * 0.55);
      s.alb = c;
      s.rough = 0.82;
      s.g = vec2f((a.x - 0.5) * 0.02, 0.0);
    }
    case MAT_HOLE: { s.alb = vec3f(0.008); s.rough = 0.95; s.ao = 0.15; }
    case MAT_TERRACOTTA: { // terracotta with salt bloom and moss
      let a = nz(i.uv + so, dx, dy, 1.3);
      let b = nz(i.uv + so, dx, dy, 5.0);
      var c = mix(vec3f(0.30, 0.118, 0.056), vec3f(0.47, 0.215, 0.110), a.x) * (0.82 + 0.3 * b.z);
      c = mix(c, vec3f(0.50, 0.44, 0.36), smoothstep(0.60, 0.80, a.y * 0.6 + a.x * 0.5) * 0.4);
      c = mix(c, vec3f(0.055, 0.078, 0.022), smoothstep(0.50, 0.74, a.x + 0.25 - lp.y * 0.9) * 0.7);
      s.alb = c;
      s.rough = 0.86;
      s.g = gr(i.uv + so, dx, dy, 5.0).zw * 0.0009;
    }
    case MAT_PLASTIC: {
      let a = nz(i.uv + so, dx, dy, 1.1);
      s.alb = mix(i.a.yzw, vec3f(0.12, 0.10, 0.075), smoothstep(0.5, 0.85, a.x) * 0.45);
      s.rough = 0.46 + 0.3 * a.x;
    }
    case MAT_CONCRETE: {
      let a = nz(i.uv + so, dx, dy, 0.5);
      s.alb = mix(vec3f(0.20, 0.195, 0.18), vec3f(0.36, 0.35, 0.32), a.x) * (0.8 + 0.3 * a.z);
      s.rough = 0.92;
    }
    case MAT_BULB: { // festoon bulb
      s.alb = vec3f(0.80, 0.72, 0.58);
      s.rough = 0.12;
      s.emis = 1.0;
    }
    case MAT_CABLE: { s.alb = vec3f(0.016); s.rough = 0.6; }
    case MAT_SOIL: { // soil and moss
      let w = i.p.xz * 0.9 + i.p.y * 0.4;
      let ddx = dpx.xz * 0.9;
      let ddy = dpy.xz * 0.9;
      let a = textureSampleGrad(noise_tex, samp_rep, w, ddx, ddy);
      let b = textureSampleGrad(noise_tex, samp_rep, w * 4.3, ddx * 4.3, ddy * 4.3);
      let c = mix(vec3f(0.050, 0.032, 0.020), vec3f(0.135, 0.090, 0.056), a.x * 0.6 + b.z * 0.4);
      let m = smoothstep(0.40, 0.64, a.x + sat(n.y) * 0.10 + (b.x - 0.5) * 0.25);
      s.alb = mix(c, mix(vec3f(0.030, 0.056, 0.013), vec3f(0.110, 0.155, 0.032), b.z), m * 0.9);
      s.rough = 0.96;
      s.g = (textureSampleGrad(grad_tex, samp_rep, w * 4.3, ddx * 4.3, ddy * 4.3).zw) * 0.006;
    }
    case MAT_TOWER: { // far towers, lit windows after dark
      if (flag == PART_PLAIN) {
        s.alb = mix(vec3f(0.30, 0.22, 0.16), vec3f(0.42, 0.42, 0.42), part);
        s.rough = 0.8;
      } else {
        let cell = floor(i.uv * vec2f(0.30, 0.27));
        let f = fract(i.uv * vec2f(0.30, 0.27));
        let win = step(0.18, f.x) * step(f.x, 0.86) * step(0.22, f.y) * step(f.y, 0.84);
        let h = hash22(cell + part * 91.0);
        // some floors stay busy, most go home; the pane's colour tints its light
        let busy = hash21(vec2f(cell.y, part * 53.0));
        let on = step(0.90 - 0.42 * busy * busy, h.x);
        let pane = mix(vec3f(0.10, 0.13, 0.16), select(vec3f(0.17, 0.13, 0.09), vec3f(0.11, 0.14, 0.17), h.y > 0.74), on);
        s.alb = mix(vec3f(0.34, 0.35, 0.36) * (0.6 + 0.6 * part), pane, win * step(abs(i.n.y), 0.5));
        s.rough = mix(0.8, 0.25, win);
        let glow = hash21(cell.yx * 1.7 + part * 37.0);
        s.emis = win * on * (0.025 + 0.14 * glow * glow) * F.env.z * step(abs(i.n.y), 0.5);
      }
    }
    case MAT_ROPE: {
      let t = fract((i.uv.x * 14.0 + i.uv.y * 22.0));
      s.alb = vec3f(0.30, 0.235, 0.150) * (0.55 + 0.55 * sin(t * PI));
      s.rough = 0.9;
    }
    case MAT_PLATE: {
      let a = nz(i.uv + so, dx, dy, 1.9);
      s.alb = select(select(vec3f(0.52, 0.51, 0.47), vec3f(0.62, 0.42, 0.03), i.mat.z == 90u), vec3f(0.66, 0.64, 0.58), i.mat.z == 180u);
      s.alb = mix(s.alb, rust_tone(a.x, a.z), smoothstep(0.55, 0.72, a.x));
      s.rough = 0.5;
    }
    case MAT_TARP: {
      let a = nz(i.uv + so, dx, dy, 0.7);
      s.alb = i.a.yzw * (0.6 + 0.6 * a.x);
      s.rough = 0.72;
      s.g = gr(i.uv + so, dx, dy, 0.7).xy * 0.02;
    }
    default: {}
  }

  // moss, dust and litter settle on upward faces; a door swings with its own
  let up = smoothstep(0.35, 0.85, n.y);
  let w = select(i.p.xz, lp.xz, id == MAT_PANEL && (flag == PART_DOOR_R || flag == PART_DOOR_L));
  let wx = dpdx(w);
  let wy = dpdy(w);
  if (id != MAT_BULB && id != MAT_SOIL && id != MAT_TOWER && id != MAT_CABLE) {
    let a = textureSampleGrad(noise_tex, samp_rep, w * 0.33 + so, wx * 0.33, wy * 0.33);
    let b = textureSampleGrad(noise_tex, samp_rep, w * 2.1, wx * 2.1, wy * 2.1);
    let mo = i.b.z;
    let dust = up * smoothstep(0.30, 0.70, a.x * 0.8 + b.x * 0.35 - recess * 0.18);
    s.alb = mix(s.alb, mix(vec3f(0.115, 0.082, 0.052), vec3f(0.20, 0.155, 0.10), b.z), dust * 0.62);
    let green = smoothstep(0.62, 0.86, mo * 0.72 + a.x * 0.45 + b.x * 0.16 - recess * 0.08 + up * 0.14 - 0.06);
    let side = green * (0.35 + 0.65 * up);
    s.alb = mix(s.alb, mix(vec3f(0.034, 0.056, 0.016), vec3f(0.125, 0.160, 0.040), b.z), side * 0.88);
    s.rough = mix(s.rough, 0.95, max(dust * 0.7, side));
    s.metal *= 1.0 - max(dust, side);
  }

  n = bump(n, dpx, dpy, dx, dy, s.g);
  let wet = F.env.x * select(1.0, 0.25, inside);
  s.alb *= 1.0 - 0.38 * wet * (1.0 - s.metal);
  s.rough = mix(s.rough, 0.10 + 0.30 * s.rough, wet * (0.55 + 0.45 * up));
  let cls = select(M_SOLID, M_METAL, s.metal > 0.02);
  return pack(s.alb, s.ao, n, clamp(s.rough, 0.06, 1.0), cls, s.metal, s.emis, wet, i.clip, i.prev);
}
