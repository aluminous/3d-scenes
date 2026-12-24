// Cells with straight edges. What stones, plates of rock, fields and foam are cut from.
fn h3(c: vec3i, s: i32) -> vec3f {
  return vec3f(pcg(vec3u(c + 8192 + vec3i(s*17, s*59, s*83))) >> vec3u(8u))*(1.0/16777216.0);
}

// nearest cell, distance in metres to its closest edge, direction to that edge and who lives across it
fn plates2(u: vec2f, S: vec2f, seed: i32, id: ptr<function, vec2i>, nb: ptr<function, vec2i>, e: ptr<function, f32>, g: ptr<function, vec2f>) {
  let b = vec2i(floor(u));
  var o1 = vec2i(0);
  let f = u - vec2f(b);
  var r1 = vec2f(0.0);
  var m = 1e9;
  for (var i = 0; i < 9; i++) {
    let o = vec2i(i % 3, i/3) - 1;
    let r = vec2f(o) + 0.5 + (h3(vec3i(b + o, 0), seed).xy - 0.5)*0.85 - f;
    let d = dot(r, r);
    if d < m {
      m = d;
      r1 = r;
      o1 = o;
    }
  }
  (*id) = b + o1;
  (*nb) = (*id);
  (*e) = 1e9;
  (*g) = vec2f(1.0, 0.0);
  for (var i = 0; i < 9; i++) {
    if i == 4 {
      continue;
    }
    let o = o1 + vec2i(i % 3, i/3) - 1;
    let r = vec2f(o) + 0.5 + (h3(vec3i(b + o, 0), seed).xy - 0.5)*0.85 - f;
    let w = r - r1;
    let q = w/S;
    let k = dot(0.5*(r1 + r), w)/length(q);
    if k < (*e) {
      (*e) = k;
      (*g) = q;
      (*nb) = b + o;
    }
  }
  (*g) = normalize((*g));
}
// the second closest edge, for rounding corners
var<private> ee: f32;

fn plates3(u: vec3f, S: vec3f, seed: i32, id: ptr<function, vec3i>, nb: ptr<function, vec3i>, e: ptr<function, f32>, g: ptr<function, vec3f>) {
  let b = vec3i(floor(u));
  var o1 = vec3i(0);
  let f = u - vec3f(b);
  var r1 = vec3f(0.0);
  var m = 1e9;
  for (var i = 0; i < 27; i++) {
    let o = vec3i(i % 3, i/3 % 3, i/9) - 1;
    let r = vec3f(o) + 0.5 + (h3(b + o, seed) - 0.5)*0.85 - f;
    let d = dot(r, r);
    if d < m {
      m = d;
      r1 = r;
      o1 = o;
    }
  }
  (*id) = b + o1;
  (*nb) = (*id);
  ee = 1e9;
  (*e) = ee;
  (*g) = vec3f(1.0, 0.0, 0.0);
  for (var i = 0; i < 27; i++) {
    if i == 13 {
      continue;
    }
    let o = o1 + vec3i(i % 3, i/3 % 3, i/9) - 1;
    let r = vec3f(o) + 0.5 + (h3(b + o, seed) - 0.5)*0.85 - f;
    let w = r - r1;
    let q = w/S;
    let k = dot(0.5*(r1 + r), w)/length(q);
    if k < (*e) {
      ee = (*e);
      (*e) = k;
      (*g) = q;
      (*nb) = b + o;
    } else {
      ee = min(ee, k);
    }
  }
  (*g) = normalize((*g));
}
