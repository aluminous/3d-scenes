// Water of a fountain: it jumps up a little in the middle of the bowl, runs over the rim in strands, and splashes into the pool
// below. Drawn like rain, over the finished picture.

struct Water {
    @builtin(position) pixel: vec4f,
    @location(0) at: vec2f,     // across a strand or a drop, -1 to 1; along a drop
    @location(1) flow: vec3f,   // strands: which one, how far down, when it left the rim; -1 in front for drops
    @location(2) @interpolate(flat, either) light: vec4f,   // then how much of a pixel it covers
}

// The bowl, see pool() in garden.rs: its radius and height, and the height of the pool, from the foot of its stem.
const RIM = 0.63;
const BOWL = 1.83;
const POOL = 0.33;
const G = 9.81;

const STRANDS = 90u;
const PIECES = 5u;
const JET = 130u;           // drops that jump up in the bowl; the others splash, see `FOUNTAIN_CORNERS` in petals.rs

/// Something on its way through the air.
struct Flight {
    p: vec3f,
    v: vec3f,
}

fn thrown(start: vec3f, v: vec3f, time: f32) -> Flight {
    return Flight(start + v * time - vec3f(0.0, 0.5 * G * time * time, 0.0), v - vec3f(0.0, G * time, 0.0));
}

/// A point of the water that runs over the rim.
fn strand(turn: f32, out: f32, time: f32) -> Flight {
    let way = vec3f(cos(turn), 0.0, sin(turn));
    return thrown(way * RIM + vec3f(0.0, BOWL, 0.0), way * out, time);
}

@vertex
fn fountain_water(@location(5) foot: vec4f, @location(6) about: vec4f, @builtin(vertex_index) vertex: u32) -> Water {
    let k = vertex % 6u;
    let corner = vec2f(f32(k == 1u || k == 2u || k == 4u), f32(k == 2u || k == 4u || k == 5u));
    let time_down = sqrt(2.0 * (BOWL - POOL) / G);
    let piece = vertex / 6u;
    let drops = piece >= STRANDS * PIECES;
    let i = f32(select(piece / PIECES, piece - STRANDS * PIECES, drops));
    let own = rand22(vec2f(i + select(0.0, 300.0, drops), about.y * 53.0));

    var flight: Flight;
    var size: vec2f;        // half as wide, and half as long for a drop
    var flow = vec3f(-1.0);
    if !drops {
        let down = (f32(piece % PIECES) + corner.y) / f32(PIECES);
        let time = down * time_down;
        flight = strand((i + 0.8 * own.x) / f32(STRANDS) * TAU, 0.18 + 0.24 * own.y, time);
        size = vec2f(mix(0.032, 0.016, down), 0.0);
        flow = vec3f(i * 7.31 + own.x * 40.0, down, frame.time - time);
    } else {
        // each flies again and again, never twice the same way
        let jet = i < f32(JET);
        let up = select(0.7 + 1.1 * own.x, 1.6 + 1.6 * own.x, jet);
        let lasts = 2.0 * up / G;
        let flies = frame.time / lasts + own.y;
        let fresh = rand22(vec2f(floor(flies) * 1.7 + i, i * 0.37 + 11.0));
        let way = fresh.x * TAU;
        if jet {
            let start = vec3f(cos(way), 0.0, sin(way)) * 0.03 + vec3f(0.0, BOWL, 0.0);
            flight = thrown(start, vec3f(cos(way), 0.0, sin(way)) * fresh.y * 0.55 + vec3f(0.0, up, 0.0), fract(flies) * lasts);
        } else {
            let start = strand(way, 0.18 + 0.24 * fresh.y, time_down).p;
            let aside = vec3f(cos(way), 0.0, sin(way)) * (fresh.y * 1.1 - 0.35);
            flight = thrown(start, aside + vec3f(0.0, up, 0.0), fract(flies) * lasts);
        }
        let wide = select(0.005, 0.008, jet) * (0.7 + 0.6 * fresh.y);
        size = vec2f(wide, wide + length(flight.v) * 0.008);
    }

    var p = foot.xyz + flight.p;
    let away = length(p);
    // at the rim a strand runs level, and it would show its edge if it came towards the camera
    let along = normalize(flight.v - vec3f(0.0, select(1.5, 0.0, drops), 0.0));
    let across = normalize(cross(along, p));
    let pixel = away * 2.0 / (frame.zoom * frame.size.y);
    let wide = max(size.x, pixel * 0.7);
    var covers = size.x / wide * ease(FOUNTAIN_SEEN, FOUNTAIN_SEEN - 30.0, away) * saturate(about.w);
    let at = corner * 2.0 - 1.0;
    p += across * at.x * wide;
    if drops {
        let long = max(size.y, pixel * 0.7);
        covers *= size.y / long;
        p += along * at.y * long;
    }

    // light from behind shines through it
    let middle = foot.xyz + vec3f(0.0, 1.2, 0.0);
    let to_light = saturate(dot(p / away, frame.light));
    let sun = frame.light_color * quick_light(middle) * (0.10 + 0.9 * pow(to_light, 6.0)) / PI;
    let light = sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * 0.55 + sun + vec3f(1.0, 0.75, 0.5) * 0.03 * frame.lamp;
    let clip = view_of(p);
    return Water(select(vec4f(2.0, 2.0, 0.5, 1.0), clip, covers > 0.01 && away > 0.3), at, flow, vec4f(light, covers));
}

fn view_of(p: vec3f) -> vec4f {
    let clip = frame.steady_view * vec4f(p, 1.0);
    return vec4f(clip.x, -clip.y, 0.5 * clip.w, clip.w);
}

@fragment
fn paint_water(in: Water) -> @location(0) vec4f {
    // in.pixel.w is 1 / distance
    if 1.0 / in.pixel.w > seen_at(in.pixel.xy / frame.size) {
        discard;
    }
    var a = 1.0 - in.at.x * in.at.x;
    if in.flow.x < 0.0 {
        a *= 1.0 - in.at.y * in.at.y;
    } else {
        // the farther it falls the more it breaks up
        let clear = noise(vec2f(in.flow.x, in.flow.z * 9.0)).x * 0.6 + noise(vec2f(in.flow.x + 0.5, in.flow.z * 23.0)).y * 0.4;
        a *= ease(0.30, 0.65, clear + 0.35 * (0.7 - in.flow.y)) * 0.75;
    }
    a *= in.light.a;
    return vec4f(in.light.rgb * a, a * 0.55);
}
