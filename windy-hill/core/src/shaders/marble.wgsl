// Four noises in a cube that repeats, for the inside of the stone
@group(0) @binding(0) var to: texture_storage_3d<rgba8unorm, write>;

fn h(c: vec3i, s: i32) -> f32 {
  var v = vec3u(c + vec3i(s*17, s*59, s*83))*1664525u + 1013904223u;
  v.x += v.y*v.z;
  v.y += v.z*v.x;
  v.z += v.x*v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y*v.z;
  return f32(v.x >> 8u)*(1.0/16777216.0);
}

fn vn(p: vec3f, per: i32, s: i32) -> f32 {
  let i = vec3i(floor(p));
  var f = p - vec3f(i);
  f = f*f*f*(f*(f*6.0 - 15.0) + 10.0);
  var r = 0.0;
  for (var k = 0; k < 8; k++) {
    let o = vec3i(k & 1, (k >> 1) & 1, k >> 2);
    let w = mix(1.0 - f, f, vec3f(o));
    r += w.x*w.y*w.z*h((i + o) % per, s);
  }
  return r;
}

@compute @workgroup_size(4, 4, 4)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let p = (vec3f(id) + 0.5)/vec3f(textureDimensions(to));
  var q = vec4f(0.0);
  for (var c = 0; c < 4; c++) {
    var a = 0.5;
    var r = 0.0;
    var n = 0.0;
    var per = 5 + c;
    for (var k = 0; k < 4; k++) {
      r += a*vn(p*f32(per), per, c*11 + k);
      n += a;
      a *= 0.52;
      per *= 2;
    }
    q[c] = clamp((r/n - 0.5)*2.1 + 0.5, 0.0, 1.0);
  }
  textureStore(to, id, q);
}
