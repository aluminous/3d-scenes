// Marks pressed into the sand by feet and fingers, washed away by the sea.
struct Press { pos: vec2f, dir: vec2f, depth: f32, radius: f32, row: u32, pad: u32 }; // radius: 0 for a foot
@group(1) @binding(0) var<uniform> P: Press;
@group(1) @binding(1) var<storage, read_write> marks: array<f32>;
@group(1) @binding(2) var t_surf: texture_2d<f32>;

fn blob(q: vec2f, r: vec2f) -> f32 { let d = q / r; return dot(d, d); }

@compute @workgroup_size(8, 8, 1)
fn cs_press(@builtin(global_invocation_id) id: vec3u) {
  let at = vec2i(floor((P.pos - MARK_MIN) * MARK_PER_M)) - 16 + vec2i(id.xy);
  if (any(at < vec2i(0)) || at.x >= i32(MARK_W) || at.y >= i32(MARK_H)) { return; }
  let q = MARK_MIN + (vec2f(at) + 0.5) / MARK_PER_M - P.pos;
  let l = vec2f(dot(q, vec2f(-P.dir.y, P.dir.x)), dot(q, P.dir));
  var d: f32;
  if (P.radius == 0.0) { // a bare foot: ball, arch and heel
    d = min(blob(l - vec2f(0.0, 0.065), vec2f(0.050, 0.075)), min(blob(l + vec2f(0.0, 0.085), vec2f(0.036, 0.045)), blob(l - vec2f(0.012, 0.0), vec2f(0.028, 0.09))));
  } else { d = blob(l, vec2f(P.radius)); }
  let i = u32(at.y) * MARK_W + u32(at.x);
  let dent = -P.depth * smoothstep(1.25, 0.35, d);
  let rim = P.depth * 0.38 * smoothstep(1.1, 1.7, d) * smoothstep(3.6, 1.8, d);
  let was = marks[i];
  // sand pushed out of the way piles up beside the mark, but does not fill what was dug before
  let beside = select(max(was, rim), was, was < -0.0005);
  marks[i] = clamp(select(beside, min(was, dent), d <= 1.3), -0.06, 0.03);
}

// One thirty-second of the window every frame.
@compute @workgroup_size(8, 8, 1)
fn cs_fade(@builtin(global_invocation_id) id: vec3u) {
  let at = vec2u(id.x, id.y + P.row);
  let p = MARK_MIN + (vec2f(at) + 0.5) / MARK_PER_M;
  let i = at.y * MARK_W + at.x;
  let v = marks[i];
  if (v == 0.0) { return; }
  let uv = sim_uv(p);
  let s = textureSampleLevel(t_surf, s_clamp, uv, 0.0);
  let wet = select(0.0, smoothstep(0.004, 0.03, s.y) * (0.25 + min(length(s.zw), 2.0) * 0.5), all(uv > vec2f(0.0)) && all(uv < vec2f(1.0)));
  // each texel gets its turn after 32 frames; the numbers are for 60 of them a second
  let k = v * pow(max(1.0 - wet, 1e-4) * 0.9985, F.misc.y * 60.0);
  marks[i] = select(k, 0.0, abs(k) < 0.0004);
}
