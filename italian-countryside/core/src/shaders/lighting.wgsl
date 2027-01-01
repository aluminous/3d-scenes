// Light on everything solid: sun, sky and what the ground throws back; and the sky itself where nothing was drawn.

@group(2) @binding(0) var g_albedo: texture_2d<f32>;
@group(2) @binding(1) var g_nrm: texture_2d<f32>;
@group(2) @binding(2) var g_extra: texture_2d<f32>;
@group(2) @binding(3) var g_depth: texture_depth_2d;
@group(2) @binding(4) var t_ao: texture_2d<f32>;

// The four pixels of a quad each look at other points of the sun. Where the shadow is soft and they lie
// on one surface, they share what they found. `s`: light and how far it may be shared.
fn share(s: vec2f, p: vec3f, foot: f32, px: vec2i) -> f32 {
  let side = 1.0 - 2.0 * vec2f(px & vec2i(1));
  let dx = dpdxFine(p); let dy = dpdyFine(p);
  let a = dpdxFine(s) * side.x;
  let v = s.x + 0.5 * a.x * min(s.y, s.y + a.y) * smoothstep(14.0, 7.0, length(dx) / foot);
  let b = vec2f(dpdyFine(v), dpdyFine(s.y)) * side.y;
  return v + 0.5 * b.x * min(s.y, s.y + b.y) * smoothstep(14.0, 7.0, length(dy) / foot);
}

@fragment fn fs(i: Full) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy);
  let ray = view_ray(i.uv);
  let depth = textureLoad(g_depth, px, 0);
  let v = -normalize(ray);

  let ga = textureLoad(g_albedo, px, 0); let gn = textureLoad(g_nrm, px, 0); let ge = textureLoad(g_extra, px, 0);
  let z = lin_z(max(depth, 1e-6));
  let p = F.cam.xyz + ray * z;
  let dist = length(ray) * z;
  let alb = ga.rgb * ga.rgb;
  let n = oct_dec(gn.xy);
  let rough = max(gn.z, 0.06);
  let cls = u32(gn.w * 3.0 + 0.5);
  // blades and leaves already know how deep they stand
  let ao = ga.a * mix(1.0, textureSampleLevel(t_ao, s_clamp, i.uv, 0.0).r, select(1.0, 0.45, cls == CLS_LEAF));
  let open = ge.a;
  let l = F.sun.xyz;
  let nl = dot(n, l);
  let thin = ge.r;

  // places turned away from the light have nothing to share
  var sh = vec2f(0.0); let foot = z * F.up.w * 2.0 * F.res.w;
  if (depth > 0.0 && (nl > 0.0 || thin > 0.0)) {
    let sn = select(n, normalize(n + l * 0.8), cls == CLS_LEAF);
    // a crown is no wall: sunlight gets some way in between its leaves
    let within = select(0.0, 1.1 * ge.g * smoothstep(12.0, 70.0, dist) * fract(grain(i.pos.xy) * 7.0 + 0.3), cls == CLS_LEAF);
    sh = sun_shadow(p + l * within, sn, grain(i.pos.xy), select(10.0, 8.0, cls == CLS_LEAF));
    sh.y = select(smoothstep(1.0, 3.0, sh.y / foot), 0.0, cls == CLS_LEAF);
  }
  let shade = share(sh, p, foot, px);
  if (depth <= 0.0) { return vec4f(sky_view(-v), 0.0); }
  let e = F.sun_col.rgb * shade;

  var c = vec3f(0.0);
  // whatever hides the sky is lit itself, and leaves let some of the sun through
  let amb = ambient(n) * open + F.sun_col.rgb * (max(l.y, 0.0) * (1.0 - open) * 0.080 / PI) * vec3f(0.90, 1.0, 0.56);
  if (cls == CLS_LEAF) {
    // leaves and blades: light from the front, a little of it round their bends, and light that comes through from behind
    let seen = smoothstep(-0.30, 0.30, dot(n, v));
    let ln = mix(-nl, nl, seen);
    let front = sat(ln * 0.92 + 0.08);
    let back = sat(-ln * 0.90 + 0.14);
    let halo = 0.45 + 1.7 * pow(sat(dot(-v, l)), 4.0);
    // what green leaves let through is yellower than they are; petals keep their colour
    let green = sat((alb.g - max(alb.r, alb.b)) / max(alb.g, 1e-3) * 3.0 + 0.25) * smoothstep(1.7, 1.1, alb.r / max(alb.g, 1e-3));
    let glow = pow(alb, vec3f(0.78)) * mix(vec3f(0.95, 0.92, 0.88), vec3f(0.98, 1.10, 0.40), green);
    c = e * (alb * front / PI + glow * (thin * back * halo * 0.34));
    // deep in the grass and in a crown the light has already passed other leaves
    let filtered = mix(vec3f(1.0, 1.08, 0.62), vec3f(1.0), sat(ao * ao * open + (1.0 - green) * 0.5));
    // pale straw passes on most of the light that it gets
    let deep = ao / (1.0 - 0.75 * (1.0 - ao) * sqrt(alb));
    c += (alb * amb + glow * ambient(-n) * (open * thin * 0.42)) * deep * filtered * 1.18;
    let sheen = max(1.55 - 1.45 * rough, 0.0);
    let ng = select(-n, n, dot(n, v) > 0.0);
    c += e * min(ggx(ng, v, l, rough * 0.85, 0.04), 0.13) * sheen;
    let r = reflect(-v, ng);
    c += env_at(r, max(rough, 0.5)) * fresnel(max(abs(dot(n, v)), 0.35), 0.03) * 0.36 * sheen * ao * ao * open * smoothstep(-0.2, 0.5, r.y);
  } else if (cls == CLS_TURF) {
    // blades stand upright: seen with the sun behind the visitor they hide their own shade, against it they glow
    let vl = dot(v, l);
    let front = sat(nl * 0.80 + 0.20 * sqrt(max(1.0 - l.y * l.y, 0.0)));
    let hot = 0.74 + 0.46 * sq(vl * 0.5 + 0.5);
    let against = pow(sat(-vl * 0.5 + 0.5), 3.0) * (1.0 - 0.5 * sat(v.y));
    let glow = pow(alb, vec3f(0.80)) * vec3f(1.0, 1.05, 0.55);
    // right before the visitor it is only the ground between them
    let sward = sat(thin / 0.5);
    c = e * (alb * mix(sat(nl), front * hot, sward) + glow * (thin * 0.62 * against)) / PI;
    c += alb * amb * mix(1.0, mix(0.72, 0.95, ao), sward) * ao;
  } else if (cls == CLS_WATER) {
    // foam throws light back like any white thing; clear water shows what is in it and mirrors the sky, or whatever hides it
    let foam = thin; let soft = mix(sat(nl), sat(nl * 0.6 + 0.35), foam);
    let amb1 = ambient(vec3f(0.0, 1.0, 0.0));
    c = alb * (e * soft / PI + amb1 * 0.85);
    let r = reflect(-v, n);
    let around = vec3f(0.085, 0.095, 0.060) * (e * 0.55 / PI + amb1);
    let mirrored = mix(around, env_at(vec3f(r.x, abs(r.y), r.z), rough), open);
    c = mix(c, mirrored, mirror(sat(dot(n, v)), rough, 0.021) * (1.0 - foam)) + e * min(ggx(n, v, l, max(rough, 0.09), 0.021), 6.0) * (1.0 - foam);
  } else {
    // metal has no colour of its own but that of what it mirrors
    let metal = thin;
    c = alb * (e * sat(nl) / PI);
    // bright ground beyond the shade throws light back into hollows
    c += alb * amb * mix(vec3f(ao), vec3f(1.0), alb * (1.0 - ao) * 0.6);
    let wet = ge.g;
    let f0 = mix(0.035, 0.022, wet);
    c += e * ggx(n, v, l, rough, f0) * mix(smoothstep(1.0, 0.45, rough), 1.0, wet);
    let r = reflect(-v, n);
    c += env_at(r, rough) * mirror(sat(dot(n, v)), rough, f0) * ao * open * smoothstep(-0.25, 0.15, r.y) * mix(smoothstep(1.05, 0.5, rough), 1.0, wet);
    if (metal > 0.0) {
      let soft = 0.03 + 0.5 * rough;
      let seen = mix(land_at(r.y), env_at(r, rough), smoothstep(0.05 - soft, 0.05 + soft, r.y));
      // a true mirror of a clear sky passes for blue paint; the eye wants chrome paler than that
      let pale = mix(seen, vec3f(lum(seen)), 0.62) * mix(1.0, 1.7, smoothstep(0.0, 0.5, r.y));
      let shine = (pale * mix(vec3f(ao), vec3f(1.0), 0.35) + e * min(ggx(n, v, l, max(rough, 0.12), 1.0), 30.0));
      c = mix(c, shine * mix(alb, vec3f(1.0), fresnel(sat(dot(n, v)), 0.0)), metal);
    }
  }
  return vec4f(aerial(c, i.uv, dist), 1.0);
}
