// People. A figure is put together from parts, and each is painted by where a point lies on the figure at rest, so that a button
// stays a button whatever the arm is doing. The files skin, tops, legwear and belongings hold the parts, and cloth the colors
// and patterns.

// The parts of a figure, `what.y` of a corner. `what.w` is the style of the part, and `what.z` says how far fingers bend, or on
// clothes how far past the shoulder a place is.
const SKIN = 0u;
const HAIR = 1u;
const TOP = 2u;
const LEGS = 3u;
const SHOES = 4u;
const BAG = 5u;
const EXTRA = 6u;
const WORN_BELOW = 7u;
const HARD_THING = 8u;

struct Folk {
    @builtin(position) pixel: vec4f,
    @location(0) ray: vec3f,            // from the camera to this point
    @location(1) model: vec3f,          // where it lies on the figure at rest
    @location(2) normal: vec4f,         // and how open to the sky the place is
    @location(3) uv: vec3f,             // and meters past the seam of the sleeve
    @location(4) now: vec3f,            // on the screen in this frame, still to be divided by z
    @location(5) before: vec3f,         // and in the one before
    @location(6) @interpolate(flat, either) what: vec3u,    // part, style, tag
    @location(7) @interpolate(flat, either) light: vec3f,   // light indoors from sky (-1 outdoors) and lamps, share shown
    @location(8) @interpolate(flat, either) about: vec4f,   // seed, size, own clock, how far the head is turned
}

/// Random values from 0 to 1 that make somebody who they are. Most decide on more than what they are named after.
struct Person {
    skin: f32,
    hair: f32,
    top: f32,
    pattern: f32,
    legs: f32,
}

/// Where a pixel lies on a figure. All places are those on the figure at rest, which holds its arms a little away from the body.
struct Spot {
    ray: vec3f,             // from the camera to this point
    model: vec3f,           // meters: x to its left, y up from the ground, z ahead
    aside: f32,             // meters to either side of the middle
    in_front: bool,
    uv: vec2f,
    pixel: f32,             // meters that a pixel covers
    style: u32,             // how the part is cut; every part has its own list
    tag: u32,               // something else that is special about it
    seed: f32,              // 0 to 1, by person
    clock: f32,             // goes by for this person only
    look: f32,              // how far the head is turned
    on_sleeve: bool,
    past_shoulder: f32,     // meters past the seam of the sleeve
    down_sleeve: f32,       // meters from the shoulder down the arm
    cloth: vec2f,           // meters across the cloth and up, or down the sleeve
    small: vec4f,           // soft noise in patches of 3 cm
    large: vec4f,           // and of 14 cm
}

/// Soft noise that is different on everybody.
fn own_noise(at: vec2f, p: Spot) -> vec4f {
    return noise(at + p.seed * 173.0);
}

/// How much of a detail of this size to show on somebody: it is gone before it can shimmer.
fn fine(size: f32, pixel: f32) -> f32 {
    return saturate(1.5 - 2.2 * pixel / size);
}

/// How much of a pixel lies inside of a shape. `away`: meters from its edge, below 0 inside.
fn inside(away: f32, pixel: f32) -> f32 {
    return 1.0 - ease(-pixel * 0.6, pixel * 0.6, away);
}

/// A soft hump around 0.
fn bump(x: f32, width: f32) -> f32 {
    let u = x / width;
    return exp(-u * u);
}

fn person_with(seed: f32) -> Person {
    let key = seed * 97.0;
    return Person(rand1(key + 1.0), rand1(key + 2.0), rand1(key + 3.0), rand1(key + 4.0), rand1(key + 5.0));
}

@vertex
fn folk_vertex(c: Corner) -> Folk {
    let moment = moment_now(c);
    let at = place_folk(c, moment);
    var old = at.position;
    if dot(c.place.xyz, c.place.xyz) < 2000.0 { // farther away limbs move by less than a pixel
        let earlier = Moment(moment.stride - c.moved.w, moment.clock - frame.dt * pace_of_clock(c));
        old = place_folk(c, earlier).position;
    }
    var out: Folk;
    out.pixel = view * vec4f(at.position, 1.0);
    out.ray = at.position;
    out.model = c.position;
    out.normal = vec4f(at.normal, c.normal.w);
    out.uv = vec3f(c.uv_size.xy, f32(c.what.z) / 2550.0 - 0.05);
    out.now = (frame.steady_view * vec4f(at.position, 1.0)).xyw;
    out.before = (frame.last_view * vec4f(old + frame.camera_step - c.moved.xyz, 1.0)).xyw;
    out.what = vec3u(c.what.y, c.what.w, u32(c.uv_size.z + 0.5));
    out.light = c.light.xyz;
    out.about = vec4f(c.shape.y, c.shape.x, moment.clock, c.extra.w);
    return out;
}

/// `right` and `up` lead to the next pixel sideways and up, in meters.
fn spot_at(in: Folk, right: vec3f, up: vec3f) -> Spot {
    let model = in.model;
    var p: Spot;
    p.ray = in.ray;
    p.model = model;
    p.aside = abs(model.x);
    p.in_front = model.z >= 0.0;
    p.uv = in.uv.xy;
    p.pixel = max(length(right), length(up)) / in.about.y;
    p.style = in.what.y;
    p.tag = in.what.z;
    p.seed = in.about.x;
    p.clock = in.about.z;
    p.look = in.about.w;
    p.on_sleeve = in.uv.z > 0.0;
    p.past_shoulder = in.uv.z;
    p.down_sleeve = (p.aside - 0.168) * 0.588 - (model.y - 1.402) * 0.809;
    if p.on_sleeve {
        p.cloth = vec2f(model.z + (model.x - sign(model.x) * 0.33) * 0.8, p.down_sleeve);
    } else {
        p.cloth = vec2f(atan2(model.x, model.z + 0.02) * 0.155, model.y);
    }
    p.small = own_noise(vec2f(model.x * 31.0 + model.z * 23.0, model.y * 27.0), p);
    p.large = own_noise(vec2f(model.x - model.z, model.y) * 7.0, p);
    return p;
}

/// Turns the normal by how much the height of folds and seams changes to the next pixel sideways and up.
fn tilted(n: vec3f, right: vec3f, up: vec3f, rise: vec2f) -> vec3f {
    let across = cross(up, n);
    let along = cross(n, right);
    let area = dot(right, across);
    let most = 0.8 * max(length(right), length(up));
    let slope = clamp(rise, vec2f(-most), vec2f(most));
    return normalize(abs(area) * n - sign(area) * (slope.x * across + slope.y * along) + n * 1e-9);
}

@fragment
fn folk_paint(in: Folk) -> MovingPaint {
    let right = dpdx(in.ray);
    let up = dpdy(in.ray);
    let p = spot_at(in, right, up);
    let who = person_with(p.seed);
    var s = Surface(vec3f(0.4), vec3f(0.0), normalize(in.normal.xyz), 0.85, PLAIN, 1.0);
    var height = 0.0; // of folds, seams and threads, in meters
    switch in.what.x {
        case SKIN: { skin(&s, p, who); }
        case HAIR: { height = hair(&s, p, who); }
        case TOP: { height = top(&s, p, who); }
        case LEGS: { height = legwear(&s, p, who); }
        case SHOES: { height = shoes(&s, p, who); }
        case BAG: { height = bag(&s, p, who); }
        case EXTRA: { height = extra(&s, p, who); }
        case WORN_BELOW: { height = worn_below(&s, p, who); }
        default: { hard_thing(&s, p, who); }
    }
    s.normal = tilted(s.normal, right, up, vec2f(dpdx(height), dpdy(height)));
    if dissolved(in.pixel.xy, in.light.z) { // not earlier: how the height changes can only be told with all pixels nearby
        discard;
    }
    // at rest it is dark below the arms, and whenever one swings that would show as a black spot
    let armpit = length(vec3f(p.aside - 0.150, (p.model.y - 1.335) * 0.8, p.model.z * 0.8));
    let open = mix(in.normal.w, max(in.normal.w, 0.70), ease(0.17, 0.05, armpit));
    s.pores *= mix(0.6, 1.0, open);
    light_indoors(&s, in.light.x, in.light.y);
    return paint(s, open, in.now, in.before);
}
