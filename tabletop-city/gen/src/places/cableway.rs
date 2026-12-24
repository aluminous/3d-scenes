//! A cable car: two stations, masts between them, and the ropes.

use crate::prelude::*;

/// How far each of the two ropes runs beside the middle line, and how far to both sides the cabins reach.
const BESIDE: f64 = 4.4;
const REACH: f64 = 6.5;
/// Ropes are at most this high above the ground at the ends of a line, and at its masts.
const END: f64 = 22.0;
const MAST: f64 = 45.0;
/// Room between two supports.
const GAP: f64 = 40.0;

/// A cable car over `stops`: x, z, height of the rope above the ground. The first and the last are stations, the others
/// masts; more masts come in where the rope would hang too low.
pub fn cableway(city: &mut City, cx: &Ctx, stops: &[P3], cabins: usize) {
    step!("cableway");
    let Some(last) = stops.len().checked_sub(1).filter(|n| *n > 0) else { return };
    let u = unit([stops[0][0], stops[0][1]], [stops[last][0], stops[last][1]]);
    let mut stops = stops.to_vec();
    make_room(city, cx, &mut stops);
    let tops: Vec<P3> = stops.iter().map(|s| [s[0], top_of(cx, s), s[1]]).collect();
    let last = tops.len() - 1;

    let ropes = [BESIDE, -BESIDE].map(|side| rope(&tops, side));
    for p in ropes.iter().flat_map(|r| r.windows(2)) {
        city.b.at(p[1][0], p[1][2]).beam(p[0], p[1], 0.24, &dark());
    }
    for (i, p) in tops.iter().enumerate() {
        let f = Axes::new([p[0], p[2]], heading(&tops, i));
        city.b.at(p[0], p[2]);
        if i == 0 || i == last {
            station(city, cx, &f, p[1], if i == 0 { -1.0 } else { 1.0 });
            cx.keep(p[0], p[2], 30.0);
        } else {
            mast(&mut city.b, cx, &f, p[1]);
            cx.keep(p[0], p[2], 14.0);
        }
    }
    city.cables.push(Cable { path: circuit(&tops, &ropes), cabins, speed: 5.5 });

    let (a, b) = (tops[last / 2], tops[last / 2 + 1]);
    let target = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 - 8.0, (a[2] + b[2]) / 2.0];
    city.view("cable", "Cable car", target, atan2(-u[0], -u[1]) + 0.75, 0.3, 380.0);
}

fn light() -> Mat {
    metal([226.0, 230.0, 232.0], 252.0)
}
fn dark() -> Mat {
    metal([90.0, 98.0, 106.0], 200.0)
}
/// Height of the ground, or of the water.
fn surface(cx: &Ctx, x: f64, z: f64) -> f64 {
    cx.ground(x, z).max(0.0)
}
/// Height of the rope at a stop.
fn top_of(cx: &Ctx, [x, z, h]: &P3) -> f64 {
    surface(cx, *x, *z) + h
}
/// Height of a rope at a share t of the way between two stops, l metres apart, where it hangs from heights a and b.
fn hang(a: f64, b: f64, t: f64, l: f64) -> f64 {
    lerp(a, b, t) - 4.0 * t * (1.0 - t) * l * 0.035
}
/// Direction of the line at one of its stops.
fn heading(tops: &[P3], i: usize) -> P2 {
    let (a, b) = (tops[i.saturating_sub(1)], tops[(i + 1).min(tops.len() - 1)]);
    unit([a[0], a[2]], [b[0], b[2]])
}

/// A roof below the line.
struct Roof {
    /// from where to where it lies along the line
    from: f64,
    to: f64,
    y: f64,
    /// whether the ropes can be lifted over it
    ok: bool,
}
/// All roofs below a line that starts at o in the direction u.
struct Roofs {
    o: P2,
    u: P2,
    list: Vec<Roof>,
}
impl Roofs {
    fn new(city: &City, cx: &Ctx, o: P2, e: P2) -> Self {
        let u = unit(o, e);
        step!("roofsBelow", Self { o, u, list: Vec::new() });
        let len = hypot(e[0] - o[0], e[1] - o[1]);
        // how high a rope can hang at most
        let most = |s: f64| {
            let share = clamp(s.min(len - s) / GAP, 0.0, 1.0);
            surface(cx, o[0] + u[0] * s, o[1] + u[1] * s) + lerp(END, MAST - 1.0, share)
        };
        let roof = |t: &Top| {
            let (from, to) = stretch(&t.p, o, u)?;
            let ends = [from.max(16.0), to.min(len - 16.0)];
            let ok = most(ends[0]).min(most(ends[1])) > t.y + 9.0;
            (to > 16.0 && from < len - 16.0).then_some(Roof { from, to, y: t.y, ok })
        };
        Self { o, u, list: city.tops.iter().filter_map(roof).collect() }
    }
    /// The numbers of the roofs within m metres along the line.
    fn at(&self, x: f64, z: f64, m: f64) -> impl Iterator<Item = usize> + '_ {
        let s = (x - self.o[0]) * self.u[0] + (z - self.o[1]) * self.u[1];
        (0..).zip(&self.list).filter(move |(_, r)| s > r.from - m && s < r.to + m).map(|(i, _)| i)
    }
}
/// From where to where the cabins of a line that starts at o in the direction u are above a polygon.
fn stretch(p: &[P2], o: P2, u: P2) -> Option<(f64, f64)> {
    let along = |[x, z]: P2| [(x - o[0]) * u[0] + (z - o[1]) * u[1], (z - o[1]) * u[0] - (x - o[0]) * u[1]];
    let (mut from, mut to) = (f64::INFINITY, f64::NEG_INFINITY);
    for (i, a) in p.iter().enumerate() {
        let ([s, c], [s2, c2]) = (along(*a), along(p[(i + 1) % p.len()]));
        let k = if c2 == c { 1e-9 } else { c2 - c };
        let (m, n) = ((-REACH - c) / k, (REACH - c) / k);
        // the part of this side within reach
        let part = [m.min(n).max(0.0), m.max(n).min(1.0)];
        if part[0] <= part[1] {
            for v in part.map(|t| lerp(s, s2, t)) {
                (from, to) = (from.min(v), to.max(v));
            }
        }
    }
    (from <= to).then_some((from, to))
}

/// The spot at which a rope hangs lowest above what is below it.
struct Low {
    /// how much room there is to spare; below zero, for only such spots count
    spare: f64,
    /// number of the stop that comes next, distance from the one before, distance between the two
    next: usize,
    d: f64,
    l: f64,
    /// number of the roof that is in the way there
    roof: Option<usize>,
}
/// Finds the worst spot of the line, if there is one: people, houses and lorries need room below the cabins.
fn lowest(cx: &Ctx, road: &LineTest, roofs: &Roofs, stops: &[P3]) -> Option<Low> {
    let last = stops.len() - 1;
    let mut low: Option<Low> = None;
    let mut look = |now: Low| {
        if now.spare < low.as_ref().map_or(0.0, |w| w.spare) {
            low = Some(now);
        }
    };
    for next in 1..=last {
        let (a, b) = (stops[next - 1], stops[next]);
        let (ya, yb) = (top_of(cx, &a), top_of(cx, &b));
        let l = hypot(a[0] - b[0], a[1] - b[1]);
        for d in every(16.0, l - 16.0, 4.0) {
            let t = d / l;
            let (x, z) = (lerp(a[0], b[0], t), lerp(a[1], b[1], t));
            let by_station = (next == 1 && d < 30.0) || (next == last && l - d < 30.0);
            let room = if road.hit(x, z, 5.0, 1e9) {
                14.0
            } else if by_station {
                9.0
            } else {
                11.0
            };
            let rope = hang(ya, yb, t, l);
            look(Low { spare: rope - surface(cx, x, z) - room, next, d, l, roof: None });
            for i in roofs.at(x, z, 3.0).filter(|i| roofs.list[*i].ok) {
                look(Low { spare: rope - roofs.list[i].y - 9.0, next, d, l, roof: Some(i) });
            }
        }
    }
    low
}
/// Lifts a stop so that a rope gains the height that it lacks at a spot where this stop has a share in it. False if the
/// stop is too far away or as high as can be.
fn lift(stops: &mut [P3], i: usize, share: f64, spare: f64) -> bool {
    let most = if i == 0 || i == stops.len() - 1 { END } else { MAST };
    let h = &mut stops[i][2];
    if share < 0.2 || *h >= most {
        return false;
    }
    *h = (*h - spare / share + 1.0).min(most);
    true
}
/// Raises the stops of the line and adds masts until the ropes hang high enough everywhere. A roof that is too high for
/// that stays in the way.
fn make_room(city: &City, cx: &Ctx, stops: &mut Vec<P3>) {
    const SHIFTS: [f64; 19] = [
        0.0, 4.0, -4.0, 8.0, -8.0, 12.0, -12.0, 16.0, -16.0, 20.0, -20.0, 26.0, -26.0, 32.0, -32.0, 40.0, -40.0, 48.0,
        -48.0,
    ];
    let road = &*city.on_streets();
    let last = stops.len() - 1;
    let mut roofs = Roofs::new(city, cx, [stops[0][0], stops[0][1]], [stops[last][0], stops[last][1]]);
    for _ in 0..30 {
        let Some(Low { spare, next, d, l, roof }) = lowest(cx, road, &roofs, stops) else { return };
        let last = stops.len() - 1;
        let end = if next == 1 && d < 48.0 {
            Some(0)
        } else if next == last && l - d < 48.0 {
            Some(last)
        } else {
            None
        };
        if let Some(s) = end.map(|e| &mut stops[e]).filter(|s| s[2] < END) {
            s[2] = (s[2] - spare * 1.3 + 0.5).min(END);
            continue;
        }
        // over a roof the nearer stop goes up first, then the other one
        let t = d / l;
        let mut sides = [(next - 1, 1.0 - t), (next, t)];
        if t >= 0.5 {
            sides.reverse();
        }
        if roof.is_some() && sides.iter().any(|(i, share)| lift(stops, *i, *share, spare)) {
            continue;
        }
        let (a, b) = (stops[next - 1], stops[next]);
        let u = unit([a[0], a[1]], [b[0], b[1]]);
        let at = |k: f64| [a[0] + u[0] * k, a[1] + u[1] * k];
        // masts do not stand on roads, and on houses only where there is no other room
        let free = |k: &f64| *k > GAP && *k < l - GAP && !road.hit(at(*k)[0], at(*k)[1], 7.0, 1e9);
        let free: Vec<f64> = SHIFTS.iter().map(|s| d + s).filter(free).collect();
        let bare = |k: &&f64| roofs.at(at(**k)[0], at(**k)[1], 7.0).next().is_none();
        let k = free.iter().find(bare).or(free.first()).copied();
        if let (Some(i), None) = (roof, k) {
            roofs.list[i].ok = false;
            continue;
        }
        let [x, z] = at(k.unwrap_or(d));
        let h = roof.map_or(19.0, |i| clamp(roofs.list[i].y + 14.0 - surface(cx, x, z), 19.0, MAST));
        stops.insert(next, [x, z, h]);
    }
}

/// A rope over all stops, `side` metres beside the middle line.
fn rope(tops: &[P3], side: f64) -> Vec<P3> {
    let hooks: Vec<P3> = (0..tops.len())
        .map(|i| {
            let (p, u) = (tops[i], heading(tops, i));
            [p[0] - u[1] * side, p[1], p[2] + u[0] * side]
        })
        .collect();
    let mut line = vec![hooks[0]];
    for (p, q) in tops.windows(2).zip(hooks.windows(2)) {
        let (l, a, b) = (hypot(p[1][0] - p[0][0], p[1][2] - p[0][2]), q[0], q[1]);
        let n = round(l / 14.0).max(8.0);
        line.extend((1..=n as usize).map(|i| {
            let t = i as f64 / n;
            [lerp(a[0], b[0], t), hang(a[1], b[1], t, l), lerp(a[2], b[2], t)]
        }));
    }
    line
}
/// The course of the cabins: along one rope, round the wheel in the station, and back along the other.
fn circuit(tops: &[P3], [there, back]: &[Vec<P3>; 2]) -> Path {
    let turn = |a: P3, b: P3, u: P2| {
        (1..6).map(move |i| {
            let t = i as f64 / 6.0;
            let k = sin(PI * t) * BESIDE;
            [lerp(a[0], b[0], t) + u[0] * k, a[1], lerp(a[2], b[2], t) + u[1] * k]
        })
    };
    let (n, m) = (there.len() - 1, back.len() - 1);
    let (first, last) = (heading(tops, 0), heading(tops, tops.len() - 1));
    let mut p = there.clone();
    p.extend(turn(there[n], back[m], last));
    p.extend(back.iter().rev());
    p.extend(turn(back[0], there[0], [-first[0], -first[1]]));
    Path::closed(p)
}

/// A glass hall on a plinth. It stands behind the stop: `s` is -1 at the start of the line and 1 at its end.
fn station(city: &mut City, cx: &Ctx, f: &Axes, y: f64, s: f64) {
    let foot = [[-10.0, -8.0], [10.0, -8.0], [10.0, 8.0], [-10.0, 8.0]].map(|p| f.at(p[0], p[1]));
    let lo = foot.iter().map(|p| cx.ground(p[0], p[1])).fold(f64::INFINITY, f64::min) - 1.0;
    let white = mat(layer::STONE, pal::WHITE[0]).tone(250.0);
    let glass = mat(layer::GLASS, pal::GLASS[0]).seed(7.0).tone(246.0);
    let blue = plain([28.0, 108.0, 186.0]).kind(kind::METAL).flag(flag::BLUE).tone(240.0);
    let roof = plain([236.0, 238.0, 240.0]).tone(253.0);
    let (b, u) = (&mut city.b, f.u);
    b.cuboid(f.at(s * 5.0, 0.0), u, 24.0, 17.0, lo, y - 8.9, &white);
    b.cuboid(f.at(s * 8.0, 0.0), u, 17.0, 16.0, y - 8.9, y + 2.4, &glass);
    b.cuboid(f.at(s * 4.6, 0.0), u, 27.0, 19.0, y + 2.4, y + 3.3, &blue);
    b.cuboid(f.at(s * 4.6, 0.0), u, 25.6, 17.6, y + 3.3, y + 3.8, &roof);
    b.cuboid(f.at(s * 8.0, 0.0), u, 8.0, 7.0, y + 3.8, y + 5.4, &white.layer(layer::LOUVER).seed(3.0));
    for q in [-7.6, 7.6] {
        b.beam(f.up(-s * 6.6, q, y - 8.9), f.up(-s * 6.6, q, y + 2.6), 0.6, &light());
    }
    b.lathe(f.at(s, 0.0), &[[4.6, y - 0.3], [4.6, y + 0.3], [0.2, y + 0.3]], 20, &dark());
    city.top(rect_poly(f.at(s * 5.0, 0.0), u, 24.0, 17.0), y + 3.0);
}
/// A steel mast with four legs.
fn mast(b: &mut Builder, cx: &Ctx, f: &Axes, y: f64) {
    const CORNERS: [P2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let (steel, g) = (light(), cx.ground(f.o[0], f.o[1]).max(-1.0));
    for q in [-1.0, 1.0] {
        for w in [-1.0, 1.0] {
            b.beam(f.up(q * 3.6, w * 3.6, g - 1.0), f.up(q, w, y - 1.0), 0.85, &steel);
        }
    }
    // half the width between its legs, and the height, at a share t of the way up
    let at = |t: f64| (lerp(3.6, 1.0, t), lerp(g, y - 1.0, t));
    for k in 0..5 {
        let t = k as f64 / 5.0;
        let ((r, y0), (r2, y1)) = (at(t), at(t + 0.2));
        for i in 0..4 {
            let (p, q) = (CORNERS[i], CORNERS[(i + 1) % 4]);
            b.beam(f.up(p[0] * r, p[1] * r, y0), f.up(q[0] * r2, q[1] * r2, y1), 0.4, &steel);
        }
    }
    b.beam(f.up(0.0, -6.4, y), f.up(0.0, 6.4, y), 1.3, &steel);
    b.prism(&rect_poly(f.o, f.u, 11.0, 11.0), g - 3.0, g + 0.8, &concrete());
}
