// The road: a lane each way, a cycle track on each side, and at the curb bays for parking, stops for the bus and a channel for
// the rain. It was laid in stretches, at different times and to different recipes, and has been dug up here and there since.

// Meters from the middle of the street, on both sides.
const LANE = 1.85;          // middle of a lane
const TRACK = 4.48;         // middle of the cycle track
const COURSE = 5.34;        // a flush course of pale stone begins, and the track ends
const BAYS = 5.50;          // parking bays, or a bus stop
const CHANNEL = 7.72;       // the channel, up to the curb at 8 m

/// Where on the road a point lies.
struct Road {
    at: vec2f,          // meters from the middle of the street, and along it
    x: f32,             // meters from the middle on either side
    side: f32,          // -1 on the left, 1 on the right
    left: f32,          // 1 on the left, 0 on the right
    town: bool,         // an ordinary street; others carry fewer marks
    to_crossing: f32,   // meters to the middle of the crossing for whoever drives on this side, below 0 once past it
    stop: bool,         // belongs to a bus stop
    along_stop: f32,    // and lies this many meters from the middle of it
    drift: vec4f,       // noise that changes slowly along the lanes
    stretch: Stretch,
    traffic: Traffic,
}

fn road_at(p: Place, f: Fields) -> Road {
    let at = p.uv;
    let left = select(0.0, 1.0, at.x < 0.0);
    let side = select(1.0, -1.0, at.x < 0.0);
    let x = abs(at.x);
    let town = p.seed > 126.0 && p.seed < 130.0;
    let to_crossing = select(99.0, wrap(at.y, 128.0) - 95.8, town) * side;
    // a stop is made of four pieces of 8 m, and the tone says which: from 198 to 201. Everything else on the road has 128
    let piece = floor(p.tone * 255.0 + 0.5);
    let stop = town && x > COURSE && piece > 197.0;
    let along_stop = (piece - 200.0) * 8.0 - side * (wrap(at.y, 8.0) - 4.0);
    let drift = looping_noise(vec2f(at.x / 2.0 + 30.0, at.y / 24.0), 128.0);
    let traffic = traffic_at(x, to_crossing, drift, f);
    return Road(at, x, side, left, town, to_crossing, stop, along_stop, drift, stretch_at(at.y, left), traffic);
}

fn road_fields(p: Place) -> Fields {
    let at = p.uv;
    let small = patchwork(at, 41.0, p.pixel);
    let middle = noise(at / 6.0 + (small.xy - 0.5) * 0.22 + 17.0);
    let wide = looping_noise(at / 24.0 + 5.0, 128.0);
    let places = shuffle(p.at, wide, middle, small, 8.0);
    return Fields(wide, middle, small, dirt_at(p, places, 0.2, 0.4), places);
}

/// One layer after the other, the way it came about.
fn asphalt(p: Place) -> Surface {
    let f = road_fields(p);
    let road = road_at(p, f);

    var s = plain_surface(tar_color(road, f));
    let stones = stones_in_tar(&s, p, road, f);
    seams(&s, p, road, f);

    // bitumen in the joint between two stretches, in most of the cracks, and around whatever was dug up
    var bitumen = joint_of_stretches(p, road, f);
    if p.pixel < 0.12 && road.x < 3.6 && road.stretch.age > 0.18 {
        bitumen = max(bitumen, road_cracks(&s, p, road, f));
    }
    let dug = dug_up(&s, p, road, f);
    bitumen = max(bitumen, dug.edge);
    let track = cycle_track(&s, p, road, stones, dug, f);
    lay_bitumen(&s, p, road, bitumen);

    var margin = Margin(0.0, 0.0, 0.0);
    if road.town && road.x > 5.33 {
        margin = lay_margin(&s, p, road, f);
        bitumen *= 1.0 - margin.much;
    }
    paint(&s, p, road, stones, bitumen, margin.yellow, f);
    if p.pixel < 0.2 && road.x < 5.2 {
        manhole(&s, p, road, f);
    }
    if p.pixel < 0.2 && road.town && road.x > 7.1 {
        grate(&s, p, road, f);
    }
    var silt = 0.0;
    if road.town {
        silt = lay_silt(&s, road, f);
        if p.pixel < 0.045 && road.x > 3.7 {
            fallen_leaf(&s, p, road, f);
        }
    }

    // rain stands in the wheel paths and along the curb, and there the snow is driven away first
    s.pores *= 1.0 - 0.10 * road.traffic.wheels * (0.5 + road.drift.z) - 0.22 * silt - 0.16 * margin.channel;
    if frame.snow > 0.01 {
        let driven = max(road.traffic.wheels, track * 0.6) * (0.7 + 0.5 * (f.dirt.dashes - 0.5)) * (0.5 + road.drift.z * 0.7);
        s.pores = mix(max(s.pores, 0.6), 0.15, frame.snow * driven);
    }
    s.kind = GROUND;
    return s;
}

// ---- the tar

/// A piece of road that was laid in one go, 96 m long or so.
struct Stretch {
    joint: f32,         // where the next one begins, in meters along the street
    halves: bool,       // the two sides were not done together
    age: f32,           // 0 to 1
    chippings: f32,     // 1 where light stones were rolled in, 0 where not
    sealed: bool,       // its cracks were filled with bitumen
    repaired: f32,      // 1 if that was done after the marks had been painted
}

fn stretch_at(y: f32, left: f32) -> Stretch {
    let i = floor(y / 96.0);
    let joint = (i + 0.2 + 0.6 * random(vec2f(wrap(i, 32.0), 211.0)).x) * 96.0;
    let n = wrap(select(i - 1.0, i, y > joint) + 32.0, 32.0);
    var h = random(vec2f(n * 3.0, 217.0));
    let halves = h.w > 0.45;
    if halves {
        h = random(vec2f(n * 3.0 + 1.0 + left, 223.0));
    }
    return Stretch(joint, halves, h.x, ease(0.45, 0.55, h.y), h.z < 0.66, step(0.5, h.z + 0.3));
}

/// Where the traffic goes, 0 to 1.
struct Traffic {
    wheels: f32,        // two paths in each lane, worn down to the stone
    oil: f32,           // the line of drips between them
    rubber: f32,        // where people brake for the crossing
}

fn traffic_at(x: f32, to_crossing: f32, drift: vec4f, f: Fields) -> Traffic {
    let from_lane = abs(x - LANE);
    let on_lane = ease(3.80, 3.50, x);
    let wheels = bump(from_lane - 0.74 + (drift.x - 0.5) * 0.30, 0.27) * on_lane;
    let oil = bump(from_lane + (drift.y - 0.5) * 0.25, 0.30) * on_lane;
    let brakes = ease(30.0, 7.0, to_crossing) * step(2.2, to_crossing);
    return Traffic(wheels, oil, brakes * wheels * (0.4 + 1.1 * f.dirt.dashes));
}

/// New tar is black, and it turns gray with the years.
fn tar_color(road: Road, f: Fields) -> vec3f {
    var color = mix(vec3f(0.054, 0.055, 0.060), vec3f(0.126, 0.123, 0.117), road.stretch.age);
    color *= (0.80 + 0.40 * f.middle.x) * (0.88 + 0.24 * f.small.x) * (0.90 + 0.20 * f.wide.x) * (0.86 + 0.28 * f.dirt.cloud);
    let worn = 0.16 + 0.16 * road.drift.z + 0.24 * (f.dirt.dashes - 0.5);
    let dripped = 0.10 + 0.42 * ease(0.35, 0.80, f.dirt.cloud * 0.6 + f.small.z * 0.4) * (0.35 + road.drift.w);
    color *= 1.0 + road.traffic.wheels * worn - road.traffic.oil * dripped;
    return color * (1.0 - 0.40 * road.traffic.rubber);
}

/// The stones in the tar, seen from close by.
struct Stones {
    light: f32,         // how bright the stone at this point is
    shown: f32,         // 0 from far away
}

fn stones_in_tar(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) -> Stones {
    let stretch = road.stretch;
    let shown = detail(0.055, p.pixel);
    if shown <= 0.01 {
        (*s).color = mix((*s).color, vec3f(0.20, 0.19, 0.175), 0.05 * stretch.chippings);
        return Stones(0.5, shown);
    }
    let grit = shuffled(tar, 1.2, p, f.shuffle);
    let large = ease(0.72, 0.95, grit.a);
    let gap = 1.0 - ease(0.12, 0.42, grit.a);
    (*s).color *= mix(1.0, 0.40 + 1.36 * grit.b, shown * (0.80 + 0.20 * stretch.age));
    let chipping = mix(vec3f(0.205, 0.200, 0.196), vec3f(0.330, 0.285, 0.240), fract(grit.b * 9.7)) * (0.45 + 1.05 * grit.b);
    (*s).color = mix((*s).color, chipping, large * stretch.chippings * shown * (0.30 + 0.45 * stretch.age));
    (*s).slope += (grit.xy - 0.5) * 1.15 * shown * (1.0 - 0.45 * road.traffic.wheels);
    (*s).pores *= 1.0 - 0.30 * shown * gap;
    return Stones(grit.b, shown);
}

/// The seams between two passes of the machine, in the middle of the road and at the edge of the lanes.
fn seams(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) {
    let middle = band(road.at.x - 0.10 + (road.drift.w - 0.5) * 0.10, 0.007, p.pixel) * select(0.45, 1.0, road.stretch.halves);
    let edge = band(road.x - 3.52 + (road.drift.y - 0.5) * 0.08, 0.007, p.pixel) * 0.7;
    (*s).color *= 1.0 - 0.60 * min(middle + edge, 1.0) * (0.4 + 0.6 * ease(0.3, 0.6, f.dirt.cloud));
}

// ---- damage and repairs

/// Bitumen across the lanes where one stretch meets the next.
fn joint_of_stretches(p: Place, road: Road, f: Fields) -> f32 {
    let away = abs(road.at.y - road.stretch.joint + (f.small.y - 0.5) * 0.10) + (f.small.w - 0.5) * 0.03;
    return (1.0 - ease(0.034, 0.042 + p.pixel, away)) * min(1.0, 0.08 / p.pixel) * ease(3.80, 3.50, road.x);
}

/// Nothing of a crack in the road shows further than this from the straight line that it wanders about.
const CRACK_REACH = 0.65;

/// A crack in a road is gentler than one in a wall. At most one to a cell, and it runs along y.
fn road_crack_at(at: vec2f, cell: vec2f, salt: f32, odds: f32) -> Crack {
    let i = floor(at / cell);
    let a = random(i + salt);
    if a.w > odds {
        return NO_CRACK;
    }
    let b = random(i + salt + vec2f(57.0, 23.0));
    let o = at - (i + 0.5 + (a.xy - 0.5) * vec2f(0.45, 0.2)) * cell;
    let reach = cell.y * (0.16 + 0.24 * b.x);
    var beside = o.x + o.y * (a.z - 0.5) * 0.24;
    if abs(o.y) >= reach || abs(beside) > CRACK_REACH {
        return NO_CRACK;
    }
    beside += (noise(vec2f(o.y / 2.7 + a.x * 97.0, b.y * 97.0)).x - 0.5) * 0.62;
    beside += (noise(vec2f(o.y / 0.62 + a.y * 97.0, b.z * 97.0)).y - 0.5) * 0.13;
    beside += (noise(vec2f(o.y / 0.11, b.w * 97.0)).z - 0.5) * 0.022;
    return Crack(abs(beside), 1.0 - square(o.y / reach));
}

/// Cracks along the lanes and across them. Returns the bitumen in them; the others stay open and dark.
fn road_cracks(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) -> f32 {
    var crack = road_crack_at(vec2f(road.at.y, road.at.x + 7.2), vec2f(12.0, 7.2), 67.0, 0.05 + 0.26 * road.stretch.age);
    let along = road_crack_at(road.at + vec2f(8.0, 0.0), vec2f(4.0, 16.0), 31.0, 0.05 + 0.20 * road.stretch.age);
    if along.away < crack.away {
        crack = along;
    }
    let open = crack.open * ease(3.6, 3.4, road.x);
    if road.stretch.sealed {
        let ribbon = 1.0 - ease(0.021 - p.pixel * 0.3, 0.026 + p.pixel, crack.away + (f.small.w - 0.5) * 0.016);
        return ribbon * ease(0.0, 0.12, open) * min(1.0, 0.05 / p.pixel);
    }
    let dark = line(crack.away, 0.0035 * open + 0.0005, p.pixel) * ease(0.0, 0.08, open);
    (*s).color *= 1.0 - 0.78 * dark;
    (*s).pores *= 1.0 - 0.6 * dark;
    // its edges crumble and are a little lighter
    (*s).color *= 1.0 + 0.14 * exp(-crack.away * crack.away / 0.0009) * open * detail(0.05, p.pixel);
    return 0.0;
}

/// Where the road was dug up and made good again, 0 to 1.
struct Patch {
    much: f32,
    edge: f32,          // the ribbon of bitumen around it
}

/// A trench across the road, or a square, every 24 m or so.
fn dug_up(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) -> Patch {
    let i = floor(road.at.y / 24.0);
    let a = random(vec2f(i * 2.0 + road.left, 231.0));
    if a.x >= 0.44 {
        return Patch(0.0, 0.0);
    }
    let b = random(vec2f(i * 2.0 + road.left, 239.0));
    var low = vec2f(0.35 + b.y * 1.3, 2.0 + a.y * 14.0);
    var high = low + vec2f(1.0 + b.z * 1.1, 1.4 + a.z * 3.6);
    if b.x < 0.5 {
        low = vec2f(select(1.9, -1.0, b.y < 0.5), 2.0 + a.y * 18.0);
        high = vec2f(COURSE, low.y + 0.55 + 0.45 * a.z);
    }
    let at = vec2f(road.x, road.at.y - i * 24.0);
    let to_edge = min(at - low, high - at);
    let inside = min(to_edge.x, to_edge.y) + (f.small.y - 0.5) * 0.02;
    let much = ease(-p.pixel * 0.6, p.pixel * 0.6, inside);
    (*s).color *= mix(1.0, mix(0.58, 1.26, a.w), much);
    return Patch(much, band(inside, 0.016, p.pixel) * 0.9);
}

/// Shiny and black, and it closes what it covers.
fn lay_bitumen(s: ptr<function, Surface>, p: Place, road: Road, much: f32) {
    (*s).color = mix((*s).color, vec3f(0.019, 0.019, 0.020), much * 0.90);
    (*s).slope *= 1.0 - 0.75 * much;
    // from far away it is no smoother than the rest
    let far = ease(0.006, 0.030, p.pixel);
    let bare = 0.88 - 0.14 * road.traffic.wheels - 0.06 * (1.0 - road.stretch.age);
    (*s).roughness = mix(bare, mix(0.46, 0.86, far), much);
    (*s).pores = mix((*s).pores, mix(1.0, 0.55, far), much * 0.7);
}

// ---- beside the lanes

/// Red chippings on the cycle track, with a worn line in the middle. Returns how much of a pixel lies on it.
fn cycle_track(s: ptr<function, Surface>, p: Place, road: Road, stones: Stones, dug: Patch, f: Fields) -> f32 {
    let clear = ease(-p.pixel, p.pixel, abs(road.to_crossing) - 2.2);
    let much = ease(3.64, 3.67, road.x) * (1.0 - ease(5.31, COURSE, road.x)) * clear;
    var color = mix(vec3f(0.190, 0.082, 0.060), vec3f(0.255, 0.124, 0.092), f.wide.y);
    color *= (0.80 + 0.32 * f.middle.x) * (0.66 + 0.64 * f.dirt.cloud) * mix(1.0, 0.50 + 1.12 * stones.light, stones.shown);
    let ridden = bump(road.x - TRACK + (road.drift.x - 0.5) * 0.4, 0.22);
    color *= 1.0 - 0.30 * ridden * (0.4 + road.drift.z) * 0.8;
    (*s).color = mix((*s).color, color, much * (0.96 - 0.62 * dug.much));
    return much;
}

/// What lies between the cycle track and the curb.
struct Margin {
    much: f32,          // how much of a pixel lies there
    channel: f32,       // and in the channel for the rain
    yellow: f32,        // paint of a bus stop
}

fn lay_margin(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) -> Margin {
    let much = ease(COURSE - p.pixel, COURSE + p.pixel, road.x);
    let bay = ease(BAYS - p.pixel, BAYS + p.pixel, road.x);
    let channel = ease(CHANNEL - p.pixel, CHANNEL + p.pixel, road.x);
    var yellow = 0.0;
    if road.stop {
        (*s).color *= 0.86;
        yellow = bus_stop_paint(p, road);
    } else if bay > 0.0 && channel < 1.0 {
        let color = setts(s, p, road, f);
        (*s).color = mix((*s).color, color, bay);
    }

    let pale = max(much * (1.0 - bay), channel);
    if pale > 0.0 {
        (*s).color = mix((*s).color, pale_stone(p, road, f), pale);
        (*s).roughness = mix((*s).roughness, 0.72, pale);
    }
    if channel > 0.0 {
        (*s).color *= mix(1.0, 0.62, channel * ease(CHANNEL, 8.0, road.x));
    }
    (*s).slope = mix((*s).slope, vec2f(road.side * 0.16 * (road.x - 7.80) / 0.12, 0.0), channel);
    return Margin(much, channel, yellow);
}

/// As long as the curb, 0.914 m: a flush course beside the track, and the channel.
fn pale_stone(p: Place, road: Road, f: Fields) -> vec3f {
    let long = 0.9142857;
    let pick = random(vec2f(floor(road.at.y / long), select(58.0 + road.left, 55.0, road.x < 6.0)));
    let along = fract(road.at.y / long);
    var color = mix(vec3f(0.300, 0.295, 0.285), vec3f(0.375, 0.350, 0.320), pick.x);
    color *= (0.66 + 0.62 * f.dirt.cloud) * (0.8 + 0.4 * f.small.x);
    return color * (1.0 - 0.6 * line(min(along, 1.0 - along) * long, 0.004, p.pixel));
}

/// Parking bays are laid in setts, with a paler course between one car and the next, and oil where the engines stand.
fn setts(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) -> vec3f {
    let size = vec2f(0.10, 0.15);
    let salt = select(0.0, 90.0, road.at.x < 0.0);
    var at = vec2f(road.x - BAYS, road.at.y);
    at.y += wrap(floor(at.x / size.x), 2.0) * 0.075;
    let i = floor(at / size);
    at -= i * size;
    let h = random(i + vec2f(salt, 11.0));
    let rough = fading_noise(road.at / 0.045, 0.045, p.pixel);
    let edge = min(at, size - at);
    let to_edge = min(edge.x, edge.y);
    let shown = detail(0.11, p.pixel);

    var color = mix(vec3f(0.142, 0.140, 0.138), vec3f(0.225, 0.205, 0.185), mix(0.45, h.x, shown));
    color *= (1.0 + (h.y - 0.5) * 0.36 * shown) * (0.86 + 0.28 * rough.x);
    // cars stand 6 m apart, which is 40 setts. The half is for cards that divide 80 by 40 and get a little less than 2
    let to_course = (fract(road.at.y / 6.0 + 0.5) - 0.5) * 6.0;
    let course = mix(band(to_course, 0.075, p.pixel), step(wrap(i.y + 0.5, 40.0), 1.0), shown);
    color = mix(color, vec3f(0.460, 0.445, 0.405) * (0.84 + 0.32 * h.y), course * 0.92);
    color *= (0.80 + 0.40 * f.middle.x) * (0.70 + 0.60 * f.dirt.cloud);
    let joint = (1.0 - ease(0.0035, 0.0075 + p.pixel * 0.8, to_edge)) * min(1.0, 0.020 / p.pixel);
    let filling = mix(vec3f(0.050, 0.046, 0.038), vec3f(0.052, 0.066, 0.026), ease(0.45, 0.7, f.middle.w));
    color = mix(color, filling, joint * 0.85);

    // a puddle of oil under the engine, and the marks of the two wheels
    let car = random(vec2f(floor(road.at.y / 6.0), salt + 3.0));
    let o = vec2f(road.x - 6.76, (fract(road.at.y / 6.0) - 0.5) * 6.0) - (car.xy - 0.5) * vec2f(0.5, 2.6);
    let puddle = exp(-dot(o, o) / (0.05 + 0.20 * car.z)) * step(0.30, car.w);
    let marks = 0.35 * bump(abs(road.x - 6.76) - 0.66, 0.12) * (0.4 + f.middle.y);
    let oil = min(puddle * ease(0.15, 0.70, f.dirt.cloud + (rough.y - 0.5) * 0.3) + marks, 1.0);
    color *= 1.0 - 0.55 * oil;

    let rounded = 1.0 - ease(0.003, 0.015 + p.pixel, to_edge);
    (*s).slope += (rough.xy - 0.5) * 0.10 + (h.zw - 0.5) * 0.10 * shown;
    (*s).slope -= off_nearest_edge(at, size, edge) * rounded * 0.55 * shown;
    (*s).pores *= 1.0 - 0.45 * joint;
    (*s).roughness = 0.68 + 0.12 * h.z - 0.18 * oil;
    return color;
}

/// Four pieces of 8 m, from 20 m before the pole to 12 m past it.
fn bus_stop_paint(p: Place, road: Road) -> f32 {
    let broken = band(road.x - 5.64, 0.05, p.pixel) * dash(road.at.y, 2.0, 1.25, p.pixel);
    let ends = band(road.along_stop + 19.86, 0.05, p.pixel) + band(road.along_stop - 11.86, 0.05, p.pixel);
    let across = step(5.59, road.x) * step(road.x, 7.52);
    let edge = band(road.x - 7.50, 0.085, p.pixel);
    return max(broken + ends * across + edge, bus_stop_letters(p, road));
}

// Places of the letters of BUS STOP in the texture `glyphs`, and one that is never looked up between the words.
const BUS_STOP = array<f32, 8>(1.0, 20.0, 18.0, 0.0, 18.0, 19.0, 14.0, 15.0);

/// They run along the road, for whoever comes that way.
fn bus_stop_letters(p: Place, road: Road) -> f32 {
    let x = (-0.1 - road.along_stop) / 0.96;
    let i = floor(x);
    if i < 0.0 || i > 7.0 || i == 3.0 {
        return 0.0;
    }
    let at = vec2f((x - i) * 1.10 - 0.05, (road.x - 5.92) / 1.18);
    if any(at < vec2f(0.02)) || any(at > vec2f(0.98)) {
        return 0.0;
    }
    let scale = road.side * vec2f(1.146, 0.847) * vec2f(1.0 / 37.0, -1.0);
    let place = vec2f((BUS_STOP[i32(i)] + at.x) / 37.0, 1.0 - at.y);
    return textureSampleGrad(glyphs, cut_out, place, p.uv_dx.yx * scale, p.uv_dy.yx * scale).r;
}

// ---- marks

/// How much of a pixel lies on a painted band of this half width, `away` from its middle to either side.
fn band(away: f32, half_width: f32, pixel: f32) -> f32 {
    return (1.0 - ease(half_width - pixel * 0.5, half_width + pixel * 0.5, abs(away))) * min(1.0, half_width * 2.0 / pixel);
}

/// The same for a dash this long, one of which comes every `period` meters.
fn dash(y: f32, period: f32, long: f32, pixel: f32) -> f32 {
    return ease(-pixel, pixel, long * 0.5 - abs(fract(y / period) - 0.5) * period);
}

fn white_marks(p: Place, road: Road) -> f32 {
    let from_crossing = abs(road.to_crossing);
    let middle = band(road.at.x, 0.055, p.pixel);
    var white = 0.0;
    if from_crossing < 20.0 {
        // near a crossing nobody may overtake. Then the line to stop at, and the bars of the crossing itself
        white = middle * ease(4.2, 4.3, from_crossing);
        let across = step(0.10, road.x) * step(road.x, 5.25);
        white = max(white, band(road.to_crossing - 2.95, 0.10, p.pixel) * dash(road.x + 0.2, 0.9, 0.55, p.pixel) * across);
        let bars = ease(-p.pixel, p.pixel, 0.275 - abs(fract(road.at.x / 1.1) - 0.5) * 1.1);
        white = max(white, bars * ease(-p.pixel, p.pixel, 1.8 - from_crossing) * step(road.x, 5.42));
    } else {
        white = middle * dash(road.at.y, 8.0, 4.0, p.pixel);
    }
    // between the lane and the cycle track
    let edge = band(road.x - 3.61, 0.055, p.pixel) * ease(-p.pixel, p.pixel, from_crossing - 2.2);
    if road.town {
        white = max(white, edge);
    } else {
        white = max(white, max(edge * step(road.x, 8.0), band(road.x - 5.42, 0.050, p.pixel)));
    }
    return max(white, bicycle_sign(p, road));
}

fn to_segment(at: vec2f, a: vec2f, b: vec2f) -> f32 {
    let along = b - a;
    let from_a = at - a;
    return length(from_a - along * saturate(dot(from_a, along) / dot(along, along)));
}

/// A bicycle drawn on the track, every 64 m.
fn bicycle_sign(p: Place, road: Road) -> f32 {
    let at = vec2f(wrap(road.at.y * road.side, 64.0) - 20.0, (road.x - TRACK) * road.side);
    if abs(at.x) >= 1.3 || abs(at.y) >= 0.6 || p.pixel >= 0.1 {
        return 0.0;
    }
    let rear = vec2f(-0.46, -0.18);
    let front = vec2f(0.46, -0.18);
    let saddle = vec2f(-0.18, 0.24);
    let head = vec2f(0.32, 0.22);
    let pedals = vec2f(-0.04, -0.16);
    var away = min(abs(length(at - rear) - 0.27), abs(length(at - front) - 0.27));
    away = min(away, min(to_segment(at, rear, saddle), to_segment(at, saddle, head)));
    away = min(away, min(to_segment(at, head, pedals), to_segment(at, pedals, rear)));
    away = min(away, to_segment(at, vec2f(0.34, 0.34), front));
    let seat = abs(at - vec2f(-0.18, 0.32)) - vec2f(0.10, 0.0);
    let bar = abs(at - vec2f(0.36, 0.36)) - vec2f(0.12, 0.0);
    away = min(away, min(max(seat.x, seat.y), max(bar.x, bar.y)));
    return 1.0 - ease(0.030, 0.030 + p.pixel, away);
}

/// White and yellow paint. It chips and wears, most of all under the wheels, and lets the stones through.
fn paint(s: ptr<function, Surface>, p: Place, road: Road, stones: Stones, bitumen: f32, yellow: f32, f: Fields) {
    let white = white_marks(p, road);
    if max(white, yellow) <= 0.0 {
        return;
    }
    let wheels = road.traffic.wheels;
    let dirt = f.dirt.cloud + (f.small.z - 0.5) * 0.24 + (f.dirt.crazing - 0.8) * 0.2;
    let chipped = dirt - 0.10 * wheels * (0.5 + road.drift.z);
    let through = ease(0.44, 0.66, 1.0 - stones.light) * (0.35 + 0.65 * ease(0.55, 0.35, f.dirt.cloud));
    var left = mix(1.0, ease(0.10, 0.44, chipped), 0.46) * (1.0 - 0.60 * stones.shown * through);
    left *= 1.0 - 0.92 * bitumen * road.stretch.repaired;

    var color = select(vec3f(0.630, 0.620, 0.570), vec3f(0.600, 0.370, 0.030), yellow > white);
    color *= (0.76 + 0.40 * f.dirt.cloud) * (1.0 - 0.30 * wheels) * (1.0 - 0.22 * road.traffic.rubber);
    let much = saturate(max(white, yellow)) * left;
    (*s).color = mix((*s).color, color, much * 0.95);
    (*s).roughness = mix((*s).roughness, 0.56, much);
    (*s).slope *= 1.0 - 0.55 * much;
    (*s).pores = mix((*s).pores, 1.0, much * 0.6);
}

// ---- iron, silt and leaves

/// Round covers with a cast grid, and square ones in two halves with a checkered pattern.
fn manhole(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) {
    let cell = vec2f(16.0, 24.0);
    let shifted = vec2f(road.at.x + 8.0, road.at.y);
    let i = floor(shifted / cell);
    let h = random(i * vec2f(3.0, 7.0) + 301.0);
    if h.x >= 0.72 {
        return;
    }
    let o = shifted - i * cell - vec2f(5.0 + 6.0 * h.y, 3.0 + 18.0 * h.z);
    if max(abs(o.x), abs(o.y)) > 0.65 + p.pixel {
        return;
    }
    let has_corners = h.w > 0.55;
    var away: f32;
    var relief: f32;
    if has_corners {
        away = max(abs(o.x) - 0.30, abs(o.y) - 0.45);
        let u = o / 0.075;
        let every_other = step(0.5, fract((floor(u.x) + floor(u.y)) * 0.5));
        relief = every_other * (1.0 - ease(0.16, 0.24, abs(abs(fract(u.x) - 0.5) - 0.25))) + 0.25;
    } else {
        away = length(o) - 0.33;
        let grid = abs(fract(mat2x2f(0.707, -0.707, 0.707, 0.707) * o / 0.062) - 0.5);
        relief = ease(0.10, 0.20, min(grid.x, grid.y));
    }
    let inside = 1.0 - ease(-p.pixel * 0.5, p.pixel * 0.5, away);
    let shown = detail(0.07, p.pixel);

    // the tar around it was filled in by hand
    let filled = 1.0 - ease(0.10, 0.16 + (f.dirt.cloud - 0.5) * 0.06, away);
    (*s).color = mix((*s).color, (*s).color * 0.62, filled * 0.8);
    let iron = vec3f(0.085, 0.076, 0.068) * (1.0 + 0.30 * road.traffic.wheels) * mix(0.92, 0.52 + 0.72 * relief, shown);
    (*s).color = mix((*s).color, iron * (0.8 + 0.4 * f.dirt.cloud), inside);
    (*s).color *= 1.0 - 0.78 * line(abs(away + 0.045), 0.006, p.pixel) * inside; // where the lid lies in its frame
    (*s).color *= 1.0 - 0.75 * line(abs(away), 0.010, p.pixel);
    if has_corners {
        (*s).color *= 1.0 - 0.75 * line(abs(o.y), 0.005, p.pixel) * inside;
    }
    (*s).slope = mix((*s).slope, vec2f((relief - 0.5) * 0.10 * shown), inside);
    (*s).pores *= 1.0 - 0.35 * inside * (1.0 - relief) * shown;
    (*s).roughness = mix((*s).roughness, 0.46, inside);
}

/// A drain in the channel, every 16 m.
fn grate(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) {
    let o = vec2f(road.x - 7.52, wrap(road.at.y, 16.0) - 5.0);
    let away = max(abs(o.x) - 0.21, abs(o.y) - 0.23);
    (*s).color *= 1.0 - 0.45 * exp(-dot(o, o) / 0.16) * ease(0.2, 0.7, f.dirt.cloud + 0.2);
    if away >= 0.05 {
        return;
    }
    let inside = 1.0 - ease(-p.pixel * 0.5, p.pixel * 0.5, away);
    let rim = ease(-0.035 - p.pixel, -0.035 + p.pixel, away);
    let rib = 1.0 - ease(0.010, 0.014 + p.pixel, abs(o.x));
    var iron = max(max(rim, ease(0.18, 0.26, abs(fract(o.y / 0.046) - 0.5))), rib);
    iron = mix(0.55, iron, detail(0.05, p.pixel) * 0.9 + 0.1);
    (*s).color = mix((*s).color, mix(vec3f(0.006), vec3f(0.080, 0.072, 0.065), iron), inside);
    (*s).color *= 1.0 - 0.7 * line(abs(away), 0.008, p.pixel);
    (*s).slope *= 1.0 - inside;
    (*s).pores = mix((*s).pores, mix(0.25, 1.0, iron), inside);
    (*s).roughness = mix((*s).roughness, 0.5, inside);
}

/// Silt gathers along the curb. Returns how much.
fn lay_silt(s: ptr<function, Surface>, road: Road, f: Fields) -> f32 {
    let near_curb = ease(7.25, 8.0, road.x + (f.small.x - 0.5) * 0.5 + (f.dirt.cloud - 0.5) * 0.3);
    let much = near_curb * (0.35 + 0.65 * ease(0.35, 0.65, f.middle.y));
    (*s).color = mix((*s).color, vec3f(0.125, 0.105, 0.078) * (0.6 + 0.8 * f.dirt.cloud), much * 0.55);
    return much;
}

/// Now and then a leaf, more of them near the curb.
fn fallen_leaf(s: ptr<function, Surface>, p: Place, road: Road, f: Fields) {
    let q = road.at / 0.27;
    let i = floor(q);
    let h = random(i + vec2f(17.0, 140.0));
    if h.x <= mix(0.985, 0.80, ease(6.8, 7.95, road.x) * (0.3 + f.wide.z)) {
        return;
    }
    let o = (q - i - 0.5) * 0.27 - (h.yz - 0.5) * 0.14;
    let turn = h.w * TAU;
    let at = vec2f(o.x * cos(turn) + o.y * sin(turn), o.y * cos(turn) - o.x * sin(turn));
    let radius = 0.018 + 0.016 * fract(h.x * 37.0);
    let away = length(at * vec2f(1.0, 1.55 + 0.5 * abs(at.x) / radius)) - radius;
    let shown = detail(0.05, p.pixel);
    let inside = (1.0 - ease(-p.pixel * 0.4, 0.002 + p.pixel * 0.4, away)) * shown;
    let brown = mix(vec3f(0.170, 0.075, 0.028), vec3f(0.210, 0.205, 0.050), step(0.5, fract(h.y * 7.0)));
    let color = mix(vec3f(0.300, 0.170, 0.035), brown, step(0.45, fract(h.w * 9.0)));
    let vein = 1.0 - 0.4 * line(abs(at.y), 0.0012, p.pixel);
    (*s).color *= 1.0 - 0.35 * (1.0 - ease(0.0, 0.012, away)) * shown; // its shadow
    (*s).color = mix((*s).color, color * (0.7 + 0.6 * fract(h.z * 13.0)) * vein, inside);
    (*s).slope = mix((*s).slope, at / radius * 0.35, inside);
    (*s).roughness = mix((*s).roughness, 0.7, inside);
}
