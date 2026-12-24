// Shapes the mountains around the map, once for each world. `fs_rise` finds how high they are: crests, then gullies that
// water has cut into their flanks. `fs_carve` finds from that which way each spot faces and how much sky it sees.
#include common
#include screen
#include ring
#include gullies
@group(1) @binding(0) var<uniform> origin: vec4f;  // xy: where in the endless noise this world lies
@group(1) @binding(1) var t_rise: texture_2d<f32>;

// Gradient noise: its value, about -0.7 to 0.7, and its slope
fn swell(p: vec2f) -> vec3f {
  let cell = floor(p);
  let f = p - cell;
  let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  let ga = hash32(cell).xy * 2.0 - 1.0;
  let gb = hash32(cell + vec2f(1.0, 0.0)).xy * 2.0 - 1.0;
  let gc = hash32(cell + vec2f(0.0, 1.0)).xy * 2.0 - 1.0;
  let gd = hash32(cell + vec2f(1.0, 1.0)).xy * 2.0 - 1.0;
  let a = dot(ga, f);
  let b = dot(gb, f - vec2f(1.0, 0.0));
  let c = dot(gc, f - vec2f(0.0, 1.0));
  let d = dot(gd, f - vec2f(1.0, 1.0));
  let k = a - b - c + d;
  return vec3f(a + u.x * (b - a) + u.y * (c - a) + u.x * u.y * k,
    ga + u.x * (gb - ga) + u.y * (gc - ga) + u.x * u.y * (ga - gb - gc + gd) + du * (u.yx * k + vec2f(b, c) - a));
}

// Sharp crests, with smaller ones on their flanks: height from 0 to about 1, and slope per metre
fn crests(p: vec2f) -> vec3f {
  var sum = vec3f(0.0);
  var share = 0.62;
  var scale = 1.0 / 1700.0;
  var higher = 1.0;
  for (var i = 0; i < 4; i++) {
    let w = swell(p * scale + origin.xy + f32(i) * 31.7) * 1.7;
    let bend = sqrt(w.x * w.x + 0.002);
    let ridge = max(1.0 - bend, 0.0);
    sum += share * higher * vec3f(ridge * ridge, -2.0 * ridge * w.x / bend * scale * w.yz);
    higher = mix(0.35, 1.0, ridge);
    share *= 0.45;
    scale *= 2.1;
  }
  return sum;
}

fn mountain(p: vec2f, out: f32) -> f32 {
  var h = crests(p) * (230.0 + 420.0 * out);
  var size = 360.0;
  for (var i = 0; i < 5; i++) {
    let steep = length(h.yz);
    let depth = size * 0.11 * min(steep, 1.5);
    let g = gullies(p / size + origin.xy + f32(i) * 17.0, vec2f(h.z, -h.y) / max(steep, 0.05));
    h += depth * vec3f(g.x, g.yz / size);
    size *= 0.5;
  }
  return h.x - 25.0;
}

@fragment fn fs_rise(v: Screen) -> @location(0) vec4f {
  let p = ring_place(v.uv);
  let beyond = max(abs(p.x), abs(p.y)) - HALF;
  // Past its edge the map goes on as its own mirror image, which soon gives way to the mountains
  let land = height_at(sign(p) * min(abs(p), 2.0 * HALF - abs(p)));
  if (beyond < -4.0) { return vec4f(land - 8.0); } // hidden below the map
  return vec4f(mix(land - 1.0, mountain(p, v.uv.y), smoothstep(0.0, 420.0, beyond)));
}

fn rise_at(uv: vec2f) -> f32 { return textureSampleLevel(t_rise, s_sky, uv, 0.0).r; }
@fragment fn fs_carve(v: Screen) -> @location(0) vec4f {
  let p = ring_place(v.uv);
  let y = rise_at(v.uv);
  let texel = 1.0 / vec2f(textureDimensions(t_rise));
  // Differences to both sides, averaged over three rows to keep crests free of steps
  var outwards = 0.0;
  var round = 0.0;
  for (var i = -1; i <= 1; i++) {
    let share = 0.5 - 0.25 * f32(abs(i));
    let column = v.uv + vec2f(f32(i) * texel.x, 0.0);
    let row = v.uv + vec2f(0.0, f32(i) * texel.y);
    outwards += share * (rise_at(column + vec2f(0.0, texel.y)) - rise_at(column - vec2f(0.0, texel.y)));
    round += share * (rise_at(row + vec2f(texel.x, 0.0)) - rise_at(row - vec2f(texel.x, 0.0)));
  }
  outwards /= ring_radius(min(v.uv.y + texel.y, 1.0)) - ring_radius(v.uv.y - texel.y);
  round /= ring_radius(v.uv.y) * 4.0 * PI * texel.x;
  let away = normalize(p);
  let slope = outwards * away + round * vec2f(-away.y, away.x);
  let N = normalize(vec3f(-slope.x, 1.0, -slope.y));

  var sky = 0.0;     // share of it that no higher ground hides
  var around = 0.0;  // how much higher the ground is around here
  for (var i = 0; i < 8; i++) {
    let d = vec2f(cos(f32(i) * PI / 4.0 + 0.3), sin(f32(i) * PI / 4.0 + 0.3));
    var climb = 0.0;
    var s = 30.0;
    for (var k = 0; k < 3; k++) {
      let higher = rise_at(ring_uv(p + d * s)) - y;
      climb = max(climb, higher / s);
      if (k == 1) { around += higher / 8.0; }
      s *= 3.2;
    }
    sky += (1.0 - climb / sqrt(1.0 + climb * climb)) / 8.0;
  }
  return vec4f(N.xz * 0.5 + 0.5, saturate(0.5 + around / 40.0), sky);
}
