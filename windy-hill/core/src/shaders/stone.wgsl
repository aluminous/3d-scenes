// How one rock is cut (`rocks.rs`)
struct Carving {
  // the sides of the body
  planes: array<vec4f, 26>,
  // where its blocks sit, and how proud
  blocks: array<vec4f, 7>,
  // size of a flake, seed
  flake: vec4f,
  // mean radius, relief, tilt, depth of the cracks
  relief: vec4f,
  // from the stone to its grain
  grain: mat3x3f,
}
@group(2) @binding(0) var<uniform> stone: Carving;

// One flake of stone: a point of its face, which way that looks, chance, which block it belongs to
struct Flake {
  P: vec3f,
  N: vec3f,
  r: vec3f,
  b: i32,
}

// radius along d before anything has flaked off, and which way the stone faces there
fn body(d: vec3f, g: ptr<function, vec3f>) -> f32 {
  // a power of 32: edges stay sharp
  var s = 0.0;
  (*g) = vec3f(0.0);
  for (var k = 0; k < 26; k++) {
    let c = dot(d, stone.planes[k].xyz);
    if c > 0.12 {
      var q = c*c;
      q *= q;
      q *= q;
      q *= q;
      q *= q;
      s += q;
      (*g) += stone.planes[k].xyz*(q/c);
    }
  }
  // on its own its length can be too small a number to be squared
  (*g) = normalize((*g)/s);
  return stone.relief.x*pow(s, -1.0/32.0);
}

fn bend(u: vec3f) -> vec3f {
  return 0.30*sin(u.yzx*1.15 + stone.flake.w) + 0.11*sin(u.zxy*2.7 + stone.flake.w*2.3);
}

fn grain(p: vec3f) -> vec3f {
  let u = stone.grain*p/stone.flake.xyz;
  return u + bend(u);
}

fn flake(id: vec3i) -> Flake {
  let s = i32(stone.flake.w);
  let u = vec3f(id) + 0.5 + (h3(id, s) - 0.5)*0.85;
  var p = (u - bend(u))*stone.flake.xyz*stone.grain;
  var g: vec3f;
  var f: Flake;
  let d = normalize(p + 1e-5);
  let r = body(d, &g);
  p = d*r;
  f.r = h3(id, s + 1);
  var q = h3(id, s + 2) - 0.5;
  var m = 1e9;
  f.b = 0;
  for (var k = 0; k < 7; k++) {
    let v = stone.grain*(p - stone.blocks[k].xyz)*vec3f(0.45, 1.0, 0.75);
    let D = dot(v, v);
    if D < m {
      m = D;
      f.b = k;
    }
  }
  q = q*vec3f(0.30, 0.60, 0.74) + (h3(vec3i(f.b, 3, 0), s) - 0.5)*vec3f(0.34, 0.46, 0.56);
  f.N = normalize(g + q*stone.relief.z*stone.grain);
  f.P = p + g*((f.r.x - 0.5)*stone.relief.y + stone.blocks[f.b].w);
  return f;
}

// how far its plane stands off the body at O
fn rise(f: Flake, O: vec3f, g: vec3f) -> f32 {
  return clamp(dot(f.P - O, f.N)/max(dot(g, f.N), 0.35), -0.17*stone.relief.x, 0.10*stone.relief.x);
}
