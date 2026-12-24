// What a gust tears off and a touch whirls up, on its way through the air
struct Drift {
  // the crown of the nearest tree: its middle, half its size
  crown: vec3f,
  wide: vec3f,
  // seconds in this step
  dt: f32,
  // where a finger goes: from, to
  touch: vec4f,
  // a spot a little ahead of the visitor
  middle: vec2f,
  // how many a finger whirls up in this step
  struck: f32,
  // another number in every step
  chance: i32,
}
@group(1) @binding(0) var<uniform> S: Drift;
@group(1) @binding(1) var<storage, read_write> petals: array<Petal>;

// how many a gust tears off in a second, how far from the middle at most, along its way and aside, and how fast it runs (as in `scene.rs`)
const TORN = 2400.0;
const NEAR = vec2f(22.0, 15.0);
const PACE = 16.0;

// how far the front of a gust that was sent off lags behind here, in metres (`wind_at`)
fn lag(p: vec2f) -> f32 {
  return nz((p - F.wind.xy*F.wind.w*1.4)/37.0 + 0.37).z*9.0;
}

// what flies off there: among the poppies mostly their petals
fn kind_at(p: vec2f, r: vec2f) -> u32 {
  let field = sstep(12.0, 5.0, distance(p, vec2f(194.5, 168.8)));
  let red = mix(0.36*sstep(0.40, 0.60, nz(p/31.0).z*0.6 + nz(p/12.0 + 0.21).x*0.4) + 0.12, 0.85, field);
  if r.x < red {
    return 0u;
  }
  return select(select(3u, 2u, r.y < 0.70), 1u, r.y < 0.45);
}

@compute @workgroup_size(64)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let i = id.x;
  let count = arrayLength(&petals);
  if i >= count {
    return;
  }
  var o = petals[i];
  let r = rnd3(vec3i(i32(i), 11, 5));
  let to = F.gust.xy;
  if o.left <= 0.0 {
    let c = rnd3(vec3i(i32(i), S.chance, 9));
    let d = rnd3(vec3i(i32(i), S.chance, 31));
    var p = vec2f(0.0);
    var way = vec3f(0.0, 1.3, 0.0);
    var leaf = false;
    if c.x*f32(count) < S.struck {
      // thrown up, and along with the finger
      p = mix(S.touch.xy, S.touch.zw, d.x) + (d.yz - 0.5)*0.7;
      let along = (S.touch.zw - S.touch.xy)/S.dt;
      let thrown = along*min(1.0, 5.0/max(length(along), 0.01))*(0.3 + 0.7*d.y);
      way = vec3f(thrown.x, 5.0 + 4.0*d.z, thrown.y);
    } else if F.gust.z > 0.05 && i % 16u == 0u && S.wide.x > 0.0 {
      // out of the tree
      let a = d.y*6.28;
      p = S.crown.xz + S.wide.xz*sqrt(d.x)*0.9*vec2f(cos(a), sin(a));
      let k = F.gust.w - dot(p, to) - lag(p);
      leaf = k > 0.0 && k < 14.0 && c.y < 2.0*S.dt;
      if !leaf {
        return;
      }
    } else if F.gust.z > 0.05 && c.y*f32(count) < TORN*F.gust.z*S.dt {
      // right at the front, most of them near us
      let along = F.gust.w - d.x*PACE*S.dt;
      if abs(along - dot(S.middle, to)) > NEAR.x {
        return;
      }
      let across = vec2f(-to.y, to.x);
      let s = d.y*2.0 - 1.0;
      p = to*along + across*(dot(S.middle, across) + s*sqrt(abs(s))*NEAR.y);
      p -= to*lag(p);
    } else {
      return;
    }
    let hg = h_grad(p);
    let m = mask_at(p);
    if !leaf && (m.x < 0.2 || m.y < 0.2 || bare(p, hg) || tarn_at(p) < 0.4) {
      return;
    }
    o.at = vec3f(p.x, hg.x + 0.2 + 0.3*c.z, p.y);
    if leaf {
      o.at.y = S.crown.y + S.wide.y*sqrt(1.0 - d.x*0.8)*(d.z*1.6 - 0.8);
    }
    o.way = way + vec3f(d.x - 0.5, d.y - 0.5, d.z - 0.5)*1.5;
    o.left = 4.0 + 4.0*c.z;
    o.kind = select(kind_at(p, vec2f(fract(d.x*37.0), fract(d.z*53.0))), 4u, leaf);
  }
  // The air there: the wind, and behind the front of the gust long rolls of air that lie along its way
  let water = tarn_at(o.at.xz) < -0.1;
  let ground = select(h_grad(o.at.xz).x, TARN.y, water);
  let over = o.at.y - ground;
  let k = F.gust.w - dot(o.at.xz, to) - lag(o.at.xz);
  let e = select(0.0, F.gust.z*exp(-k*0.055)*sat(k*0.5 + 0.5), k > -1.0);
  let T = F.cam.w;
  let across = vec2f(-to.y, to.x);
  let roll = sin(dot(o.at.xz, across)*0.62 + sin(dot(o.at.xz, to)*0.11 + T*0.4)*1.4);
  let q = o.at*0.7 + r*0.9;
  let eddy = vec3f(sin(q.y*1.9 + T*2.1) + cos(q.z*1.3 - T*1.7), 0.8*sin(q.x*1.1 + T*1.9) + 0.7*cos(q.z*1.7 + T*2.7), sin(q.x*1.5 - T*2.3) + cos(q.y*1.6 + T*1.4));
  let along = F.wind.xy*(0.6 + 3.0*F.wind.z) + to*7.0*e + across*(over - 2.6)*0.9*roll*e;
  var air = vec3f(along.x, e*(8.5*exp(-over*0.24) + 2.6*roll), along.y) + eddy*(0.30 + 0.35*F.wind.z + 1.2*e);
  // seeds hang in the air, blades and leaves are heavier
  let kind = o.kind & 7u;
  let fall = select(select(1.20, 0.20, kind == 2u), 0.80, kind < 2u);
  let slow = select(select(0.25, 0.09, kind == 2u), 0.16, kind < 2u);
  air.y -= fall;
  if o.kind >= 8u {
    air = vec3f(along.x, 0.0, along.y)*0.05;
  }
  o.way += (air - o.way)*(1.0 - exp(-S.dt/slow));
  if over < 0.35 && !water {
    // among the blades it gets stuck
    o.way *= exp(-S.dt*5.0*sat(1.0 - over/0.35)*step(o.way.y, 0.0));
  }
  o.at += o.way*S.dt;
  o.left -= S.dt;
  if o.at.y < ground + 0.02 {
    if water && kind != 3u {
      o.at.y = ground + 0.015;
      if o.kind < 8u {
        o.kind += 8u;
        o.left = 3.0 + 4.0*r.z;
      }
    } else {
      o.left = 0.0;
    }
  }
  if distance(o.at.xz, S.middle) > 70.0 {
    o.left = 0.0;
  }
  petals[i] = o;
}
