// The ground: sand from the shape of a dune down to the single grain, and rock.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(perspective, centroid) way: vec3f, // from the eye to the ground
  @location(1) @interpolate(perspective, centroid) slope: vec2f, // of the ground, roughly
}
const SIDE = 32u; // cells along the side of a square (`ground.rs`)
// How steep the ground is, as seen through a sieve with holes this wide
fn lean(p: vec2f, wide: f32) -> vec2f {
  var sum = vec2f(0.);
  var left = 1.;
  for (var k = 2; k >= 0; k--) {
    var w = left;
    if k > 0 { w *= within(p, k); }
    if w > 0.001 {
      let level = f.levels[k];
      let blur = log2(max(wide/level.w, 1.));
      sum += w*textureSampleLevel(slope_t, round_, (p - level.xy)*level.z + 0.5/1024., k, blur).xy;
      left -= w;
    }
  }
  return sum;
}
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) square: vec4f) -> Out {
  // the grid, and after it the aprons along its four sides
  const W = SIDE + 1u;
  let cell = square.z;
  var g = vec2u(i%W, i/W);
  var down = 0.;
  if i >= W*W {
    let k = i - W*W;
    let end = ((k/W) & 1u)*SIDE;
    g = select(vec2u(end, k%W), vec2u(k%W, end), k < 2u*W);
    down = cell*0.7 + 0.02;
  }
  let corner = square.xy - f.eye.xy;
  var at = corner + vec2f(g)*cell;
  // before a square gives way to one with larger cells its points move to where those of the larger one are
  let last = 2.*cell/f.ripples.w;
  let far = max(length(at), 0.5*f.ahead.w);
  at -= vec2f(g & vec2u(1u))*cell*sat((far/last - 0.85)/0.15);
  let p = square.xy + (at - corner);
  let wide = far*f.ripples.w; // the largest cell at this distance
  var z = height(p) - f.eye.z;
  // close by the ripples are real
  let fine = 1. - smoothstep(0.10, 0.20, length(vec3f(at, z))*f.ripples.w/f.ripples.x);
  if fine > 0. {
    let dx = vec2f(wide, 0.);
    let s = spot(p, dx, dx.yx);
    z += fine*ripple_size(s, p)*0.02*f.ripples.x*ripples(p, dx, dx.yx).z;
  }
  let way = vec3f(at, z - down);
  return Out(f.clip*vec4f(way, 1.), way, lean(p, wide));
}

struct Grain { n: vec2f, c: vec3f, gap: f32 }
// Single grains, as round bumps that lie on and between each other
fn grains(p: vec2f, size: f32) -> Grain {
  var best = -9.;
  var g = Grain(vec2f(0.), vec3f(1.), 0.);
  for (var layer = 0; layer < 2; layer++) {
    let q = p/size + f32(layer)*vec2f(17.3, 9.1);
    let i = vec2i(floor(q));
    for (var k = 0; k < 9; k++) {
      let c = i + vec2i(k%3 - 1, k/3 - 1);
      let h = vec3f(hash(c, 3u + u32(layer)), hash(c, 5u + u32(layer)), hash(c, 7u + u32(layer)));
      let r = 0.42 + 0.26*h.z;
      // not quite round
      var d = q - vec2f(c) - 0.5 - (h.xy - 0.5)*0.7;
      let a = h.x*6.28;
      d = vec2f(d.x*cos(a) + d.y*sin(a), (d.y*cos(a) - d.x*sin(a))*(1. + 0.35*h.y));
      let m = dot(d, d)/(r*r);
      let top = (sqrt(max(1. - m, 0.)) - 1.)*r + h.y*0.35 - f32(layer)*0.28;
      if m < 1. && top > best {
        best = top;
        let e = d/(r*sqrt(max(1. - m, 0.06)));
        g.n = vec2f(e.x*cos(a) - e.y*sin(a), e.x*sin(a) + e.y*cos(a))*0.75;
        // amber, clear and dark ones
        let t = fract(h.z*7.7 + h.x);
        g.c = mix(vec3f(0.80, 0.72, 0.62), vec3f(1.25, 1.12, 0.90), fract(t*13.));
        if t > 0.80 { g.c = vec3f(1.45, 1.75, 2.1); }
        if t < 0.045 { g.c = vec3f(0.28, 0.33, 0.42); }
      }
    }
  }
  g.gap = sat(-best*1.3 - 0.05);
  return g;
}

// Furrows and slides: what they add to the slope, and to the color
fn marks(p: vec2f, ground: vec2f, wide: f32) -> vec3f {
  let count = i32(f.touch.x);
  if count == 0 || distance(p, f.middle.xy) > f.touch.y { return vec3f(0.); }
  var out = vec3f(0.);
  var most = 0.;
  for (var i = 0; i < count; i++) {
    let m = f.marks[i];
    let w = abs(m.w);
    var to = p - m.xy;
    var age = m.z;
    if m.w > 0. {
      // a line from the point before, if the finger came from there
      if i > 0 {
        let b = f.marks[i - 1];
        let line = m.xy - b.xy;
        let long = dot(line, line);
        if b.w > 0. && b.z - m.z < 0.4 && long < w*w*400. && long > 0. {
          let t = sat(dot(p - b.xy, line)/long);
          to = p - b.xy - line*t;
          age = mix(b.z, m.z, t);
        }
      }
      // the wind fills it again
      let left = exp(-age*(0.02 + 0.20*f.wind.z));
      let far = length(to);
      let q = far/w;
      let near_ = left/(1. + q*q);
      if near_ > most && q < 3. {
        most = near_;
        // down in the middle, up along the rims
        let g = exp(-q*q);
        let rise = 1.5*q*g - 2.2*(q - 1.45)*exp(-4.*(q - 1.45)*(q - 1.45));
        out = vec3f(to/max(far, 1e-5)*rise*left*0.8, -0.10*g*left);
      }
    } else {
      // it runs down, spreads, and comes to rest
      let down = -normalize(ground + vec2f(1e-5, 0.));
      let side = vec2f(-down.y, down.x);
      let long = w*14.*(1. - exp(-m.z*0.35));
      let u = dot(to, down);
      let wave = 0.30*w*sin(u/w*0.7 + m.x*3.) + 0.10*w*sin(u/w*2.3 + m.y);
      let half_ = w*(0.35 + 0.95*sat(u/(w*14.)))*sqrt(max(1. - pow(sat(u/max(long, 0.01)), 10.), 0.));
      let v = (dot(to, side) - wave)/max(half_, 0.01);
      if u < -0.5*w || u > long || abs(v) > 1.6 { continue; }
      let on = smoothstep(-0.5*w, 0.6*w, u)*(1. - smoothstep(long - 0.5*w, long, u))*(1. - smoothstep(24., 40., m.z));
      let runs = exp(-m.z*0.25);
      let rough = noise(vec2f(v*w*0.8, (u - 0.9*w*3.*(1. - runs)*2.)*0.35)/max(w, 0.05)*0.5).rg - 0.5;
      // hollow where it came from, heaped up where it ends
      let hollow = mix(-0.30, 0.30, sat(u/max(long, 0.01)*1.6));
      let edge = -v*exp(-2.5*v*v)*hollow*3.;
      out += on*1.1*vec3f(-side*edge + (down*rough.x + side*rough.y)*(0.25 + 0.7*runs)*exp(-v*v*1.5), (0.10*rough.x - 0.04)*exp(-v*v*2.));
    }
  }
  return out;
}

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let at = v.way + f.eye.xyz;
  let p = at.xy;
  let far = length(v.way);
  let d = v.way/far;
  let px = far*f.eye.w; // what a pixel covers, across
  // the piece of ground under this pixel, worked out: what the graphics card says is wrong along the edges of patches
  let up = normalize(vec3f(-v.slope, 1.));
  let onto = min(dot(up, d), -0.035);
  let r_ = f.right.xyz/f.right.w;
  let u_ = f.up.xyz/f.up.w;
  let dx = px*(r_ - d*dot(up, r_)/onto).xy;
  let dy = px*(u_ - d*dot(up, u_)/onto).xy;
  let wide = max(sqrt(length(dx)*length(dy)), px);
  let lamp = f.lamp.xyz;
  let s = spot(p, dx, dy);

  // what lies here
  let big = noise(p/310.).rg;
  let mid = noise(p/37.).rg;
  let small = textureSampleGrad(noise_t, round_, p/5.3, dx/5.3, dy/5.3);
  let steep = length(s.slope);
  let stone = 1. - smoothstep(0.25, 0.6, s.sand + 0.35*(mid.r - 0.5) + 0.5*(small.r - 0.5));

  // ripples
  var slope = s.slope;
  let size = ripple_size(s, p);
  let r = ripples(p, dx, dy);
  let rs = r.xy*size;
  slope += rs.x*f.wind.xy + rs.y*vec2f(-f.wind.y, f.wind.x);
  var rough = r.w*size*size + 0.02; // spread of the slopes in a pixel, squared
  var color = f.sand.rgb;
  // coarse, darker grains gather on the crests of ripples; the sand is not the same all over the desert
  color *= 1. + (0.10*r.z*size - 0.02)*vec3f(0.6, 0.9, 1.1);
  color *= mix(vec3f(0.90, 0.86, 0.82), vec3f(1.08, 1.12, 1.16), sat(big.r*0.6 + mid.g*0.4));

  // specks: many grains in a pixel become one color, as they do in life
  let s1 = textureSampleGrad(noise_t, round_, p*13.1, dx*13.1, dy*13.1).b;
  let s2 = textureSampleGrad(noise_t, round_, p.yx*2.17, dx.yx*2.17, dy.yx*2.17).a;
  let far_off = 1. - smoothstep(0.02, 0.08, wide);
  let whole = smoothstep(0.00013, 0.00036, wide); // 0: every grain can be told from the next
  color *= 1. + (0.55*(s1 - 0.5)*whole + 0.16*(s2 - 0.5))*far_off;
  var gap = 0.;
  var clear = 0.;
  if whole < 1. {
    let g = grains(p, 0.00042);
    let w = 1. - whole;
    slope += g.n*w;
    color *= mix(vec3f(1.), g.c, w);
    gap = g.gap*w;
    clear = w*sat(g.c.z - 0.7);
    rough += 0.05*w;
  }

  // tongues of sand that came down a slip face
  let down = s.slope/max(steep, 0.001);
  let face = smoothstep(0.50, 0.60, steep)*s.sand;
  if face > 0. {
    let across = vec2f(dot(p, vec2f(-down.y, down.x)), dot(p, down));
    let t = noise(vec2f(across.x/7., across.y/90.)).rg - 0.5 + 0.35*(noise(vec2f(across.x/1.9, across.y/31.)).gr - 0.5);
    slope += face*0.16*t.x*vec2f(-down.y, down.x)*(1. - smoothstep(0.3, 2., wide));
    color *= 1. + face*0.10*t.y;
  }

  if stone > 0. {
    let bed = at.z*0.42 + 1.6*noise(p/90.).r + 0.5*small.r;
    let band = textureSampleLevel(noise_t, round_, vec2f(bed*0.11, 0.3), log2(max(wide*0.42*0.11*256., 1.))).r;
    let rock_c = mix(vec3f(0.055, 0.042, 0.038), vec3f(0.17, 0.115, 0.085), sat(band*1.5 - 0.3))*(0.7 + 0.6*small.g);
    color = mix(color, rock_c, stone);
    // lumps of two sizes; the texture says how much of them a pixel still shows
    let q = p/29. + 0.3;
    let large = textureSampleGrad(noise_t, round_, q, dx/29., dy/29.).g;
    let o = vec2f(0.012, 0.);
    let lumps = vec2f(small.r - textureSampleGrad(noise_t, round_, p/5.3 + o, dx/5.3, dy/5.3).r,
      small.r - textureSampleGrad(noise_t, round_, p/5.3 + o.yx, dx/5.3, dy/5.3).r)*9.;
    let cliffs = vec2f(large - textureSampleGrad(noise_t, round_, q + o, dx/29., dy/29.).g,
      large - textureSampleGrad(noise_t, round_, q + o.yx, dx/29., dy/29.).g)*11.;
    slope += stone*(1.65*lumps + 2.*cliffs);
    rough = mix(rough, 0.12, stone);
  }

  let mark = marks(p, s.slope, wide);
  slope += mark.xy;
  color *= 1. + mark.z;
  // the light
  let n = normalize(vec3f(-slope, 1.));
  let sun = lit(s.shade, 0., s.cell, 0.012);
  var ripple_shade = 1.;
  let near_ = (1. - smoothstep(0.10, 0.25, wide/f.ripples.x))*size;
  if near_ > 0.02 && sun > 0. && lamp.z > 0. {
    // the crests of ripples throw shadows
    let h0 = r.z;
    let amp = 0.02*f.ripples.x*size;
    let run = normalize(lamp.xy + vec2f(1e-5, 0.));
    // the ground itself leans, too
    let climb = (f.lamp.w - dot(s.slope, run))/amp;
    var most = -1.;
    let g = vec2f(max(wide, f.ripples.x*0.03), 0.);
    for (var i = 1; i <= 7; i++) {
      let t = f.ripples.x*0.115*f32(i);
      most = max(most, ripples(p + run*t, g, g.yx).z - h0 - t*climb);
    }
    ripple_shade = 1. - near_*smoothstep(-0.12, 0.32, most);
  }
  let facing = dot(n, lamp);
  // some of a rough surface always looks at the lamp
  let spread = sqrt(rough)*length(lamp.xy);
  let m = 0.5*(facing + sqrt(facing*facing + 0.64*spread*spread*spread));
  let v_n = max(dot(n, -d), 0.03);
  // sand throws light back, most where one looks along it
  let to_lamp = dot(-d, lamp);
  let back = 1. + 0.28*(1. - v_n)*max(to_lamp, 0.) + 0.18*(1. - v_n)*(1. - v_n);
  let shadow = sun*ripple_shade;
  var c = color/PI*l.sun.rgb*m*back*shadow*(1. - 0.55*gap);
  // light that shines through the edges toward us
  let through = pow(sat(-to_lamp), 3.)*(1. - v_n)*(1. - v_n);
  c += (color*0.10 + clear*0.10)*through*l.sun.rgb*sun*0.6;
  // the shine of the faces of many grains
  let hv = normalize(lamp - 0.999*d);
  let a2 = clamp(0.30 + rough*2., 0.09, 0.9);
  let nh = max(dot(n, hv), 0.);
  let q = nh*nh*(a2 - 1.) + 1.;
  let fres = 0.04 + 0.96*pow(1. - sat(dot(hv, lamp)), 5.);
  c += l.sun.rgb*shadow*fres*a2/(PI*q*q)*0.25*sat(m*3.)*(1. - stone*0.5);
  // the glow round the sun, softer
  let half_lit = 1. - smoothstep(-0.30, 0.30, s.shade.x/max(s.shade.y, 0.5*s.cell));
  c += color/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*half_lit;
  // the sky, and light from other sand
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*n.x + l.sky[2].rgb*n.y + l.sky[3].rgb*n.z), vec3f(0.));
  let sheet = f.sand.rgb/PI*(l.sun.rgb*max(lamp.z, 0.08)*0.8 + l.glow.rgb*0.3 + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  // what we see of the sand around is lit where it faces the lamp
  let bounce = sheet*((1. - s.open)*0.9 + 0.35*(1. - n.z));
  c += color*(dome*s.open*(1. - 0.6*gap) + bounce*(1. - 0.4*gap));

  // now and then a face throws the sun right at us
  if wide < 0.012 && stone < 0.5 {
    let e = exp2(ceil(log2(wide*1.3 + 1e-6)));
    let cell = vec2i(floor(p/e));
    let many = min(e/0.0005, 9.);
    let h = vec2f(hash(cell, 11u), hash(cell, 13u));
    if h.x < 0.0016*many {
      let tilt = normalize(n + 0.9*vec3f(h.y - 0.5, fract(h.y*31.) - 0.5, 0.));
      let hit = pow(max(dot(tilt, hv), 0.), 60.);
      let dot_ = 1. - smoothstep(0.10, 0.50, length(fract(p/e) - 0.5));
      c += l.sun.rgb*shadow*hit*0.7*dot_*(1. - smoothstep(0.004, 0.012, wide))/max(many*0.35, 1.);
    }
  }

  // sand on its way over the ground
  let along = dot(p, f.wind.xy);
  let side = dot(p, vec2f(-f.wind.y, f.wind.x));
  let windy = f.wind.z;
  let exposed = (1. - smoothstep(0., 0.5, s.still.x))*(1. - smoothstep(0.45, 0.6, steep));
  if windy > 0.05 && exposed > 0. {
    let t = f.wind.w;
    let meander = 1.2*(noise(vec2f((along - 5.*t)/60., side/25.)).r - 0.5);
    let at1 = vec2f((along - 6.5*t)/16., (side + meander)/3.1);
    let at2 = vec2f((along - 8.*t)/7., (side + 1.6*meander)/1.3 + 0.4);
    let gx = vec2f(dot(dx, f.wind.xy), dot(dx, vec2f(-f.wind.y, f.wind.x)));
    let gy = vec2f(dot(dy, f.wind.xy), dot(dy, vec2f(-f.wind.y, f.wind.x)));
    let a = textureSampleGrad(noise_t, round_, at1, gx/vec2f(16., 3.1), gy/vec2f(16., 3.1)).r;
    let b = textureSampleGrad(noise_t, round_, at2, gx/vec2f(7., 1.3), gy/vec2f(7., 1.3)).g;
    let gust = noise(vec2f((along - 9.*t)/160., side/110.)).g;
    let much = windy*exposed*smoothstep(0.62 - 0.3*windy, 0.95, 0.55*a + 0.35*b + 0.5*gust - 0.10);
    // along the ground one looks through more of it
    let thick = 1. - exp(-much*1.1/max(-d.z*2. + 0.12, 0.12)*0.35);
    let flying = f.sand.rgb*vec3f(1.15, 1.25, 1.35)*(l.sun.rgb*sun*(0.12 + 0.35*pow(sat(-to_lamp), 4.)) + l.glow.rgb*0.12 + PI*0.8*dome/PI*1.2);
    c = mix(c, flying, thick*0.75);
  }

  let left = left_after(at, far);
  c = c*left + air_color(d)*(1. - left);
  return vec4f(max(c, vec3f(0.)), 1./far);
}
