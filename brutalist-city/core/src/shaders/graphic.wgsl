// Posters and shop signs in the graphic taste of the time: flat shapes, few colors. Walls and the things that stand about share
// them.

/// The printer's seven inks, picked by a number from 0 to 1.
fn ink(pick: f32) -> vec3f {
    switch i32(pick * 7.0) {
        case 0: { return vec3f(0.72, 0.16, 0.05); }     // vermilion
        case 1: { return vec3f(0.80, 0.47, 0.07); }     // ocher
        case 2: { return vec3f(0.05, 0.22, 0.24); }     // petrol
        case 3: { return vec3f(0.70, 0.66, 0.56); }     // cream
        case 4: { return vec3f(0.06, 0.07, 0.09); }     // black
        case 5: { return vec3f(0.16, 0.30, 0.13); }     // moss green
        default: { return vec3f(0.17, 0.30, 0.48); }    // blue
    }
}

/// The colors of one poster: the ground, and what is printed on it.
struct Inks {
    paper: vec3f,
    first: vec3f,
    second: vec3f,
}

/// Four discs inside each other, each a little lower than the one before.
fn poster_rings(from_middle: vec2f, blur: f32, inks: Inks) -> vec3f {
    var color = inks.paper;
    for (var i = 0; i < 4; i++) {
        let radius = 0.40 - 0.10 * f32(i);
        let away = length(from_middle - vec2f(0.0, -0.05 * f32(i))) - radius;
        color = mix(color, select(inks.paper, inks.first, i % 2 == 0), 1.0 - ease(-blur, blur, away));
    }
    return color;
}

/// Tiles, each with a quarter of a disc or a triangle.
fn poster_tiles(at: vec2f, seed: f32, inks: Inks) -> vec3f {
    if at.y <= 0.22 {
        return inks.paper;
    }
    let tile = floor(at * vec2f(4.0, 5.0));
    let q = at * vec2f(4.0, 5.0) - tile;
    let pick = rand2(tile + seed * 31.0);
    let quarter = length(select(1.0 - q, q, pick < 0.25)) < 1.0;
    let printed = select(q.x + q.y < 1.0, quarter, pick < 0.5);
    return select(mix(inks.paper, inks.second, step(0.7, pick)), inks.first, printed);
}

/// Slanted stripes behind a disc.
fn poster_stripes(at: vec2f, from_middle: vec2f, slant: f32, blur: f32, inks: Inks) -> vec3f {
    let stripe = ease(-blur, blur, sin((at.x + at.y * (slant - 0.5) * 2.0) * 34.0));
    let color = mix(inks.paper, inks.first, select(0.0, stripe, at.y > 0.25));
    return mix(color, inks.second, 1.0 - ease(-blur, blur, length(from_middle) - 0.20));
}

/// Six bars like towers, and a sun in the corner.
fn poster_towers(at: vec2f, seed: f32, blur: f32, inks: Inks) -> vec3f {
    var color = inks.paper;
    for (var i = 0; i < 6; i++) {
        let top = 0.28 + 0.5 * rand1(seed + f32(i) * 7.0);
        if abs(at.x - (0.12 + 0.13 * f32(i))) < 0.052 && at.y > 0.22 && at.y < top {
            color = mix(inks.first, inks.second, step(0.5, rand1(seed * 3.0 + f32(i))));
        }
    }
    return mix(color, inks.first, 1.0 - ease(-blur, blur, length(at - vec2f(0.70, 0.82)) - 0.09));
}

/// A square frame with a slanted bar across.
fn poster_frame(from_middle: vec2f, inks: Inks) -> vec3f {
    let r = abs(from_middle - vec2f(0.0, 0.03));
    let away = max(r.x, r.y);
    let bar = step(abs(from_middle.x + from_middle.y), 0.07) * step(away, 0.34);
    return mix(select(inks.paper, inks.first, away <= 0.34 && away > 0.24), inks.second, bar);
}

/// A poster by its number. `at` runs from 0 to 1 across and up, and `pixel` is how much of that a pixel covers.
fn poster(at: vec2f, seed: f32, pixel: f32) -> vec3f {
    let pick = rand1(seed * 3.1);
    let mood = rand1(seed * 5.7 + 1.0);
    let paper = mix(vec3f(0.74, 0.69, 0.58), ink(pick), step(0.55, mood));
    let inks = Inks(paper, ink(fract(pick + 0.33)), ink(fract(pick + 0.63)));
    let from_middle = (at - vec2f(0.5, 0.60)) * vec2f(1.0, 1.35);
    let blur = pixel * 1.5;

    let motif = i32(rand1(seed * 9.3 + 2.0) * 5.0);
    var color: vec3f;
    switch motif {
        case 0: { color = poster_rings(from_middle, blur, inks); }
        case 1: { color = poster_tiles(at, seed, inks); }
        case 2: { color = poster_stripes(at, from_middle, rand1(seed * 11.9 + 3.0), blur, inks); }
        case 3: { color = poster_towers(at, seed, blur, inks); }
        default: { color = poster_frame(from_middle, inks); }
    }

    // a few lines of small print at the foot
    if at.y > 0.05 && at.y < 0.17 {
        let row = at.y * 24.0;
        let end = 0.55 + 0.35 * rand1(floor(row) + seed);
        let print = step(fract(row), 0.55) * step(at.x, end) * step(0.10, at.x);
        let dark = motif == 4 || mood < 0.55;
        color = mix(color, select(vec3f(0.70, 0.66, 0.58), vec3f(0.07), dark), print * 0.85);
    }
    let to_edge = min(min(at.x, 1.0 - at.x), min(at.y, 1.0 - at.y));
    if to_edge < 0.035 {
        return vec3f(0.72, 0.70, 0.64); // the margin
    }
    return color;
}
