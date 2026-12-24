// The crowd, straight from the sketchbook, and the shade everybody throws on the ground.
@group(2) @binding(0) var crowd: texture_2d<f32>;
@group(2) @binding(1) var soft: sampler;
@group(2) @binding(2) var depth: texture_depth_2d;
@group(2) @binding(3) var haze: texture_2d<f32>;

struct Person {
  @builtin(position) at: vec4f,
  @location(0) uv: vec2f,
  /// Metres to this corner, and how far up the figure it is.
  @location(1) w: f32,
  @location(2) up: f32,
  /// Metres to the person, height above the eye, height in reference pixels, chance.
  @location(3) @interpolate(flat) who: vec4f,
}
fn person(vertex: u32, g: u32, shade: bool) -> Person {
  // the distance tells `shade` and `figure` to leave out what would be torn towards a corner behind the eye
  let nobody = Person(NOWHERE, vec2f(0.0), -1e9, 0.0, vec4f(0.0));
  let i = first_row(g) + (vertex >> 2u) * 2u;
  let b = table[i + 1u];
  if b.w == 0u {
    return nobody;
  }
  let a = bitcast<vec4f>(table[i]);
  // figure, speed, and two chances
  let marks = bytes(b.x);
  let speed = f32(marks.y) / 100.0;
  let luck = f32(marks.z) / 255.0;
  var r = a.xyz + tile_of(g, frame.eye);
  let tall = mix(1.62, 1.95, f32(marks.w) / 255.0) * 1.12;
  let px = tall / (length(r) * frame.fine);
  if px < select(2.2, 9.0, shade) {
    return nobody;
  }
  let walks = speed > 0.01;
  let stride = frame.time * 5.0 + luck * 30.0;
  if walks {
    // to and fro, as far as there is room
    let room = bitcast<vec2f>(b.yz);
    let far = 2.0 * room.x;
    let there = fract(frame.time * speed / (2.0 * far) + luck);
    r += vec3f(sin(a.w), room.y, cos(a.w)) * (abs(there * 2.0 - 1.0) * far - far * 0.5);
  }
  let middle = frame.view * vec4f(r + vec3f(0.0, tall * 0.5, 0.0), 1.0);
  if !shade && middle.w > NEAR {
    // half of them has to be in the picture, or six pixels: what is left of anyone else beyond the border would be no more than a blot
    let at = place_on_page(middle);
    let reach = max(vec2f(0.15, 0.5) * px - 6.0, vec2f(0.0)) * frame.px;
    if outside(at - reach, at + reach) {
      return nobody;
    }
  }
  let ahead = normalize(vec3f(r.x, 0.0, r.z));
  let side = vec3f(-ahead.z, 0.0, ahead.x);
  let c = card(vertex);
  let high = tall * 256.0 / 236.0;
  let bob = select(0.0, abs(sin(stride)) * 0.035, walks);
  var p = r + side * (c.x - 0.5) * high * 0.5 + vec3f(0.0, c.y * high - tall * 0.03 + bob, 0.0);
  if shade {
    var l = -frame.sun.xz / frame.sun.y;
    l *= min(1.0, 2.2 / length(l));
    let n = normalize(l);
    p = r + vec3f(l.x, 0.0, l.y) * (c.y * high - tall * 0.05) + vec3f(n.y, 0.0, -n.x) * (c.x - 0.5) * high * 0.42 + vec3f(0.0, 0.04, 0.0);
  }
  let q = frame.view * vec4f(p, 1.0);
  if q.w < NEAR {
    return nobody;
  }
  // the last four are drawn larger, for the foreground
  let k = f32(marks.x);
  let large = marks.x > 7u;
  let mid_step = select(0.0, 1.0, walks && sin(stride) >= 0.0);
  let x = select(c.x, 1.0 - c.x, fract(luck * 17.0) > 0.5 && !large);
  let uv = select(vec2f((k + mix(0.5, x, 0.97)) / 8.0, (mid_step + 1.0 - c.y) * 0.25), vec2f((k - 8.0 + x) / 4.0, (2.0 - c.y) * 0.5), large);
  return Person(to_picture(vec4f(q.xyz / q.w, 1.0)), uv, q.w, c.y, vec4f(middle.w, r.y, px, luck));
}
@vertex
fn crowd_shade(@builtin(vertex_index) vertex: u32, @location(0) g: u32) -> Person {
  return person(vertex, g, true);
}
@vertex
fn crowd_itself(@builtin(vertex_index) vertex: u32, @location(0) g: u32) -> Person {
  return person(vertex, g, false);
}

@fragment
fn shade(v: Person) -> @location(0) vec4f {
  let c = textureSample(crowd, soft, v.uv);
  let d = metres(textureLoad(depth, vec2i(v.at.xy), 0));
  if c.g < 0.4 || abs(v.w - d) > 0.5 + d * 0.02 {
    return vec4f(0.0);
  }
  let q = v.at.xy / frame.px;
  let strokes = n2(vec2f((q.x * 0.3 + q.y) / 1.7, (q.x - q.y * 0.3) / 44.0), 4); // a few quick slanting ones
  let now = ramp(0.0, 0.05, frame.drawn - 0.4 - turn_of(v.who.x) * 0.35 - v.who.w * 0.3);
  let a = (0.2 + 0.4 * ramp(0.25, 0.8, strokes)) * ramp(9.0, 22.0, v.who.z) * pow(air(v.who.x, frame.eye.y + v.who.y), 0.8) * now * (1.0 - 0.4 * v.up);
  return vec4f(a, 0.0, 0.0, a);
}
/// Red is ink, green is paper kept free of what was drawn before.
@fragment
fn figure(v: Person) -> @location(0) vec4f {
  let c = textureSample(crowd, soft, v.uv);
  let w = v.who.x;
  let px = v.who.z;
  let rim = max(0.06, 1.0 - 40.0 / px);
  let halo = ramp(rim - 0.05, rim + 0.07, c.b) * ramp(0.02, 0.12, v.up);
  if max(halo, c.g) < 0.05 || v.w < 0.0 {
    discard;
    return vec4f(0.0); // or it goes on for nothing
  }
  let d = metres(textureLoad(depth, vec2i(v.at.xy), 0));
  if w > d * 1.006 + 0.6 {
    discard;
    return vec4f(0.0); // or it goes on for nothing
  }
  let mist = textureLoad(haze, vec2i(v.at.xy / frame.size * frame.haze_size), 0).r;
  let part = min(w / max(d, 1.0), 1.0);
  let left = air(w, frame.eye.y + v.who.y);
  let now = ramp(0.0, 0.05, frame.drawn - 0.3 - turn_of(w) * 0.35 - v.who.w * 0.3) * ramp(2.2, 4.5, px);
  let ink = mix(c.r, c.g * 0.86, 1.0 - ramp(5.0, 24.0, px)) * pow(left, 0.7) * (1.0 - mist * part * part * 0.9) * now;
  let seen = now * pow(left, 0.5);
  let big = ramp(9.0, 20.0, px);
  return vec4f(ink, c.g * seen * big, 0.0, max(ink, max(c.g * big, halo * 0.86) * seen));
}
