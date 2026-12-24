// A great flock of birds. Nobody leads it: all of them follow one winding round, each a little ahead of the next and at a distance of
// its own to the side, and along the flock those distances swell, shrink and twist. Every bird is written into the table of the city
// as two strokes, and from there on it is drawn like all the rest.
struct Flock {
  /// The middle of the round in the city, and how far they have come, from 0 to 2π.
  middle: vec3f,
  gone: f32,
  /// The eye, as seen from the same tile of the city, and how much of the round half the flock takes up.
  eye: vec3f,
  long: f32,
  /// How far the round leads across, up and along, and how far the flock spreads.
  reach: vec3f,
  wide: f32,
  /// How often it goes to and fro in each direction, and where it begins to.
  turns: vec3f,
  /// Half the span of a bird.
  span: f32,
  phase: vec3f,
  /// The first row in the table.
  first: u32,
  /// cos and sin of the bearing that the round lies along.
  way: vec2f,
  /// Marks for strokes close by, which are soft, and for those farther off, which are thin and dark.
  marks: vec2u,
}
@group(1) @binding(0) var<storage, read_write> table: array<vec4u>;
@group(2) @binding(0) var<uniform> flock: Flock;

/// Birds keep this far from whoever looks at them.
const SHY = 20.0;

fn led(a: f32) -> vec3f {
  let p = flock.reach * sin(flock.turns * a + flock.phase);
  return vec3f(p.x * flock.way.x + p.z * flock.way.y, p.y, p.z * flock.way.x - p.x * flock.way.y);
}
fn put(i: u32, a: vec3f, b: vec3f, marks: u32) {
  let at = flock.first + i * 2u;
  table[at] = bitcast<vec4u>(vec4f(a, b.x));
  table[at + 1u] = vec4u(bitcast<vec2u>(b.yz), marks, 0u);
}

@compute @workgroup_size(64)
fn fly(@builtin(global_invocation_id) id: vec3u) {
  let i = id.x;
  let time = frame.time;
  let luck = vec4f(pcg4(vec4u(i, i + 8191u, i + 16381u, i + 24571u) ^ vec4u(flock.first))) * UNIT;
  let more = vec4f(pcg4(vec4u(i + 32749u, i + 40961u, i + 49157u, i + 57347u))) * UNIT;

  // its place in the flock: along it, where they bunch up now and then, and off to the side
  var u = luck.x + luck.y - 1.0;
  u += 0.08 * sin(5.0 * u - 0.7 * time) + 0.03 * sin(11.0 * u + 0.9 * time);
  let out = sqrt(luck.z) * mix(0.45, 1.2, n1(u * 2.1 + time * 0.19 + 40.0)) * flock.wide;
  let roll = 2.1 * sin(time * 0.17 + u * 1.9) + 1.2 * sin(time * 0.29 - u * 3.1);
  let angle = luck.w * 6.2831853;
  let flat = vec2f(cos(angle), 0.32 * sin(angle)) * out;
  let off = vec2f(flat.x * cos(roll) - flat.y * sin(roll), flat.x * sin(roll) + flat.y * cos(roll));

  let a = flock.gone + u * flock.long;
  let there = led(a);
  let ahead = normalize(led(a + 0.02) - there);
  let side = normalize(vec3f(ahead.z, 0.0, -ahead.x) + vec3f(1e-4, 0.0, 0.0));
  let up = cross(ahead, side);
  let drift = sin(vec3f(0.9, 1.1, 0.8) * time + more.xyz * 6.2831853) * flock.span * 1.6;
  var p = flock.middle + there + side * off.x + up * off.y + drift;
  let away = p - flock.eye;
  let far = max(length(away), 0.1);
  p = flock.eye + away * (sqrt(far * far + SHY * SHY) / far);

  // wings beat, and rest now and then
  let glides = sin(time * 0.6 + more.w * 6.0) <= -0.3;
  let beat = sin(time * mix(7.0, 10.0, more.x) + more.y * 6.2831853) * select(0.62, 0.12, glides) + 0.12;
  let wing = side * flock.span;
  let tip = up * beat * flock.span - ahead * 0.25 * flock.span;
  // each goes over from one kind of stroke to the other at a distance of its own
  let marks = select(flock.marks.x, flock.marks.y, far > mix(180.0, 340.0, more.z)) | (u32(luck.w * 255.0) << 8u);
  if flock.span < 1.5 * frame.fine * far {
    // too far away to tell its wings apart
    put(i * 2u, p - wing, p + wing, marks);
    put(i * 2u + 1u, vec3f(0.0), vec3f(0.0), 0u);
  } else {
    put(i * 2u, p, p - wing + tip, marks);
    put(i * 2u + 1u, p, p + wing + tip, marks);
  }
}
