// The open country: fields, river, woods. `land.rs` and `fields.rs` have the same rules
fn hsh(p: vec2i, s: i32) -> f32 {
  var h = u32(p.x)*374761393u + u32(p.y)*668265263u + u32(s)*1274126177u;
  h = (h ^ (h >> 13u))*1274126177u;
  return f32(h ^ (h >> 16u))*(1.0/4294967296.0);
}

fn vn(p: vec2f, s: i32) -> f32 {
  let i = vec2i(floor(p));
  let f = p - vec2f(i);
  let u = f*f*f*(f*(f*6.0 - 15.0) + 10.0);
  return mix(mix(hsh(i, s), hsh(i + vec2i(1, 0), s), u.x), mix(hsh(i + vec2i(0, 1), s), hsh(i + vec2i(1, 1), s), u.x), u.y);
}
const SF = vec2f(205.0, 118.0);

fn field_warp(p: vec2f) -> vec2f {
  var q = vec2f(0.9362*p.x + 0.3514*p.y, -0.3514*p.x + 0.9362*p.y);
  q.x += 46.0*sin(q.y/210.0 + 1.3) + 22.0*sin(q.y/83.0 + q.x/170.0);
  q.y += 34.0*sin(q.x/260.0 + 0.4) + 15.0*sin(q.x/97.0 + 2.1);
  q.x += 8.0*sin(q.y/21.0 + q.x/47.0);
  q.y += 6.0*sin(q.x/23.0 + 1.7);
  return q;
}

// The foot of the hill is open meadow; fields begin where it levels out. b: noise there
fn meadow_at(p: vec2f, b: f32) -> f32 {
  return sstep(550.0, 465.0, sqrt(length(p*p)) + (b - 0.5)*110.0);
}

// Folds: one side takes the sun, the other goes a tone down, with a brushed edge between them. nl: how much a side faces the sun
fn fold_tone(p: vec2f, nl: f32, b: f32, c: f32) -> vec3f {
  let tn = nl - F.sun.y + (b - 0.5)*0.12 + (c - 0.5)*0.07;
  let bl = sstep(0.0, 90.0, max(abs(p.x), abs(p.y)) - HALF);
  return mix(vec3f(1.0), vec3f(0.66, 0.78, 0.76), sstep(-0.045, -0.075, tn)*bl)*(1.0 + 0.07*sstep(0.06, 0.09, tn)*bl);
}

fn river_at(p: vec2f) -> f32 {
  let z = p.y;
  let X = -690.0 + 150.0*sin(z/390.0 + 0.6) + 62.0*sin(z/143.0 + 2.1) + 22.0*sin(z/61.0);
  let k = 0.385*cos(z/390.0 + 0.6) + 0.434*cos(z/143.0 + 2.1) + 0.36*cos(z/61.0);
  return abs(p.x - X)/sqrt(1.0 + k*k);
}

fn wood_at(p: vec2f, id: vec2i, e: f32) -> f32 {
  var n = vn(p/1500.0, 61)*0.5333 + vn(p*2.03/1500.0 + vec2f(17.1, 9.7), 62)*0.2667 + vn((p*2.03/1500.0 + vec2f(17.1, 9.7))*2.03 + vec2f(17.1, 9.7), 63)*0.2;
  let r = sqrt(length(p*p));
  n += 0.05*sstep(-400.0, 900.0, p.x);
  return max(sstep(0.600, 0.615, n), step(h3(vec3i(id, 1), 9).x, 0.15)*sstep(3.0, 8.0, e))*sstep(500.0, 560.0, r + (n - 0.5)*300.0);
}
