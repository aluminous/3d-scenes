override SAMPLES: i32;
@group(1) @binding(8) var<storage, read> lamps: array<array<vec4f, LAMPS_MOST>>;

// how much light fireflies throw on something at W that faces n
fn lamps_at(W: vec3f, n: vec3f) -> f32 {
  let c = vec2i(floor((W.xz - F.cam.xz)/LAMP_CELL)) + LAMPS_ACROSS/2;
  if any(c < vec2i(0)) || any(c >= vec2i(LAMPS_ACROSS)) {
    return 0.0;
  }
  var e = 0.0;
  for (var k = 0; k < LAMPS_MOST; k++) {
    let l = lamps[c.y*LAMPS_ACROSS + c.x][k];
    if l.w == 0.0 {
      break;
    }
    let v = l.xyz - W;
    let d = dot(v, v);
    let near = sat(1.0 - d/(LAMP_REACH*LAMP_REACH));
    e += l.w*near*near/(d + 0.18)*(0.35 + 0.65*max(dot(n, v), 0.0)/sqrt(d + 0.0001));
  }
  return e;
}

// the mist in front of a pixel. At an edge its samples lie at different distances
fn mist_at(u: vec2f) -> vec4f {
  let p = min(vec2i(u*F.res.xy), vec2i(F.res.xy) - 1);
  var m = vec4f(0.0);
  // on one surface a single look does for all of them
  var last = vec4f(0.0);
  var at = -1.0;
  for (var i = 0; i < SAMPLES; i++) {
    let s = slice_at(lin(textureLoad(t_dep, p, i)));
    if abs(s - at) > 0.005 {
      at = s;
      last = textureSampleLevel(t_veil, s_clamp, vec3f(u, s), 0.0);
    }
    m += last;
  }
  return m/f32(SAMPLES);
}

@fragment
fn fs(frag: V) -> @location(0) vec4f {
  var out: vec4f;
  let md = i32(F.up.w + 0.5);
  var c = textureSampleLevel(t_col, s_clamp, frag.U, 0.0).xyz;
  // hand wobble: the lines are sampled through slow noise so they never sit exactly on the edge
  let page = F.res.xy*F.mist.z;
  let pen = max(1.0, page.y/900.0)/page;
  // no line is thinner than a pixel; instead it is paler
  let px = max(pen, F.res.zw);
  let wb = (textureSample(t_noise, s_noise, frag.U*page/330.0).xz - 0.5)*2.6*pen;
  let u = frag.U + wb;
  // a dip pen: the line swells and thins
  let th = 0.42 + 0.62*textureSample(t_noise, s_noise, frag.U*page/210.0 + 0.4).x;
  let e = px*th;
  let z0 = depth_at(u);
  let z1 = depth_at(u + e*vec2f(-1, -1));
  let z2 = depth_at(u + e);
  let z3 = depth_at(u + e*vec2f(1, -1));
  let z4 = depth_at(u + e*vec2f(-1, 1));
  let n0 = textureSampleLevel(t_nrm, s_clamp, u, 0.0);
  let n1 = textureSampleLevel(t_nrm, s_clamp, u + e*vec2f(-1, -1), 0.0);
  let n2 = textureSampleLevel(t_nrm, s_clamp, u + e, 0.0);
  let n3 = textureSampleLevel(t_nrm, s_clamp, u + e*vec2f(1, -1), 0.0);
  let n4 = textureSampleLevel(t_nrm, s_clamp, u + e*vec2f(-1, 1), 0.0);
  // window depth is linear across any flat surface, so its Laplacian is zero except at a true silhouette
  let lap = abs(z1 + z2 - 2.0*z0) + abs(z3 + z4 - 2.0*z0);
  var zm = z0;
  var wk = n0.w;
  if z1 < zm {
    zm = z1;
    wk = n1.w;
  }
  if z2 < zm {
    zm = z2;
    wk = n2.w;
  }
  if z3 < zm {
    zm = z3;
    wk = n3.w;
  }
  if z4 < zm {
    zm = z4;
    wk = n4.w;
  }
  let ez = sstep(0.05, 0.16, lap/max(1.0 - zm, 1e-7));
  let en = sstep(0.22, 0.62, length(n1.xyz - n2.xyz) + length(n3.xyz - n4.xyz))*min(min(n0.w, min(n1.w, n2.w)), min(n3.w, n4.w));
  let ds = lin(zm);
  let k = max(ez*wk, en*0.85*step(0.8, n0.w))*(1.0 - fog_amt(ds)*0.85)*sstep(9000.0, 1500.0, ds);
  let sky = distance(n0.xyz, vec3f(0.5)) < 0.05;
  if md == 2 {
    c = select(mix(vec3f(1.0, 0.985, 0.93), F.c_ink.xyz, max(k, sstep(0.55, 0.15, dot(c, vec3f(0.3, 0.59, 0.11)))*0.35*f32(!sky && z0 < 0.99999))), c, sky && k < 0.2);
  } else if md == 3 {
    c = select(n0.xyz, vec3f(0.5, 0.5, 1.0), sky);
  } else if md == 4 {
    c = vec3f(1.0 - sat(log2(1.0 + lin(z0))/15.0))*vec3f(1.0, 0.97, 0.9);
  } else {
    if md != 1 {
      c = mix(c, F.c_ink.xyz*0.55 + c*0.06, k*0.92*pen.y/px.y);
    }
    if F.mist.y > 0.0 && !sky {
      let p = frag.U*2.0 - 1.0;
      let t = tan(F.right.w*F.res.y*0.5);
      let ray = cross(F.up.xyz, F.right.xyz) + F.right.xyz*p.x*t*F.res.x*F.res.w + F.up.xyz*p.y*t;
      let W = F.cam.xyz + ray*lin(depth_at(frag.U));
      let e = 1.0 - exp(-lamps_at(W, n0.xyz*2.0 - 1.0)*F.mist.y*0.5);
      // on the colour that it has, as far as that shows in the light of the hour
      c += min(c/mix(F.c_shade.xyz, F.c_sun.xyz, 0.3), vec3f(1.0))*vec3f(0.95, 1.0, 0.45)*e;
    }
    if F.mist.x > 0.0 {
      let m = mist_at(frag.U);
      c = c*m.w + m.xyz;
    }
    let g = textureSampleLevel(t_glow, s_clamp, frag.U, 0.0).xyz;
    c += g*(0.16 + 0.20*(1.0 - c))*(1.0 + F.sun.w);
    // light shafts
    if F.shaft.z > 0.0 {
      let r = sstep(0.015, 0.62, textureSampleLevel(t_rays, s_clamp, frag.U, 0.0).x);
      c = mix(c, F.c_sun.xyz*vec3f(1.0, 0.84, 0.60), r*F.shaft.z*select(0.60, 0.14, sky));
    }
    let l = dot(c, vec3f(0.3, 0.59, 0.11));
    c = mix(vec3f(l), c, 1.06);
    c = mix(c, c*c*(3.0 - 2.0*c), 0.22);
    let q = frag.U - 0.5;
    c *= 1.0 - dot(q, q)*0.26;
    // tooth of the paper
    let pg = textureSample(t_noise, s_noise, frag.U*page/256.0).w - 0.5;
    c *= 1.0 + pg*0.028;
  }
  // where ink went down, the last pass has an edge to smooth
  out = vec4f(c, select(max(k, 0.6*step(0.97, n0.w)), 1.0, md == 2));
  return out;
}
