//! No sheet's camera ever comes so close to a wall that the page would cut into it, however far somebody leans. Birds and craft fly in the open
//! too.
mod walls;
use unfinished_city_core::{
    city::{Rail, Site},
    flocks::Round,
    grove::Table,
    math::*,
    plan::*,
    sheets::*,
    stage::LEAN,
    traffic::*,
};
use walls::*;

/// Metres that have to stay free around the eye: the corners of the page are drawn from up to 1.3 m away.
const FREE: f64 = 1.5;

/// How many seconds of a sheet to look at. It can be asked to stay: the first then goes on until it rests before a tower; all that fly
/// join one long flight, and the last is followed once through the whole canyon.
fn end(sheet: usize) -> f64 {
    if sheet == 0 || sheet == SHEETS.len() - 1 {
        330.0
    } else {
        SHEETS[sheet].stay + 40.0
    }
}
/// How far from its camera the eye of a sheet can be.
fn leans(sheet: usize, c: &Camera) -> Vec<V3> {
    let across = [-c.yaw.cos(), 0.0, c.yaw.sin()];
    let [side, up] = [0, 1].map(|x| LEAN[x] * room(sheet, c.p[2])[x]);
    let lean = |(x, y): (i32, i32)| mad([0.0, y as f64 / 2.0 * up, 0.0], across, x as f64 / 8.0 * side);
    (-8..=8).flat_map(|x| (-2..=2).map(move |y| (x, y))).map(lean).collect()
}
/// The room that trains take up: a wall on both sides of every track, and a roof.
fn trains(rails: &[Rail]) -> Vec<[V3; 4]> {
    let mut found = vec![];
    for rail in rails {
        for w in rail.path.windows(2) {
            let side = norm([w[1][2] - w[0][2], 0.0, w[0][0] - w[1][0]]);
            for track in [-rail.gauge, rail.gauge] {
                let edges = [[-2.9, 0.6], [-2.9, 6.2], [2.9, 6.2], [2.9, 0.6]]
                    .map(|[x, y]| [w[0], w[1]].map(|p| add(mad(p, side, track + x), [0.0, y, 0.0])));
                found.extend(edges.windows(2).map(|e| [e[0][0], e[0][1], e[1][1], e[1][0]]));
            }
        }
    }
    found
}

#[test]
fn there_is_room_to_lean() {
    let site = Site::new(7);
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r)).and(trains(&site.rails).into_iter());
    let tour = Tour::new(site);
    for (i, sheet) in SHEETS.iter().enumerate() {
        let (mut t, mut before, mut tightest) = (0.0, None, (f64::INFINITY, 0.0));
        while t < end(i) {
            let c = tour.pose(i, t);
            // a step of at most FREE, so that nothing thin is missed, but no longer than a second
            if before.is_none_or(|p| dist(p, c.p) > FREE * 0.7) || t % 1.0 == 0.0 {
                before = Some(c.p);
                let faces = walls.around(c.p, hypot(LEAN) + FREE);
                for lean in leans(i, &c) {
                    let free = nearest(&faces, lean);
                    if free < tightest.0 {
                        tightest = (free, t);
                    }
                }
            }
            t += 1.0 / 16.0;
        }
        println!("{}: at least {:.1} m, after {:.0} s", sheet.name, tightest.0.min(hypot(LEAN)), tightest.1);
        assert!(tightest.0 > FREE, "{}: {:.2} m from a wall after {:.1} s", sheet.name, tightest.0, tightest.1);
    }
}

#[test]
fn flocks_have_room_to_fly() {
    let site = Site::new(7);
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r));
    for (sheet, round) in SHEETS.iter().zip(Round::all()) {
        let free = |i: usize| nearest(&walls.around(round.at(i as f64 / 128.0 * TAU), round.wide), [0.0; 3]).min(round.wide);
        let tightest = (0..128).map(free).fold(f64::INFINITY, f64::min);
        println!("{}: a flock {:.0} m wide has at least {tightest:.0} m to every side", sheet.name, round.wide);
        assert!(tightest > round.wide * 0.6, "{}: {tightest:.1} m", sheet.name);
    }
}

/// A craft somewhere on its lane, and the box around its hull.
struct Craft {
    lane: usize,
    p: V3,
    turn: [f64; 4],
    hull: [V3; 2],
}
impl Craft {
    /// How far any part of it is from its middle at most.
    fn reach(&self) -> f64 {
        let [lo, hi] = self.hull;
        hypot([0, 1, 2].map(|x| hi[x].max(-lo[x])))
    }
    /// The way there from its middle, if that is no farther than its hull and so much more.
    fn way(&self, q: V3, more: f64) -> Option<V3> {
        let d = [apart(q[0], self.p[0]), q[1] - self.p[1], apart(q[2], self.p[2])];
        (hypot(d) < self.reach() + more).then_some(d)
    }
    /// Metres from its hull to what lies that way.
    fn gap(&self, [x, y, z]: V3) -> f64 {
        let [cy, sy, sp, cp] = self.turn;
        let ahead = x * sy + z * cy;
        let at = [x * cy - z * sy, y * cp + ahead * sp, ahead * cp - y * sp];
        hypot([0, 1, 2].map(|x| (self.hull[0][x] - at[x]).max(at[x] - self.hull[1][x]).max(0.0)))
    }
    /// Ways from its middle to points all over its hull.
    fn points(&self) -> impl Iterator<Item = V3> + '_ {
        let [cy, sy, sp, cp] = self.turn;
        let [lo, hi] = self.hull;
        (0..63).map(move |i| {
            let [x, y, z] = [
                lerp(lo[0], hi[0], (i % 3) as f64 / 2.0),
                lerp(lo[1], hi[1], (i / 3 % 3) as f64 / 2.0),
                lerp(lo[2], hi[2], (i / 9) as f64 / 6.0),
            ];
            let ahead = y * sp + z * cp;
            [x * cy + ahead * sy, y * cp - z * sp, ahead * cy - x * sy]
        })
    }
}

#[test]
fn craft_have_room_to_fly() {
    let mut site = Site::new(7);
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r)).and(trains(&site.rails).into_iter());
    let (traffic, tour) = (site.traffic(), Tour::new(site));
    let here = Camera { p: [0.0; 3], yaw: 0.0, pitch: 0.0, fov: 1.0 };
    let (mut now, models) = (Moment::default(), models());
    let mut flown: Vec<Craft> = vec![];
    // the name of each kind, how long it takes at most to go around once, and how often to look
    for (kind, name, round, step) in [(2, "skiffs", 170.0, 0.2), (3, "freighters", 170.0, 0.6), (4, "airships", 860.0, 3.0)] {
        let ends = |end: fn(f32, f32) -> f32| [0, 1, 2].map(|x| models[kind].corners.iter().map(|c| c.p[x]).reduce(end).unwrap() as f64);
        let hull = [ends(f32::min), ends(f32::max)];
        let [wide, high] = [0, 1].map(|x| hull[1][x].max(-hull[0][x]));
        let [back, front] = hull.map(|end| end[2]);
        let mut tightest = (f64::INFINITY, [0.0; 3]);
        for t in 0..(round / step) as usize {
            traffic.at(t as f64 * step, &here, &mut now);
            for (place, lane) in now.places[kind].iter().zip(traffic.lanes(kind)) {
                let (p, turn, scale) = (place.p.map(|x| x as f64), place.turn.map(|x| x as f64), place.scale as f64);
                let [cy, sy, sp, cp] = turn;
                // heights are stretched until the craft is round
                let tall = |q: V3| [q[0], q[1] * wide / high, q[2]];
                let faces: Vec<_> = walls.around(p, (front - back) * scale).iter().map(|f| f.map(tall)).collect();
                let looks = ((front - back) / wide).ceil();
                for i in 0..=looks as usize {
                    let along = lerp(back, front, i as f64 / looks) * scale;
                    let free = nearest(&faces, tall([sy * cp * along, -sp * along, cy * cp * along])) - wide * scale;
                    if free < tightest.0 {
                        tightest = (free, p.map(f64::round));
                    }
                }
                flown.push(Craft { lane, p, turn, hull: hull.map(|end| mul(end, scale)) });
            }
        }
        println!("{name}: at least {:.1} m free, at {:?}", tightest.0, tightest.1);
        assert!(tightest.0 > 0.5, "{name}: {:.2} m from a wall or train at {:?}", tightest.0, tightest.1);
    }

    // they stay away from the reader, too, however far somebody leans
    for (i, sheet) in SHEETS.iter().enumerate() {
        let mut tightest = (f64::INFINITY, 0.0);
        for t in (0..end(i) as usize * 4).map(|t| t as f64 / 4.0) {
            let c = tour.pose(i, t);
            for (craft, way) in flown.iter().filter_map(|craft| Some((craft, craft.way(c.p, hypot(LEAN) + 10.0)?))) {
                let gap = leans(i, &c).into_iter().map(|lean| craft.gap(add(way, lean))).fold(f64::INFINITY, f64::min);
                if gap < tightest.0 {
                    tightest = (gap, t);
                }
            }
        }
        println!("{}: craft pass at least {:.1} m from the reader, after {:.0} s", sheet.name, tightest.0.min(10.0), tightest.1);
        assert!(tightest.0 > 4.0, "{}: {:.1} m from the reader after {:.1} s", sheet.name, tightest.0, tightest.1);
    }

    // and none is ever where one of another lane may be
    let far = 2.0 * flown.iter().map(Craft::reach).fold(0.0, f64::max);
    flown.sort_by(|a, b| wrap(a.p[2], P).total_cmp(&wrap(b.p[2], P)));
    let mut tightest = (f64::INFINITY, [0.0; 3]);
    for (i, a) in flown.iter().enumerate() {
        for b in flown[i + 1..].iter().chain(&flown).take_while(|b| wrap(b.p[2] - a.p[2], P) < far) {
            let Some(way) = a.way(b.p, b.reach()).filter(|_| a.lane != b.lane) else { continue };
            let there = b.points().map(|q| a.gap(add(way, q)));
            let gap = a.points().map(|q| b.gap(sub(q, way))).chain(there).fold(f64::INFINITY, f64::min);
            if gap < tightest.0 {
                tightest = (gap, a.p.map(f64::round));
            }
        }
    }
    println!("lanes are at least {:.1} m apart, at {:?}", tightest.0, tightest.1);
    assert!(tightest.0 > 0.0, "craft of two lanes may meet at {:?}", tightest.1);
}
