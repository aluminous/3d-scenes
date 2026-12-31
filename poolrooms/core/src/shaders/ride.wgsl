// The inside of a slide, for whoever slides down it: a tube of coloured plastic that daylight shines through here and there, with a
// film of water that runs down in it. Places on its wall are told by how far along it they are, in tiles, and by their angle: 0 to
// the right, and up from there.

struct Ring {
    // its middle, and how far along the slide it is
    at: vec4f,
    // to the right and up; and how far the water is swung up the side there, to the right
    right: vec4f,
    up: vec4f,
}
struct Tube {
    rings: array<Ring, TUBE_RINGS>,
    // its parts, the nearest four: where each begins, its colour, what of it lets light in, and how much of that is outside. If that
    // is less than 0: now more and now less.
    parts: array<vec4f, 4>,
    // the light that comes in at its two ends, and where these are
    first: vec4f,
    last: vec4f,
    // how far it has appeared, how far the water has run, and how wide it is, half of it
    more: vec4f,
}
@group(1) @binding(0) var<uniform> tube: Tube;

const PI = 3.14159265;
const TAU = 6.2831853;
// what is nearer is not drawn
const NEAR = 0.1;

struct Wall {
    @builtin(position) clip: vec4f,
    @location(0) at: vec3f,
    // how far along it is, and where from the middle of the tube: to the right and up
    @location(1) own: vec3f,
    @location(2) right: vec3f,
    @location(3) up: vec3f,
    @location(4) swung: f32,
}
@vertex
fn wall(@builtin(vertex_index) i: u32) -> Wall {
    let k = i % 6u;
    let quad = i / 6u;
    let x = quad % TUBE_SIDES + select(0u, 1u, k == 1u || k == 2u || k == 4u);
    let y = quad / TUBE_SIDES + select(0u, 1u, k == 2u || k == 4u || k == 5u);
    let ring = tube.rings[y];
    let a = TAU * f32(x) / f32(TUBE_SIDES);
    let own = vec2f(cos(a), sin(a)) * tube.more.z;
    var out: Wall;
    out.at = ring.at.xyz + ring.right.xyz * own.x + ring.up.xyz * own.y;
    out.own = vec3f(ring.at.w, own);
    out.right = ring.right.xyz;
    out.up = ring.up.xyz;
    out.swung = ring.right.w;
    out.clip = view.clip * vec4f(out.at, 1.0);
    // `view.clip` may begin farther away, where the maze does
    out.clip.z = NEAR;
    return out;
}

// How much of something `wide` around `x` is covered by bands that lie around every whole number and are `g` wide.
fn band(x: f32, wide: f32, g: f32) -> f32 {
    let w = max(wide, 1e-4);
    let a = x + g * 0.5 - w * 0.5;
    let b = a + w;
    return (floor(b) * g + min(fract(b), g) - floor(a) * g - min(fract(a), g)) / w;
}
fn part_of(s: f32) -> vec4f {
    var part = tube.parts[0];
    if (s >= tube.parts[1].x) { part = tube.parts[1]; }
    if (s >= tube.parts[2].x) { part = tube.parts[2]; }
    if (s >= tube.parts[3].x) { part = tube.parts[3]; }
    return part;
}
// How much daylight there is outside.
fn day(s: f32, part: vec4f) -> f32 {
    if (part.w >= 0.0) { return part.w; }
    let own = -part.w;
    return 0.05 + 1.25 * smoothstep(0.30, 0.75, noise(vec2f(s / 42.0, own)));
}
// How much of it comes through the wall. `wide`: how much of it one looks at, along the slide and around it, in tiles.
fn through(s: f32, a: f32, part: vec4f, wide: vec2f) -> f32 {
    let along = s - part.x;
    let around = a / TAU;
    let round_ = TAU * tube.more.z;
    if (part.z == 0.0) { return 1.0; }
    if (part.z == 1.0) { return band(along / 8.0 + 0.5, wide.x / 8.0, 0.16); }
    if (part.z == 2.0) { return band(along / 26.0 - around, wide.x / 26.0 + wide.y / round_, 0.15); }
    if (part.z == 3.0) {
        let row = floor(along / 4.0);
        let cell = vec2f(fract(along / 4.0) - 0.5, fract(around * 8.0 + 0.5 * (row - 2.0 * floor(row * 0.5))) - 0.5);
        let off = length(cell * vec2f(4.0, round_ / 8.0));
        let blur = max(max(wide.x, wide.y), 0.02);
        return mix(1.0 - smoothstep(0.85 - blur, 0.85 + blur, off), 0.17, smoothstep(1.0, 3.0, blur));
    }
    return band(around * 5.0 - 0.25, wide.y * 5.0 / round_, 0.14);
}
// What one sees of the wall without its shine: light that comes through it, and light that lies on it.
fn sends(s: f32, a: f32, wide: vec2f) -> vec3f {
    // beyond its ends there are rooms
    if (s > tube.last.w) { return tube.last.xyz * 0.9; }
    if (s < tube.first.w) { return tube.first.xyz * 0.9; }
    let part = part_of(s);
    let colour = tables.colours[u32(part.y)].xyz;
    let whole = part.z == 0.0;
    // plastic that lets light through is paler, but where all of it does
    let clear_ = select(mix(colour, vec3f(1.0), 0.45) * 1.7, colour * 0.75, whole);
    let light = day(s, part);
    // most of it comes from above
    let comes = clear_ * (light * through(s, a, part, wide) * (0.62 + 0.38 * sin(a)));
    // it goes to and fro in the tube until it lies on all of it
    let share = select(0.20, 0.8, whole);
    let ends = tube.first.xyz * exp(-max(s - tube.first.w, 0.0) / 7.0) + tube.last.xyz * exp(-max(tube.last.w - s, 0.0) / 9.0);
    let lies = clear_ * light * share + ends * 0.8;
    // a joint between two parts
    let joint = 1.0 - 0.55 * band(s / 16.0, wide.x / 16.0, 0.012);
    return (comes + colour * lies) * joint;
}

@fragment
fn plastic(in: Wall) -> @location(0) vec4f {
    let s = in.own.x;
    let p = in.own.yz;
    let wide = vec2f(fwidth(s), length(vec2f(fwidth(p.x), fwidth(p.y))) * 0.7);
    let a = atan2(p.y, p.x);
    let out_ = p / max(length(p), 1e-3);
    let right = normalize(in.right);
    let up = normalize(in.up);
    let on = normalize(cross(up, right));

    // the water: a stream along the bottom, or up the side where the slide bends, and thin threads beside it
    var off = a + 0.5 * PI - in.swung;
    off -= TAU * round(off / TAU);
    let run = vec2f(s * 0.22 - tube.more.y * 0.22, off * 2.2);
    let blur = saturate(1.4 - max(wide.x * 0.25, wide.y * 0.7));
    let e = 0.08;
    let q = vec2f(run.x + 1.7 * noise(run * vec2f(0.6, 1.3)), run.y);
    let h = noise(q * vec2f(1.0, 2.0)) + 0.5 * noise(q * vec2f(2.3, 5.1) + 7.0);
    let hs = noise((q + vec2f(e, 0.0)) * vec2f(1.0, 2.0)) + 0.5 * noise((q + vec2f(e, 0.0)) * vec2f(2.3, 5.1) + 7.0);
    let ha = noise((q + vec2f(0.0, e)) * vec2f(1.0, 2.0)) + 0.5 * noise((q + vec2f(0.0, e)) * vec2f(2.3, 5.1) + 7.0);
    let deep = 1.0 - smoothstep(0.42, 0.62, abs(off) + 0.22 * (h - 0.75));
    let slope = vec2f(hs - h, ha - h) / e * vec2f(0.06, 0.10) * blur;
    // plastic is never quite even
    let uneven = (vec2f(noise(vec2f(s * 0.35, a * 1.5)), noise(vec2f(s * 0.35 + 40.0, a * 1.5))) - 0.5) * 0.05;
    let lean = mix(uneven, slope, deep);

    let around = vec2f(-out_.y, out_.x);
    // everything from here on counts to the right, up and on
    let n = normalize(vec3f(-out_ + around * lean.y, lean.x));
    let look = normalize(in.at - view.eye.xyz);
    let v = vec3f(dot(look, right), dot(look, up), dot(look, on));
    let r = reflect(v, n);
    // where on the wall what it mirrors is
    let flat_ = max(dot(r.xy, r.xy), 1e-4);
    let far = clamp(-2.0 * dot(p, r.xy) / flat_, 0.0, 70.0);
    let to = p + r.xy * far;
    let share = 0.04 + 0.96 * pow(1.0 - saturate(dot(-v, n)), 5.0);
    let there = sends(s + r.z * far, atan2(to.y, to.x), wide + vec2f(0.4 + far * 0.03, 0.3));

    var own = sends(s, a, wide);
    // under the water it is darker, and where that is broken it is white
    let foam = deep * smoothstep(1.02, 1.25, h) * blur;
    own = mix(own * mix(vec3f(1.0), vec3f(0.62, 0.80, 0.84), deep), vec3f(0.55, 0.62, 0.62) * (own + bright(own)), foam * 0.6);
    var c = mix(own, there, share * mix(0.8, 1.0, deep));
    // damp air
    c = mix(c, vec3f(0.9, 1.0, 1.0) * bright(own), 1.0 - exp(-distance(in.at, view.eye.xyz) * 0.003));
    return finish(c, 1.0, in.clip.xy) * tube.more.x;
}
