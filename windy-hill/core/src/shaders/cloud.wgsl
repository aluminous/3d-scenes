// Paints one tile of a panorama of clouds
struct Tile {
  // toward the light, seen from the panorama, which turns
  light: vec3f,
  // how far the clouds have risen
  time: f32,
  // the tile, in pixels
  from_: vec2u,
  to_: vec2u,
  // angle of one pixel
  angle: f32,
}
struct Cloud {
  // a sphere round all of it
  bound: vec4f,
  // height of its base, size, seed
  kind: vec4f,
  lobes: array<vec4f, 16>,
}
@group(0) @binding(0) var<uniform> tile: Tile;
@group(0) @binding(1) var<storage, read> clouds: array<Cloud>;
@group(0) @binding(2) var t_billows: texture_3d<f32>;
@group(0) @binding(3) var s_repeat: sampler;
@group(0) @binding(4) var to: texture_storage_2d<rgba8unorm, write>;

fn sstep(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a)/(b - a), 0.0, 1.0);
  return t*t*(3.0 - 2.0*t);
}

const NL = 16;
const E0 = -0.035;
const E1 = 1.05;
var<private> L: array<vec4f, NL>;
var<private> I: vec4f;
var<private> SD: vec3f;

fn sat(x: f32) -> f32 {
  return clamp(x, 0.0, 1.0);
}

fn bump(p: vec3f) -> f32 {
  return clamp((textureSampleLevel(t_billows, s_repeat, p, 0.0).x - 0.52)*2.1, 0.0, 1.0);
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
  let h = max(k - abs(a - b), 0.0)/k;
  return min(a, b) - h*h*k*0.25;
}

fn body(p: vec3f) -> f32 {
  var d = 1e9;
  for (var i = 0; i < NL; i++) {
    let s = L[i];
    if s.w <= 0.0 {
      break;
    }
    d = smin(d, length(p - s.xyz) - s.w, I.y*0.045);
  }
  return d;
}

fn map(p: vec3f, oct: i32) -> f32 {
  // S = cloud size in metres
  let S = I.y;
  var q = p + I.z*937.0;
  // the towers lean this way and that on their way up
  let g = textureSampleLevel(t_billows, s_repeat, q/(S*2.1), 0.0).y - 0.5;
  var d = body(p + SD*g*S*0.30);
  if d > S*0.24 {
    return d - S*0.16;
  }
  q.y -= tile.time;
  q += g*S*0.10;
  d -= S*0.098*(bump(q/(S*1.30)) - 0.45);
  d -= S*0.074*(bump(q.zxy/(S*0.60) + 0.31) - 0.45);
  if oct > 2 {
    d -= S*0.030*(bump(q.yzx/(S*0.31) + 0.57) - 0.45);
  }
  if oct > 3 {
    d -= S*0.009*(bump(q/(S*0.145) + 0.13) - 0.45);
  }
  // soft flat base
  let fl = I.x - p.y + S*0.10*(bump(q/(S*0.8)) - 0.5);
  let k = S*0.10;
  let h = max(k - abs(d - fl), 0.0)/k;
  return max(d, fl) + h*h*k*0.25;
}

// tetrahedral gradient in a loop: one inlined copy of map() keeps Direct3D compile times sane
fn nrm(p: vec3f, e: f32, oct: i32) -> vec3f {
  var n = vec3f(0.0);
  for (var i = 0; i < 4; i++) {
    let k = 2.0*vec3f(f32(((i + 3) >> 1) & 1), f32((i >> 1) & 1), f32(i & 1)) - 1.0;
    n += k*map(p + k*e, oct);
  }
  return normalize(n);
}

@compute @workgroup_size(8, 8)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let at = tile.from_ + id.xy;
  if any(at >= tile.to_) {
    return;
  }
  let u = (vec2f(at) + 0.5)/vec2f(textureDimensions(to));
  textureStore(to, at, painted(u));
}

// light, distance, how far it turns away, cover
fn painted(u: vec2f) -> vec4f {
  let az = (u.x - 0.5)*6.2831853;
  let el = mix(E0, E1, u.y);
  let rd = vec3f(sin(az)*cos(el), sin(el), -cos(az)*cos(el));
  var out = vec4f(0.5, 1.0, 1.0, 0.0);
  for (var c = 0u; c < arrayLength(&clouds); c++) {
    let B = clouds[c].bound;
    let b = dot(B.xyz, rd);
    let q = dot(B.xyz, B.xyz) - b*b;
    if b < 0.0 || q > B.w*B.w {
      continue;
    }
    let hh = sqrt(B.w*B.w - q);
    var t = max(0.0, b - hh);
    let t1 = b + hh;
    I = clouds[c].kind;
    SD = normalize(vec3f(-B.z, 0.0, B.x));
    L = clouds[c].lobes;
    var best = 1e9;
    var bt = t;
    var hit = false;
    for (var i = 0; i < 84; i++) {
      let d = map(rd*t, 4);
      let r = d/(t*tile.angle);
      if r < best {
        best = r;
        bt = t;
      }
      if r < 0.35 {
        hit = true;
        break;
      }
      t += max(d*0.62, t*tile.angle*0.5);
      if t > t1 {
        break;
      }
    }
    if !hit && best > 2.5 {
      continue;
    }
    let p = rd*bt;
    let S = I.y;
    let n = nrm(p, S*0.006, 4);
    let m = nrm(p, S*0.05, 2);
    var occ = 0.0;
    for (var i = 1; i <= 4; i++) {
      let s = S*0.075*f32(i*i)*0.62;
      occ += sat(1.0 - map(p + tile.light*s + m*S*0.02, 2)/(s*0.55))*0.25;
    }
    let ao = sat(map(p + n*S*0.05, 3)/(S*0.05));
    let hy = sat((p.y - I.x)/(S*0.9));
    let lam = dot(normalize(n*0.75 + m*0.45), tile.light);
    var v = 0.37 + 0.38*lam - 0.27*occ + 0.20*(ao - 0.62) + 0.10*hy + 0.05*n.y;
    // light bleeding through thin edges when the sun stands behind
    v += 0.16*pow(sat(dot(rd, tile.light)), 6.0)*(1.0 - sat(-dot(n, rd)));
    let dist = length(p.xz);
    var hz = sat(1.0 - exp(-max(0.0, dist - 6500.0)/16000.0));
    hz = max(hz, sstep(0.17, 0.0, asin(rd.y))*0.75*(0.35 + 0.65*hz));
    hz += 0.42*(1.0 - sstep(0.0, 0.30, hy));
    let cov = select(0.5*(1.0 - best/2.5), 1.0, hit);
    if cov > out.w {
      out = vec4f(sat(v), sat(hz), sat(-dot(normalize(n + m*0.9), rd)), cov);
    }
    if hit {
      break;
    }
  }
  return out;
}
