//! Raised lines: the expressway, and the railway with its stations.

use super::{bridge, Bridge, BridgePlan};
use crate::prelude::*;

/// How a raised line stands on its columns.
struct Stand {
    /// distance between the columns, and their radius
    gap: f64,
    r: f64,
    /// size of a column: along the line, across it, and across it in the water
    thick: f64,
    wide: f64,
    wide_wet: f64,
    /// length of the beam on the columns, and how far below the line it begins and ends
    beam: f64,
    from: f64,
    to: f64,
    /// foot of a column in the water: length, width and top
    foot: P3,
}
const ROAD: Stand = Stand {
    gap: 36.0,
    r: 2.7,
    thick: 3.0,
    wide: 5.0,
    wide_wet: 9.0,
    beam: 20.0,
    from: 2.7,
    to: 4.0,
    foot: [8.0, 16.0, -3.0],
};
const TRACK: Stand = Stand {
    gap: 27.0,
    r: 1.8,
    thick: 2.0,
    wide: 3.0,
    wide_wet: 6.0,
    beam: 9.0,
    from: 2.1,
    to: 3.2,
    foot: [6.0, 11.0, -3.4],
};

/// Where the columns that belong to one spot of a line stand.
struct Footing {
    /// how far along the line from that spot
    shift: f64,
    /// how far beside its middle
    beside: Vec<f64>,
}
/// Finds room for columns: close to their own place along the line, but never on a road, and clear of the lines people
/// walk along if that is possible. Failing that, two columns to the sides carry a longer beam.
fn footing(city: &City, path: &Path, d: f64, stand: &Stand) -> Option<Footing> {
    step!("footing", None);
    const NEAR: [f64; 11] = [0.0, 3.0, -3.0, 6.0, -6.0, 9.0, -9.0, 12.0, -12.0, 15.0, -15.0];
    const SIDES: [f64; 5] = [0.0, 4.0, -4.0, 8.0, -8.0];
    let (road, way) = (city.on_streets(), city.on_walks());
    let (r, top) = (stand.r, path.at(d)[1] - stand.to);
    let free = |shift: f64, beside: f64, room: f64, clear: bool| {
        let (p, t) = (path.at(d + shift), path.dir(d + shift));
        let n = or1(hypot(t[0], t[2]));
        let (x, z) = (p[0] - t[2] / n * beside, p[2] + t[0] / n * beside);
        !road.hit(x, z, r + room, top) && !(clear && way.hit(x, z, r + 0.4, top))
    };
    for clear in [true, false] {
        for shift in NEAR {
            if shift.abs() < stand.gap * 0.45 && free(shift, 0.0, 0.5, clear) {
                return Some(Footing { shift, beside: vec![0.0] });
            }
        }
    }
    for clear in [true, false] {
        for shift in SIDES {
            for l in every(r + 3.0, 21.0, 1.5) {
                if free(shift, l, 0.4, clear) && free(shift, -l, 0.4, clear) {
                    return Some(Footing { shift, beside: vec![-l, l] });
                }
            }
        }
    }
    for shift in SIDES {
        for l in every(3.0, 14.0, 1.5) {
            for l in [l, -l] {
                if free(shift, l, 0.3, false) {
                    return Some(Footing { shift, beside: vec![l] });
                }
            }
        }
    }
    None
}
/// Columns and the beam they carry.
fn bent(city: &mut City, cx: &Ctx, path: &Path, d: f64, at: &Footing, stand: &Stand, wet: bool) {
    step!("bent");
    let stone = concrete();
    let (p, t) = (path.at(d + at.shift), path.dir(d + at.shift));
    let f = Axes::new([p[0], p[2]], [t[0], t[2]]);
    let wide = match at.beside.len() {
        _ if wet => stand.wide_wet,
        1 => stand.wide,
        _ => stand.wide.min(3.0),
    };
    for l in &at.beside {
        let q = f.at(0.0, *l);
        let foot = if wet { -9.0 } else { cx.ground(q[0], q[1]) };
        city.b.cuboid(q, f.u, stand.thick, wide, foot, p[1] - stand.to, &stone);
    }
    let far = at.beside.iter().fold(0.0, |m: f64, l| m.max(l.abs()));
    let beam = if far > 0.0 { stand.beam.max(2.0 * far + 4.4) } else { stand.beam };
    let below = p[1] - stand.to - if stand.beam > 10.0 { 0.2 } else { 0.1 };
    city.b.cuboid(f.o, f.u, stand.thick + 0.4, beam, below, p[1] - stand.from, &stone);
}
/// Puts columns under a line, d metres along it, wherever they fit.
fn carry(city: &mut City, cx: &Ctx, path: &Path, d: f64, stand: &Stand) {
    let (p, t) = (path.at(d), path.dir(d));
    if !cx.over_water(p[0], p[2], 3.0) {
        if let Some(at) = footing(city, path, d, stand) {
            bent(city, cx, path, d, &at, stand, false);
        }
        return;
    }
    bent(city, cx, path, d, &Footing { shift: 0.0, beside: vec![0.0] }, stand, true);
    let [long, wide, top] = stand.foot;
    city.b.prism(&rect_poly([p[0], p[2]], [t[0], t[2]], long, wide), -9.0, top, &concrete());
}
/// Cross-section of a low wall along a line, `side` metres beside its middle.
fn parapet(side: f64, half: f64, h: f64) -> [P2; 4] {
    [[side - half, 0.0], [side + half, 0.0], [side + half, h], [side - half, h]]
}

/// The expressway on its columns. `skip` tells where something else carries it: point and distance along it.
pub fn expressway(city: &mut City, cx: &Ctx, path: &Line, skip: &dyn Fn(P3, f64) -> bool) {
    step!("expressway");
    let stone = concrete();
    let deck = [[-13.0, -1.6], [-6.0, -2.8], [6.0, -2.8], [13.0, -1.6], [13.0, 0.0], [-13.0, 0.0]];
    city.b.chunked(path, &deck, &stone, 40);
    let road = mat(layer::ASPHALT, tint::ASPHALT).seed(12.0).kind(kind::HIGHWAY).tone(228.0);
    city.b.chunk_ribbon(path, 25.0, 0.06, &road);
    for (side, half, h) in [(-12.7, 0.25, 1.3), (12.7, 0.25, 1.3), (0.0, 0.3, 1.1)] {
        city.b.chunked(path, &parapet(side, half, h), &stone, 40);
    }
    for (i, d) in every(20.0, path.len, ROAD.gap).enumerate() {
        let (p, t) = (path.at(d), path.dir(d));
        if hypot(p[0], p[2]) > 3600.0 {
            continue;
        }
        city.b.at(p[0], p[2]);
        if !skip(p, d) {
            carry(city, cx, path, d, &ROAD);
        }
        if i % 2 == 0 && cx.ground(p[0], p[2]) < p[1] {
            road_lamps(&mut city.b, p, [t[0], t[2]]);
        }
    }
    let path = Path::new(path.p.iter().map(|p| [p[0], p[1] + 0.1, p[2]]).collect());
    let n = round(path.len * 0.034);
    city.highways.push(Highway { path, lanes: 3, w: 6.6, n });
}
/// Lamps on both sides of the expressway that reach out over its lanes.
fn road_lamps(b: &mut Builder, p: P3, u: P2) {
    let (f, steel) = (Axes::new([p[0], p[2]], u), white_steel());
    for s in [-1.0, 1.0] {
        let post = |h: f64| f.up(0.0, 12.6 * s, p[1] + h);
        b.beam(post(0.0), post(9.0), 0.28, &steel);
        b.beam(post(9.0), f.up(0.0, 9.4 * s, p[1] + 9.6), 0.3, &steel.flag(flag::HEAD));
    }
}

/// The railway on its columns.
pub fn railway(city: &mut City, cx: &Ctx, path: &Line, skip: &dyn Fn(f64) -> bool) {
    step!("railway");
    let stone = concrete();
    let deck = [[-5.6, -1.2], [-3.0, -2.2], [3.0, -2.2], [5.6, -1.2], [5.6, 0.0], [-5.6, 0.0]];
    city.b.chunked(path, &deck, &stone, 40);
    let ballast = mat(layer::GRAVEL, [150.0, 140.0, 128.0]).seed(5.0).kind(kind::RAIL).tone(226.0);
    city.b.chunk_ribbon(path, 10.4, 0.06, &ballast);
    for side in [-5.4, 5.4] {
        city.b.chunked(path, &parapet(side, 0.2, 1.1), &stone, 40);
    }
    for d in every(0.0, path.len - 12.0, TRACK.gap) {
        let (p, t) = (path.at(d), path.dir(d));
        city.b.at(p[0], p[2]);
        if !skip(d) {
            carry(city, cx, path, d, &TRACK);
        }
        if cx.hway.dist(p[0], p[2]) > 22.0 {
            gantry(&mut city.b, p, [t[0], t[2]]);
        }
    }
}
/// Two masts and a bar between them, for the wires.
fn gantry(b: &mut Builder, p: P3, u: P2) {
    let (f, dark) = (Axes::new([p[0], p[2]], u), metal([120.0, 126.0, 132.0], 228.0));
    for side in [-5.2, 5.2] {
        b.beam(f.up(0.0, side, p[1]), f.up(0.0, side, p[1] + 7.4), 0.26, &dark);
    }
    b.beam(f.up(0.0, 5.2, p[1] + 7.2), f.up(0.0, -5.2, p[1] + 7.2), 0.3, &dark);
}

/// Distances along the railway of up to n good places for stations: straight, clear of water and of the expressway,
/// and far from each other. `clear` rules out others: point and distance along the line.
pub fn pick_stations(cx: &Ctx, path: &Line, n: usize, clear: &dyn Fn(P3, f64) -> bool) -> Vec<f64> {
    step!("pickStations", Vec::new());
    let mut spots = Vec::new();
    for d in every(0.0, path.len, 40.0) {
        let (a, b, p) = (path.dir(d - 60.0), path.dir(d + 60.0), path.at(d));
        let bend = 1.0 - (a[0] * b[0] + a[2] * b[2]);
        if !cx.over_water(p[0], p[2], 90.0) && cx.hway.dist(p[0], p[2]) > 110.0 && clear(p, d) {
            spots.push((bend, d));
        }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut chosen: Vec<f64> = Vec::new();
    for (_, d) in spots {
        let far = |e: &f64| (d - e).abs().min(path.len - (d - e).abs()) > 600.0;
        if chosen.len() < n && chosen.iter().all(far) {
            chosen.push(d);
        }
    }
    chosen
}
/// A station: a glazed vault over the track and two platforms, with its middle d metres along the line; usually 170 m
/// long in 22 bays.
pub fn station(city: &mut City, cx: &Ctx, path: &Line, d: f64, len: f64, n: usize) {
    step!("station");
    let (stone, paving, road) = (concrete(), city.mats.walk, city.on_streets());
    let bay = len / n as f64;
    for i in 0..n {
        let s = d - len / 2.0 + i as f64 * len / n as f64;
        let (p, t) = (path.at(s), path.dir(s));
        let b = city.b.at(p[0], p[2]);
        vault(b, &arc(p, t), &arc(path.at(s + bay), path.dir(s + bay)), i % 2 == 0);
        for side in [-1.0, 1.0] {
            let platform = [p[0] - t[2] * side * 8.4, p[2] + t[0] * side * 8.4];
            b.cuboid_top(platform, [t[0], t[2]], bay + 0.6, 6.0, p[1] - 1.0, p[1] + 1.1, &stone, &paving);
            // the posts stand on the ground, but not on a road
            let post = [platform[0] - t[2] * side * 2.8, platform[1] + t[0] * side * 2.8];
            let blocked = road.hit(post[0], post[1], 0.8, p[1] - 2.0);
            let foot = if blocked { p[1] - 1.0 } else { cx.ground(post[0], post[1]) };
            b.beam(up(post, foot), up(post, p[1] + 3.6), 0.8, &stone);
        }
    }
}
/// The outline of a station's roof across the track.
fn arc(p: P3, t: P3) -> [P3; 11] {
    std::array::from_fn(|k| {
        let a = PI * k as f64 / 10.0;
        [p[0] - t[2] * cos(a) * 11.5, p[1] + 3.4 + sin(a) * 8.4, p[2] + t[0] * cos(a) * 11.5]
    })
}
/// One bay of the roof, with a rib across it if `ribbed`.
fn vault(b: &mut Builder, from: &[P3; 11], to: &[P3; 11], ribbed: bool) {
    let glass = plain([176.0, 206.0, 220.0]).kind(kind::GLASSPANE).tone(244.0).seed(1.0);
    let steel = metal([232.0, 236.0, 238.0], 252.0);
    for (p, q) in from.windows(2).zip(to.windows(2)) {
        b.quad([p[0], q[0], q[1], p[1]], &glass);
        if ribbed {
            b.beam(p[0], p[1], 0.5, &steel);
        }
    }
    for (k, t) in [(5, 0.6), (2, 0.3), (8, 0.3)] {
        b.beam(from[k], to[k], t, &steel);
    }
}

/// The bridges of the river city, its expressway, and its railway with the stations.
pub fn infrastructure(city: &mut City, cx: &Ctx) {
    step!("infrastructure");
    let Some(grid) = &cx.river else { return };
    expressway(city, cx, &grid.road, &|_, _| false);
    railway(city, cx, &grid.track, &|_| false);
    let clear = |p: P3, _| !grid.crossings.iter().any(|c| (c.z - p[2]).abs() < 20.0);
    city.stations = pick_stations(cx, &grid.track, 4, &clear);
    for d in city.stations.clone() {
        station(city, cx, &grid.track, d, 170.0, 22);
    }
    let far = |p: &P3| hypot(p[0], p[2] - 200.0);
    let stations = city.stations.iter().map(|d| grid.track.at(*d));
    if let Some([x, _, z]) = stations.min_by(|a, b| far(a).total_cmp(&far(b))) {
        city.view("station", "Rail station", [x, 14.0, z], 0.8, 0.42, 260.0);
    }
    for c in &grid.crossings {
        if c.kind == Bridge::Suspension {
            let [x, _, z] = c.deck.at(c.deck.len / 2.0);
            city.view("bridge", "Suspension bridge", [x, 14.0, z], 0.5, 0.3, 330.0);
        }
        let deck = c.deck.clone();
        bridge(city, cx, &BridgePlan { kind: c.kind, deck, a: c.a, b: c.b, w: 13.5, s: 1.0, posts: 60, piers: 4 });
    }
    city.view("river", "Along the river", [grid.river.f(80.0, 0.0), 0.0, 80.0], 0.15, 0.24, 620.0);
}
