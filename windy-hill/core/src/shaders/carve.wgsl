// Carves a rock out of a ball of points, once
struct Job {
  // the sides of the rocks that lean on this one, and a sphere round each of those
  sides: array<vec4f, 130>,
  rocks: array<vec4f, 6>,
  // where the sides of each begin
  edges: array<vec4i, 2>,
  // where it stands; 1 if on the hill, -1 for a loose stone that lies about in many places
  place: vec4f,
  // angle between points
  step: f32,
  // how many points, where they begin in the ball and in the finished mesh
  points: u32,
  ball: u32,
  first: u32,
  // radius of a ball that holds it all
  reach: f32,
  // how it is cut
  stone: u32,
}
@group(2) @binding(1) var<uniform> job: Job;
@group(2) @binding(2) var<storage, read> ball: array<f32>;
// place and how open the sky is; normal and how far the stone was cut back along it. See `rock.wgsl`
@group(2) @binding(3) var<storage, read_write> points: array<vec4u>;

fn edge_of(j: i32) -> i32 {
  return job.edges[j >> 2u][j & 3];
}

@compute @workgroup_size(64)
fn cs(@builtin(global_invocation_id) id_: vec3u) {
  if id_.x >= job.points {
    return;
  }
  which = job.stone;
  let from_ = (job.ball + id_.x)*3u;
  var d = normalize(vec3f(ball[from_], ball[from_ + 1u], ball[from_ + 2u]));
  var g: vec3f;
  var q: vec3f;
  var r = body(d, &g);
  var O = d*r;
  var id: vec3i;
  var nb: vec3i;
  var e: f32;
  plates3(grain(O), stones[which].flake.xyz, i32(stones[which].flake.w), &id, &nb, &e, &q);
  let A = flake(id);
  let B = flake(nb);
  // on both sides of a joint the nearest points are drawn onto it: every flake ends in a clean edge with an upright step below
  var tb = q*stones[which].grain;
  tb -= g*dot(tb, g);
  let ts = max(length(tb), 0.25);
  let es = e/ts;
  tb /= ts;
  if es*length(tb - d*dot(tb, d)) < job.step*r*mix(1.12, 1.6, sstep(2.5, 6.0, stones[which].flake.y/(job.step*r))) {
    O += tb*(es - 0.015*stones[which].flake.y);
    d = normalize(O);
    r = body(d, &g);
    O = d*r;
    e = 0.0;
  }
  let gr = select(sstep(stones[which].relief.w*1.1, 0.0, e), 0.0, A.b == B.b);
  let back = rise(A, O, g) - stones[which].relief.w*gr;
  let P = O + g*back;
  // open sky above each point, with the hill and the neighbouring rocks in the way
  var oc = 0.0;
  let Lm = 1.5*stones[which].relief.x;
  let o = P + A.N*0.05*stones[which].relief.x;
  let t1 = normalize(cross(A.N, select(vec3f(1, 0, 0), vec3f(0, 1, 0), abs(A.N.y) < 0.9)));
  let t2 = cross(A.N, t1);
  for (var i = 0; i < 12; i++) {
    let y = sqrt(1.0 - (f32(i) + 0.5)/12.0);
    let a = f32(i)*2.39996;
    let k = sqrt(1.0 - y*y);
    var hit = 0.0;
    let l = (t1*cos(a) + t2*sin(a))*k + A.N*y;
    for (var j = 0; j < 6; j++) {
      let s0 = edge_of(j);
      let s1 = edge_of(j + 1);
      if s0 == s1 {
        continue;
      }
      let c = job.rocks[j].xyz - o;
      let b = dot(c, l);
      let D = dot(c, c);
      let u = job.rocks[j].w - D + b*b;
      if u < 0.0 || (b < 0.0 && D > job.rocks[j].w) || b - sqrt(u) > Lm {
        continue;
      }
      var n0 = 0.0;
      var n1 = Lm;
      for (var m = s0; m < s1 && n0 < n1; m++) {
        let dn = dot(job.sides[m].xyz, l);
        let h = job.sides[m].w - dot(job.sides[m].xyz, o);
        if dn > 1e-4 {
          n1 = min(n1, h/dn);
        } else if dn < -1e-4 {
          n0 = max(n0, h/dn);
        } else if h < 0.0 {
          n1 = -1.0;
        }
      }
      if n0 < n1 {
        hit = max(hit, 1.0 - n0/Lm);
      }
    }
    if job.place.w > 0.5 {
      for (var m = 0; m < 3; m++) {
        let t = (0.12 + 0.35*f32(m*m)*0.5)*stones[which].relief.x;
        let w = job.place.xyz + o + l*t;
        if w.y < h_grad(w.xz).x {
          hit = max(hit, 1.0 - t/Lm);
        }
      }
    }
    oc += hit;
  }
  // 2: a loose stone, shaded by its height above the ground instead
  let open = select((1.0 - oc/12.0)*(1.0 - 0.75*gr), 2.0, job.place.w < 0.0);
  let place = vec4f(P/job.reach, open*0.5);
  let face = vec4f(g, back/job.reach);
  points[job.first + id_.x] = vec4u(pack2x16snorm(place.xy), pack2x16snorm(place.zw), pack2x16snorm(face.xy), pack2x16snorm(face.zw));
}
