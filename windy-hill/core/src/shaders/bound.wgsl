// Notes of each patch of a rock where it is and which way it faces, once. What nobody can ever see has a radius below 0
var<private> p: array<vec3f, 80>;

// which way a triangle faces, or nothing if it has no area
fn face(a: u32, b: u32, c: u32) -> vec3f {
  let n = cross(p[b] - p[a], p[c] - p[a]);
  return n/max(length(n), 1e-12);
}

// Where a point is buried: bit j, deep inside the rock j that leans on this one, bit 6, well under the ground
fn buried(p: vec3f) -> u32 {
  var out = 0u;
  let P = p*job.reach;
  for (var j = 0; j < 6; j++) {
    var inside = edge_of(j) < edge_of(j + 1);
    for (var m = edge_of(j); m < edge_of(j + 1) && inside; m++) {
      let side = job.sides[m];
      // flakes and cracks leave no less than 0.7 of a rock
      inside = dot(side.xyz, P - job.rocks[j].xyz) < 0.7*(side.w - dot(side.xyz, job.rocks[j].xyz));
    }
    out |= select(0u, 1u, inside) << u32(j);
  }
  let W = job.place.xyz + P;
  if job.place.w > 0.5 && W.y < h_grad(W.xz).x - 0.4 {
    out |= 64u;
  }
  return out;
}

@compute @workgroup_size(64)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  if id.x >= 5u*job.across*job.across {
    return;
  }
  let first = job.first + patch_corner(id.x, job.across);
  var hidden = 127u;
  var lo = vec3f(1.0);
  var hi = vec3f(-1.0);
  for (var y = 0u; y < 80u; y += 16u) {
    for (var x = 0u; x <= 8u; x++) {
      let q = points[first + corner_in(y + x, job.across)];
      p[y + x] = vec3f(unpack2x16snorm(q.x), unpack2x16snorm(q.y).x);
      lo = min(lo, p[y + x]);
      hi = max(hi, p[y + x]);
      hidden &= buried(p[y + x]);
    }
  }
  let middle = (lo + hi)*0.5;
  var r = 0.0;
  var all = vec3f(0.0);
  for (var y = 0u; y < 80u; y += 16u) {
    for (var x = 0u; x <= 8u; x++) {
      let i = y + x;
      r = max(r, distance(p[i], middle));
      if y < 64u && x < 8u {
        all += face(i, i + 1u, i + 16u) + face(i + 16u, i + 1u, i + 17u);
      }
    }
  }
  // the cosine of the largest angle between that and any of them
  let axis = all/max(length(all), 1e-12);
  var least = 1.0;
  for (var y = 0u; y < 64u; y += 16u) {
    for (var x = 0u; x < 8u; x++) {
      let i = y + x;
      let n = array<vec3f, 2>(face(i, i + 1u, i + 16u), face(i + 16u, i + 1u, i + 17u));
      for (var j = 0; j < 2; j++) {
        least = min(least, select(1.0, dot(n[j], axis), dot(n[j], n[j]) > 0.5));
      }
    }
  }
  // its sine; 1 if they face all ways. Both a little more than that, because they are rounded
  let spread = select(1.0, min(sqrt(1.0 - min(least*least, 1.0)) + 0.002, 1.0), least > 0.0);
  bounds[job.first_patch + id.x] = vec4u(pack2x16snorm(middle.xy), pack2x16snorm(vec2f(middle.z, select(-1.0, r + 0.0002, hidden == 0u))), pack2x16snorm(axis.xy), pack2x16snorm(vec2f(axis.z, spread)));
}
