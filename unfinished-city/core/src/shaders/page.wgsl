// The page itself: light becomes tone, and tone becomes graphite catching on the tooth of the paper.
@group(2) @binding(0) var strokes: texture_2d<f32>;
@group(2) @binding(1) var forms: texture_2d<f32>;
@group(2) @binding(2) var depth: texture_depth_2d;
@group(2) @binding(3) var corners: texture_2d<f32>;
@group(2) @binding(4) var haze: texture_2d<f32>;
@group(2) @binding(5) var lines: texture_2d<f32>;
@group(2) @binding(6) var paper: texture_2d<f32>;
@group(2) @binding(7) var bars: texture_2d<f32>;
@group(2) @binding(8) var noise: texture_3d<f32>;
@group(2) @binding(9) var shadow_near: texture_depth_2d;
@group(2) @binding(10) var shadow_far: texture_depth_2d;
@group(2) @binding(11) var tiled: sampler;
@group(2) @binding(12) var soft: sampler;
@group(2) @binding(13) var nearer: sampler_comparison;

/// How much of the sun gets here.
fn sunlight(p: vec3f, n: vec3f, mpp: f32) -> f32 {
  let a = (frame.light[0] * vec4f(p + n * (0.35 + mpp * 1.2), 1.0)).xyz * 0.5 + 0.5;
  let e = abs(a.xy - 0.5);
  if max(e.x, e.y) < 0.485 && a.z < 1.0 {
    let t = 0.75 / 2048.0;
    return (textureSampleCompareLevel(shadow_near, nearer, a.xy + vec2f(-t, -t), a.z)
      + textureSampleCompareLevel(shadow_near, nearer, a.xy + vec2f(t, -t), a.z)
      + textureSampleCompareLevel(shadow_near, nearer, a.xy + vec2f(-t, t), a.z)
      + textureSampleCompareLevel(shadow_near, nearer, a.xy + vec2f(t, t), a.z)) * 0.25;
  }
  let b = (frame.light[1] * vec4f(p + n * (1.6 + mpp * 1.2), 1.0)).xyz * 0.5 + 0.5;
  let f = abs(b.xy - 0.5);
  if max(f.x, f.y) < 0.49 && b.z < 1.0 {
    return textureSampleCompareLevel(shadow_far, nearer, b.xy, b.z);
  }
  return 1.0;
}

/// The haze that belongs to something at this distance, picked from the four nearest samples: how thick, and how much sun is in it.
fn haze_at(t: vec2f, w: f32) -> vec2f {
  let p = t * frame.haze_size - 0.5;
  let i = floor(p);
  let f = p - i;
  let z = log2(w) / 16.0;
  var sum = vec3f(0.0);
  for (var k = 0; k < 4; k++) {
    let c = vec2f(vec2i(k & 1, k >> 1u));
    let m = textureLoad(haze, vec2i(clamp(i + c, vec2f(0.0), frame.haze_size - 1.0)), 0);
    let dz = abs(m.b + m.a / 255.0 - z);
    let share = mix(1.0 - f.x, f.x, c.x) * mix(1.0 - f.y, f.y, c.y) + 0.002;
    sum += vec3f(m.rg, 1.0) * share / (1e-4 + dz * dz * 900.0);
  }
  return sum.xy / sum.z;
}

/// Still water gives back whatever stands over it. The strokes for that run level, and the darker the thing the longer they hold
/// together.
fn mirror(p: vec3f, rf: vec2f) -> f32 {
  let r1 = n2(vec2f(rf.x / 46.0, rf.y / 2.1), 12) - 0.5;
  let r2 = n2(vec2f(rf.x / 15.0, rf.y / 1.3), 13) - 0.5;
  let sway = (r1 * 0.05 + r2 * 0.03) * frame.across.xz / length(frame.across);
  var d = normalize(p);
  d = normalize(vec3f(d.x + sway.x, -d.y * (1.0 + r1 * 0.5), d.z + sway.y));
  var s = 2.5;
  var last = 0.0;
  for (var i = 0; i < 22; i++) {
    let q = frame.view * vec4f(p + d * s, 1.0);
    if q.w < 1.0 {
      break;
    }
    let t = q.xy / q.w * 0.5 + 0.5;
    if any(t < vec2f(0.0)) || any(t > vec2f(1.0)) {
      break;
    }
    let j = vec2i(min(t * frame.size, frame.size - 1.0));
    let z = textureLoad(depth, j, 0);
    let w = metres(z);
    if z < 1.0 && q.w > w * 1.004 + 0.3 && q.w < w * 1.12 + (s - last) * 1.3 + 4.0 {
      let a = textureLoad(strokes, j, 0);
      let b = textureLoad(forms, j, 0);
      if (i32(b.a * 255.0 + 0.5) & 31) == SKIN_WATER {
        return 0.0;
      }
      let n = unfold(b.xy);
      let lit = dot(n, frame.sun) > 0.05;
      let tone = select(0.62, 0.2, lit) + (a.a - 128.0 / 255.0) * 0.9 + a.b * 0.2 - 0.2 * ramp(0.3, 0.9, n.y);
      return saturate(tone) * air(w, frame.eye.y + p.y) * ramp(1.0, 0.86, abs(t.x * 2.0 - 1.0));
    }
    last = s;
    s *= 1.36;
  }
  return 0.0;
}

/// The sheet. A border is ruled first; tone stops at it, though never cleanly, and lines sometimes run past.
struct Sheet {
  tone: f32,
  lines: f32,
  rule: f32,
}
/// A line that a ruler guides, up to `half` reference pixels to either side. Where pixels are larger than that it gets wider and lighter,
/// or it would fall between them.
fn guided(half: f32, away: f32) -> f32 {
  return 1.0 - ramp(0.35 - coarse(), half + coarse(), away);
}
fn coarse() -> f32 {
  return max(0.5 / frame.px - 0.5, 0.0);
}
fn sheet(rf: vec2f) -> Sheet {
  let size = frame.size / frame.px;
  let e = vec4f(rf - frame.margin.xy, size - frame.margin.zw - rf); // to the left, bottom, right and top of the border
  let inside = min(min(e.x, e.y), min(e.z, e.w));
  if frame.margin.x <= 0.0 || inside > 36.0 {
    return Sheet(1.0, 1.0, 0.0);
  }
  let low = e.y < e.w;
  let left = e.x < e.z;
  // columns of shading, each stroke lifted at its own height; a few run on
  let u = rf.x / 2.3 + 0.5 * n1(rf.y / 9.0);
  let k = floor(u);
  let v = abs(fract(u) - 0.5) * 2.0;
  let cz = n2(vec2f(rf.x / 61.0, select(5.5, 3.5, low)), 5);
  let cx = h1(i32(k) + select(777, 0, low));
  let cy = n2(vec2f(rf.y / 34.0, select(8.5, 2.5, left)), 4);
  let fast = n2(rf / vec2f(5.0, 41.0), 6);
  let by = min(e.y, e.w);
  let ty = by + pow(cx, 4.0) * (2.0 + 12.0 * cz * cz) - 2.4 * (1.0 - cx) - v * v * 0.9;
  let tx = min(e.x, e.z) + (cy - 0.5) * 4.0 + (fast - 0.6) * 3.0;
  let tone = ramp(-0.8, 1.6, min(tx, ty)) * mix(1.0, 0.3, ramp(0.5, -9.0, by)); // and the pressure goes as it leaves
  let run = n2(rf / vec2f(23.0, 17.0), 9);
  let run_on = ramp(-1.0, 1.0, inside + max(0.0, run - 0.5) * 19.0);
  // four ruled lines; the ruler overshoots at each corner
  let bend = vec4f(n1(rf.y / 90.0), n1(rf.x / 110.0 + 9.0), n1(rf.y / 90.0 + 31.0), n1(rf.x / 110.0 + 47.0));
  let past = vec4f(by, min(e.x, e.z), by, min(e.x, e.z)) + vec4f(11.0, 15.0, 9.0, 12.0);
  let press = 0.55 + 0.45 * vec4f(n1(rf.y / 23.0), n1(rf.x / 29.0), n1(rf.y / 31.0 + 5.0), n1(rf.x / 19.0 + 3.0));
  let along = vec4f(size.y - rf.y, rf.x, rf.y, size.x - rf.x) / size.yxyx;
  let d = abs(e + (bend - 0.5) * 1.5);
  var rule = 0.0;
  for (var i = 0; i < 4; i++) {
    let r = guided(1.1, d[i]) * ramp(0.0, 6.0, past[i]) * press[i] * ramp(0.0, 0.02, frame.ruled * 1.02 - along[i]);
    rule = max(rule, r);
  }
  return Sheet(tone, run_on, rule);
}

/// Before anything else: a horizon and a fan of lines to the vanishing point.
fn underdrawing(rf: vec2f) -> f32 {
  let k = ramp(0.0, 0.03, frame.drawn) * (1.0 - 0.86 * ramp(0.45, 1.15, frame.drawn));
  if k < 0.02 || frame.vanish.x < -9000.0 {
    return 0.0;
  }
  let wide = frame.size.x / frame.px;
  let q = rf - frame.vanish;
  let r = length(q);
  let a = atan2(q.y, q.x) / 6.2831853 * 26.0;
  let i = floor(a + 0.5);
  let j = i - 26.0 * floor(i / 26.0);
  let d = abs(a - i) / 26.0 * 6.2831853 * r;
  var ink = 0.0;
  if d < 1.71 + coarse() { // most of the page is nowhere near a line
    let n = i32(j);
    let reach = h1(n + 3) * 0.35 * wide * 0.3;
    let start = 0.02 + 0.14 * h1(n * 5 + 1);
    let grown = ramp(start, start + 0.13, frame.drawn) * wide * 1.1; // each ray is pulled outward from the point
    ink = guided(1.05, abs(d + (n1(r / 70.0 + j * 7.0) - 0.5) * 1.3)) * step(r, grown) * ramp(reach, reach + 30.0, r)
      * step(0.22, h1(n * 11 + 2)) * (0.5 + 0.4 * n1(r / 31.0 + j));
  }
  if abs(q.y) < 1.76 + coarse() {
    let line = guided(1.05, abs(q.y + (n1(rf.x / 80.0) - 0.5) * 1.4));
    ink = max(ink, line * step(rf.x, ramp(0.0, 0.11, frame.drawn) * wide * 1.02) * (0.6 + 0.35 * n1(rf.x / 27.0)));
  }
  return ink * k;
}

/// The paper itself: white with darker corners, or black.
fn blank(v: vec2f, tooth: f32, high: f32) -> vec3f {
  if frame.night > 0.5 {
    return vec3f(0.082, 0.088, 0.105) * (1.0 + 0.25 * (tooth - 0.5) + 0.18 * (high - 0.5));
  }
  let white = vec3f(0.925, 0.921, 0.91) * (1.0 - 0.02 * (tooth - 0.5) - 0.024 * (high - 0.5));
  return white * (1.0 - 0.10 * ramp(0.35, 0.78, length((v - 0.5) * vec2f(1.0, 0.92))));
}

/// What a light line leaves on the paper.
fn ruled(line: f32, high: f32) -> f32 {
  return saturate(line * 1.3 - 0.55 * (high - 0.1));
}

@fragment
fn draw(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let px = vec2f(at.x, frame.size.y - at.y);
  let v = px / frame.size;
  let rf = px / frame.px; // the place on the sheet in reference pixels
  let sharp = saturate(frame.grain - 1.0);
  let tooth = textureSampleLevel(paper, tiled, rf * select(1.0, pow(frame.grain, 0.8), frame.grain > 1.0) / 512.0, 0.0); // finer screens get a finer one
  let high = saturate((tooth.r - 0.5) * (1.0 + 0.5 * sharp) + 0.5);
  let empty = blank(v, tooth.g, high);
  let night = frame.night > 0.5;
  let pencil = select(vec3f(0.088, 0.088, 0.096), vec3f(0.93, 0.92, 0.88), night);
  if bare(px, 0.0) {
    // only the deepest dents of the paper have caught something
    return vec4f(mix(empty, pencil, ruled(0.0, high) * select(0.7, 0.6, night)), 1.0);
  }
  let slow = textureSampleLevel(paper, tiled, rf / 900.0 + frame.leaf * vec2f(0.37, 0.61) * 0.02, 0.0);
  let fast = textureSampleLevel(paper, tiled, rf / 170.0 + frame.leaf * vec2f(0.13, 0.71), 0.0);
  // everything is looked up a little beside where it should be, as the hand wobbles
  let t = saturate(v + ((slow.ba - 0.5) * 3.1 + (fast.ba - 0.5) * 1.2) * frame.px / frame.size);
  let ip = vec2i(min(t * frame.size, frame.size - 1.0));
  let zd = textureLoad(depth, ip, 0);
  let sky = zd >= 1.0;
  let w = select(metres(zd), 9000.0, sky);
  let mpp = w * frame.fine;
  let g0 = textureLoad(strokes, ip, 0);
  let g1 = textureLoad(forms, ip, 0);
  let what = i32(g1.a * 255.0 + 0.5);
  let skin = what & 31;
  let r = ray(t);
  let p = r * w;
  let n = unfold(g1.xy);
  let mist = haze_at(t, w);
  let y = frame.eye.y + p.y;
  let left = air(w, y);
  var dark = 0.0;
  var detail = 0.0;
  var edge = 0.0;

  if !sky {
    // light, broken along the direction of the strokes so no edge is clean
    let wall = abs(n.y) < 0.6;
    let column = select(vec2f(rf.x / 80.0, rf.y / 2.4), vec2f(rf.x / 2.4, rf.y / 80.0), wall);
    let ragged = n2(column + frame.leaf * 7.0, 5) - 0.5;
    let way = select(normalize(frame.across), vec3f(0.0, 1.0, 0.0), wall);
    let q = p + way * ragged * mpp * (4.0 + 9.0 * n2(column * vec2f(0.11, 0.3) + 3.0, 15));
    let nl = dot(n, frame.sun);
    var sun = 0.0;
    if nl > 0.0 {
      let on = (frame.eye.xz + q.xz - frame.sun.xz / frame.sun.y * (frame.eye.y + q.y)) / PERIOD;
      let cloud = ramp(0.3, 0.7, textureSampleLevel(bars, tiled, on, 0.0).r);
      sun = sunlight(q, n, mpp) * mix(cloud, 0.72, ramp(1500.0, 3600.0, w));
    }
    var lit = ramp(-0.02, 0.42, nl) * sun;
    if skin == SKIN_FALL {
      lit = max(lit, 0.86);
    }
    let open = textureSampleLevel(corners, soft, t, 0.0).rg;
    var shade = mix(0.57, 0.86, ramp(0.05, -0.7, n.y));
    shade = mix(shade, 0.25, ramp(0.25, 0.9, n.y));
    shade += 0.07 * dot(n, normalize(vec3f(-frame.sun.z, 0.0, frame.sun.x)));
    dark = mix(shade, mix(0.12, 0.01, saturate(nl * 1.6)), lit);
    let tone = g0.a - 128.0 / 255.0;
    dark += tone * select(1.0, 1.05 - 0.45 * dark, tone > 0.0);
    if skin == SKIN_WATER {
      let k = mirror(p, rf);
      dark = dark * 0.55 + k * ramp(0.08, 0.5, n2(vec2f(rf.x / 33.0, rf.y / 1.7), 14) + k * 0.55) * 0.92;
    }
    dark += (1.0 - open.x) * 0.36 * (1.0 - 0.35 * lit) + (1.0 - open.y) * 0.42;
    // bounce from the bright haze below lifts the feet of the towers
    dark -= 0.12 * ramp(260.0, 40.0, y) * (1.0 - lit);
    // what is close to the eye is drawn darker, a frame for the rest
    dark += 0.2 * ramp(95.0, 18.0, w) * (1.0 - lit) * select(1.0, 0.4, n.y > 0.6);
    detail = g0.b;
    // round and ragged things get their outline from the picture itself
    var near = w;
    for (var k = 0; k < 4; k++) {
      let o = select(vec2f(0.0, 1.05), vec2f(1.05, 0.0), (k & 1) == 0) * select(1.0, -1.0, k > 1) * frame.px;
      let j = vec2i(clamp(vec2f(ip) + o, vec2f(0.0), frame.size - 1.0));
      let h = textureLoad(forms, j, 0);
      let there = i32(h.a * 255.0 + 0.5);
      if ((what | there) & OUTLINED) != 0 {
        let z = metres(textureLoad(depth, j, 0));
        let dz = abs(z - w) / min(z, w);
        var e = ramp(0.012, 0.05, dz - 2.5 * mpp / w);
        e = max(e, ramp(0.45, 0.9, 1.0 - dot(unfold(h.xy), n)) * 0.75 * step(dz, 0.05));
        if skin == SKIN_GREEN && (there & 31) == SKIN_GREEN {
          e *= 0.55;
        }
        edge = max(edge, e * mix(1.0, 0.55, step(z, w)));
      }
      let j2 = vec2i(clamp(vec2f(ip) + o * 3.7, vec2f(0.0), frame.size - 1.0));
      near = min(near, metres(textureLoad(depth, j2, 0)));
    }
    edge *= mix(0.6, 1.0, saturate(140.0 / w)) * (0.6 + 0.6 * fast.r);
    // a pale halo round nearer forms, so depth reads as in an ink drawing
    let halo = ramp(0.06, 0.4, (w - near) / w - 5.0 * mpp / w);
    let through = left * edge_of_world(w);
    dark *= (1.0 - 0.62 * halo) * (0.07 + 0.93 * through) * (1.0 - mist.x * 0.96);
    detail *= (1.0 - 0.8 * halo) * through * (1.0 - mist.x * 0.95);
    edge *= pow(through, 0.8) * (1.0 - mist.x * 0.9);
    // shafts: drawn into the darks with the corner of an eraser
    dark *= 1.0 - ramp(0.42, 0.8, mist.y) * saturate(w / 700.0) * 0.34;
  } else {
    let q = normalize(r);
    let c = textureSampleLevel(noise, tiled, vec3f(q.xz / (abs(q.y) + 0.32) * 0.16 + frame.time * 0.0004, 0.3), 0.0).r;
    dark = 0.075 * ramp(0.45, 0.95, c) * ramp(-0.05, 0.25, q.y) + 0.02 * (tooth.g - 0.4);
  }

  // the draughtsman lays in washes first and saves the darks for last
  var done = 1.0;
  if frame.drawn < 1.6 {
    let late = 0.2 * n2(rf / vec2f(3.4, 66.0) + 3.0, 2) + 0.12 * n2(rf / vec2f(120.0, 150.0), 8) + 0.12 * dark;
    let lay = frame.drawn - 0.2 - select(turn_of(w), 1.0, sky) * 0.44 - late;
    done = ramp(0.0, 0.05, lay);
    dark *= done;
    detail *= ramp(0.0, 0.05, lay - 0.03);
    edge *= ramp(0.0, 0.05, lay + 0.12);
  }

  // even the darkest corner is still made of strokes
  dark = select(0.66 + 0.24 * (1.0 - exp(-(dark - 0.66) * 3.4)), max(dark, 0.0), dark < 0.66);
  var s = g0.rg;
  if sky {
    s = vec2f(textureSampleLevel(paper, tiled, rf * vec2f(0.02, 0.0016), 0.0).r, 0.5);
  }
  // strokes vary the pressure, the tooth decides where the graphite lands
  let grain = (s.x - 0.5) * 0.62 + (s.y - 0.5) * mix(0.06, 0.5, ramp(0.42, 0.8, dark));
  let d = dark + grain * dark * (1.24 - dark) * 1.05 + (tooth.g - 0.5) * 0.05 * dark;
  let g = mix(0.24, 0.76, high);
  var ink = mix(ramp(-0.42, 0.42, d - g) * ramp(0.0, 0.16, d), d, 0.58 - 0.12 * sharp);
  let li = textureLoad(lines, vec2i(px), 0);
  ink *= 1.0 - li.g * 0.9;
  let hard = max(detail * 0.92, edge * 0.95) * (1.0 - li.g);
  let on = sheet(rf);
  let rule = ruled(max(on.rule, underdrawing(rf) * 0.62 * on.lines), high);
  let line1 = saturate(li.r * 1.25 - 0.34 * (1.0 - li.r) * (high - 0.25)) * mix(on.lines, on.tone, step(0.02, li.g));
  let line2 = saturate(hard * 1.2 - 0.42 * (1.0 - hard) * (high - 0.2)) * step(0.01, hard) * on.tone;

  if !night {
    let all = 1.0 - (1.0 - saturate(ink) * 0.86 * on.tone) * (1.0 - line2 * 0.8) * (1.0 - line1 * 0.92) * (1.0 - rule * 0.7);
    return vec4f(mix(empty, pencil, all), 1.0);
  }
  // white pencil on black paper: what was left bare is drawn now
  let glows = (what & 128) != 0 && !sky;
  var light = saturate((1.0 - dark / max(done, 0.2)) * 0.62 - 0.12) * done * select(1.0, 0.0, sky) * pow(left, 1.2) * (1.0 - 0.4 * mist.x);
  light += mist.x * 0.3 * done + textureSampleLevel(corners, soft, t, 0.0).b * 0.55 * done * pow(left, 0.7);
  if !sky && skin == SKIN_FALL {
    light = max(light, (0.6 - dark * 2.1) * done * pow(left, 0.6));
  }
  if !sky && skin == SKIN_WATER {
    light += 0.12 * done * (1.0 - dark);
  }
  light = saturate(light);
  light = saturate(light + grain * light * (1.15 - light) * 2.3);
  let chalk = ramp(-0.3, 0.34, light - g) * ramp(0.03, 0.26, light);
  var l = max(max(line1 * 0.85, line2 * select(0.4, 0.0, glows)), max(chalk * 0.62 * on.tone, rule * 0.6));
  if glows {
    l = max(l, on.tone * done * pow(left, 0.42) * (1.0 - mist.x * 0.6) * (0.78 + 0.3 * (1.0 - high)));
  }
  return vec4f(mix(empty, pencil, saturate(l)), 1.0);
}
