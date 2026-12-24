// The last pass: what a camera and its film make of the light. Drops on the lens, bloom, ghosts and the star round the
// sun, exposure, night vision, tone curve and grain. This one draws the right way up
#include common
@group(1) @binding(0) var t: texture_2d<f32>;
@group(1) @binding(1) var t_bloom: texture_2d<f32>;
@group(1) @binding(2) var<storage, read> brightness: f32;  // from the meter

struct Developed {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,                        // y up
  @location(1) @interpolate(flat) sunlit: f32,   // how much of the sun's disc shows between the leaves
}
@vertex fn vs_develop(@builtin(vertex_index) i: u32) -> Developed {
  let p = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
  return Developed(vec4f(p, 1.0, 1.0), p * 0.5 + 0.5, sunlit());
}
fn sunlit() -> f32 {
  if (F.sun_px.z <= 0.001) { return 0.0; }
  const GREY = vec3f(0.3333);
  let full = dot(F.sun_full, GREY);
  var sum = 0.0;
  for (var i = 0; i < 12; i++) {
    let a = f32(i) * 2.4;
    let o = vec2f(cos(a), sin(a)) * 0.0062 * sqrt(f32(i) / 11.0);
    let c = textureSampleLevel(t, s_lin, F.sun_px.xy + o / vec2f(F.aspect, 1.0), 0.0).rgb;
    sum += smoothstep(0.03, 0.4, dot(c, GREY) / full) / 12.0;
  }
  return sum;
}

fn lens(uv: vec2f) -> vec3f { return textureSampleLevel(t, s_lin, uv, 0.0).rgb; }
fn glow(uv: vec2f) -> vec3f { return textureSampleLevel(t_bloom, s_lin, uv, 0.0).rgb; }

// Water on the front of the lens, far out of focus: xy bends the picture, z softens it. Beads land, sit and shrink...
fn beads(uv: vec2f) -> vec3f {
  var o = vec3f(0.0);
  for (var k = 0; k < 2; k++) {
    let fk = f32(k);
    let s = select(15.0, 7.0, k == 0);
    let q = vec2f(uv.x * F.aspect, uv.y) * s + fk * 4.7;
    let i = floor(q);
    let r = hash12(i + 9.7);
    let c = F.time * (0.05 + 0.06 * r) + hash12(i + fk * 31.0) * 7.0;
    let n = wrap(floor(c), 97.0);
    if (hash12(i + n * 1.3 + 2.0) > F.drops * 0.22) { continue; }
    let a = fract(c);
    let f = (fract(q) - 0.5 - (vec2f(hash12(i + n * 0.7), hash12(i + n * 0.7 + 3.3)) - 0.5) * 0.4) * vec2f(1.0, 0.88);
    let R = (0.16 + 0.19 * r) * ramp(1.0, 0.45, a) * smoothstep(0.0, 0.015, a) + 1e-4;
    let m = ramp(R, 0.0, length(f));
    o += vec3f(-f / s * m * 0.9, smoothstep(0.0, 0.35, m));
  }
  return o;
}
// ...and now and then one is heavy enough to run down, leaving a trail
fn runs(uv: vec2f) -> vec3f {
  let x = uv.x * F.aspect;
  let i = floor(x * 4.5);
  let r = hash12(vec2f(i, 3.0));
  let c = F.time * (0.07 + 0.06 * r) + r * 9.0;
  if (hash12(vec2f(i, wrap(floor(c), 97.0))) >= F.drops * 0.3) { return vec3f(0.0); }
  let a = fract(c);
  let dy = uv.y - (1.12 - 1.35 * (a + 0.02 * sin(a * 44.0)));
  let f = vec2f(x - (i + 0.5 + 0.22 * sin(uv.y * 7.0 + r * 20.0) + 0.05 * sin(uv.y * 23.0)) / 4.5, dy);
  let m = ramp(0.017, 0.004, length(f * vec2f(1.0, 0.72)));
  let trail = step(0.0, dy) * ramp(0.45, 0.0, dy) * ramp(0.0075 * (1.0 - dy * 1.3), 0.0015, abs(f.x));
  return vec3f(-f * m * 2.4, m) + vec3f(-f.x * trail * 2.0, 0.0, trail * 0.55);
}
// A small aperture turns the sun into a star: light bends round the blades, two rays for each of seven
fn sunstar(uv: vec2f, sunlit: f32) -> vec3f {
  let p = (uv - F.sun_px.xy) * vec2f(F.aspect, 1.0);
  let r = length(p);
  let q = (atan2(p.y, p.x) + 0.22) * 2.2282;
  let i = floor(q + 0.5);
  let off = abs(q - i) * r * 0.449;
  let reach = (0.042 + 0.050 * hash12(vec2f(wrap(i, 14.0), 3.7))) * sqrt(sunlit);
  let width = 0.0010 + 0.0016 * exp(-r * 30.0);
  let ray = width * width / (width * width + off * off) * exp(-r / reach) * exp(-off * 90.0);
  let halo = 0.09 * exp(-r * r * 900.0) + 0.010 * exp(-r * 7.0);
  return F.sun_c * sunlit * (0.62 * ray * vec3f(1.0, 0.93, 0.82) + halo);
}
// Reflections inside the lens: bright things show again on the other side of the middle, faint and coloured
fn ghosts(uv: vec2f) -> vec3f {
  let g = 0.5 - uv;
  let least = F.sun_k * 1.2;
  let c = max(glow(g * 0.55 + 0.5) - least, vec3f(0.0)) * vec3f(0.5, 0.8, 1.0)
    + max(glow(g * 1.5 + 0.5) - least, vec3f(0.0)) * vec3f(1.0, 0.6, 0.4);
  return min(c, vec3f(F.sun_k * 30.0)) * 0.006 * ramp(0.75, 0.1, length(uv - 0.5));
}
// The picture with its colours a little apart towards the corners, and its edges a little sharper, more so if it was
// filled in from a scene with fewer pixels
fn sharp(uv: vec2f, off: vec2f) -> vec3f {
  let c = vec3f(lens(uv - off).r, lens(uv).g, lens(uv + off).b);
  let x = vec2f(F.px.x, 0.0);
  let y = vec2f(0.0, F.px.y);
  let edge = c * 4.0 - lens(uv + x) - lens(uv - x) - lens(uv + y) - lens(uv - y);
  return max(c + clamp(edge * 0.16 / F.sharp, -c * 0.35, c * 0.35), vec3f(0.0));
}
// Tone curve: AgX, with a little more contrast and colour
fn agx(color: vec3f) -> vec3f {
  const INTO = mat3x3f(
    0.842479062253094, 0.0423282422610123, 0.0423756549057051,
    0.0784335999999992, 0.878468636469772, 0.0784336,
    0.0792237451477643, 0.0791661274605434, 0.879142973793104);
  const BACK = mat3x3f(
    1.19687900512017, -0.0528968517574562, -0.0529716355144438,
    -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
    -0.0990297440797205, -0.0989611768448433, 1.15107367264116);
  let v = (clamp(log2(max(INTO * color, vec3f(1e-10))), vec3f(-12.47393), vec3f(4.026069)) + 12.47393) / 16.5;
  let a = v * v;
  let b = a * a;
  let curve = 15.5 * b * a - 40.14 * b * v + 31.96 * b - 6.868 * a * v + 0.4298 * a + 0.1191 * v - 0.00232;
  let grey = dot(curve, vec3f(0.2126, 0.7152, 0.0722));
  let c = pow(max(curve, vec3f(0.0)), vec3f(1.36));
  return saturate(BACK * (grey + (c - grey) * mix(1.34, 1.0, F.night_eye)));
}
// Between the values a screen is given and the light it makes of them
fn light_of(c: vec3f) -> vec3f { return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)); }
fn code_of(c: vec3f) -> vec3f {
  return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

@fragment fn fs_develop(v: Developed) -> @location(0) vec4f {
  var uv = v.uv;
  var water = 0.0;
  if (F.drops > 0.01) {
    let w = beads(uv) + runs(uv);
    uv += w.xy;
    water = min(w.z, 1.0);
  }
  let off = uv - 0.5;
  let r2 = dot(off, off);
  var c = sharp(uv, off * r2 * 0.006);
  let bloom = glow(uv);
  c = mix(c, bloom * 0.25, water * 0.85);
  c = mix(c, bloom, 0.04) + ghosts(uv);
  if (v.sunlit > 0.004) { c += sunstar(uv, v.sunlit) * F.sun_px.z; }

  c *= F.key / brightness * exp2(F.ev);
  let l = dot(c, vec3f(0.15, 0.6, 0.25)); // in the dark the eye sees blue best, and hardly any colour
  c = mix(c, l * vec3f(0.62, 0.86, 1.32), F.night_eye * (0.34 * ramp(0.26, 0.0, l) + 0.30 * ramp(0.75, 0.2, l)));
  c *= 1.0 - 0.55 * smoothstep(0.12, 0.62, r2 * 1.15); // corners get less light
#ifdef HDR
  // This screen can be brighter than white. Where there is more than twice the light of a white page, the curve gets to
  // see less than all of it, which keeps its shape and colour, and the screen adds the rest: up to four times white for
  // the sun, its glitter on the water and lamps. Lightning dazzles nobody and stays as bright as on any other screen.
  let room = 3.0 * (1.0 - smoothstep(0.0, 0.1, F.flash));
  let above = 1.0 + room * smoothstep(1.0, 6.0, log2(max(dot(c, vec3f(0.3333)), 1e-6)));
  c = agx(c * 1.5 / above);
#else
  c = agx(c * 1.5);
#endif
  let at = vec2f(v.pos.x, F.res.y - v.pos.y);
  c += (hash12(at + fract(F.time) * 517.0) - 0.5) * F.grain * (1.0 - c.g * 0.6);
  c = max(c, vec3f(0.0)) * F.black;
#ifdef HDR
  c = code_of(light_of(c) * above);
#endif
#ifdef SRGB
  c = light_of(c); // the target will undo this
#endif
  return vec4f(c, 1.0);
}
