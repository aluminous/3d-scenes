//! Roads into the mountains.

use super::*;

/// Radius of the place to turn at the end of a mountain road.
const TURN: f64 = 9.0;
/// How far from the middle of the road its walls stand.
const WALL: f64 = 4.7;
const STONE: Mat = mat(layer::STONE, [196.0, 184.0, 162.0]).seed(6.0).tone(246.0);
const PALE: Mat = STONE.tone(253.0);
const ASPHALT: Mat = mat(layer::ASPHALT, tint::ASPHALT).seed(5.0).tone(214.0);

/// A mountain road on a stone shelf, with a low wall on both sides. It leaves from the nearest street of the town and
/// ends at a round place to turn.
pub fn pass_road(city: &mut City, cx: &Ctx, path: &Path) {
    step!("passRoad");
    let (mut line, joined) = match approach(city, cx, path) {
        Some((way, w)) => (way, Some(w)),
        None => (Vec::new(), None),
    };
    let joint = line.len();
    line.extend(&path.p);
    ease_start(&mut line, joint);
    let Some(hub) = level_end(&mut line) else { return };
    let whole = Path::new(line);
    city.street(whole.p.iter().map(|p| [p[0], p[1] + 0.07, p[2]]).collect(), 4.2, Street::default());
    // its own shelf and walls begin at the edge of the street that it leaves
    let own = match joined {
        Some(w) => {
            let after = whole.s.partition_point(|s| *s < w);
            Path::new(std::iter::once(whole.at(w)).chain(whole.p[after..].iter().copied()).collect())
        }
        None => path.clone(),
    };
    let low = -(cx.facts.card + 2.0).max(9.0);
    let shelf = [[-WALL, low], [WALL, low], [WALL, 0.0], [-WALL, 0.0]];
    city.b.chunked(&own, &shelf, &STONE, 24);
    city.b.chunk_ribbon(&own, 8.4, 0.07, &ASPHALT.kind(kind::STREET));
    turning_place(city, cx, &hub, own.p[own.p.len() - 1][1], low);
    let walls = beside_road(&own, hub.o, if joined.is_some() { 6.5 } else { 0.0 });
    for s in [-WALL, WALL] {
        let wall = [[s - 0.28, -0.2], [s + 0.28, -0.2], [s + 0.28, 0.95], [s - 0.28, 0.95]];
        city.b.chunked(&walls, &wall, &PALE, 24);
    }
}
/// The way from the nearest street of the town to the start of a road, and how much of it lies on that street.
fn approach(city: &City, cx: &Ctx, path: &Path) -> Option<(Vec<P3>, f64)> {
    let (start, next) = (path.p.first()?, path.p.get(1)?);
    let end = [start[0], start[2]];
    let back = unit([next[0], next[2]], end);
    // straight on, unless the way is much shorter to one side
    let mut best: Option<(f64, P2, Ahead)> = None;
    for a in [0.0f64, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9] {
        let d = [back[0] * cos(a) - back[1] * sin(a), back[0] * sin(a) + back[1] * cos(a)];
        let Some(street) = street_ahead(city, end, d, 170.0) else { continue };
        let cost = street.t + a.abs() * 40.0;
        if best.is_none_or(|b| cost < b.0) {
            best = Some((cost, d, street));
        }
    }
    let (_, d, street) = best?;
    let from = [end[0] + d[0] * street.t, end[1] + d[1] * street.t];
    let bend = [end[0] + back[0] * street.t * 0.4, end[1] + back[1] * street.t * 0.4];
    let (n, y0) = ((street.t / 7.0).ceil() as usize, street.y - 0.07);
    let mut way = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / n as f64;
        let m = 1.0 - t;
        let [x, z] = [0, 1].map(|k| m * m * from[k] + 2.0 * m * t * bend[k] + t * t * end[k]);
        let y = lerp(y0, start[1], smooth(0.1, 1.0, t)).max(cx.ground(x, z) + 0.5);
        way.push([x, if i == 0 { y0 } else { y }, z]);
        cx.keep(x, z, 9.0);
    }
    Some((way, street.w + 0.2))
}
/// Keeps a road from rising by more than 15 % on its first `n` points, and beyond them until it meets the rest.
fn ease_start(line: &mut [P3], n: usize) {
    for i in 1..line.len() {
        let (a, b) = (line[i - 1], line[i]);
        let y = a[1] + 0.15 * hypot(b[0] - a[0], b[2] - a[2]);
        if b[1] > y {
            line[i][1] = y;
        } else if i >= n {
            break;
        }
    }
}
/// Makes the last metres of a road level. Returns the middle of the place to turn there, and the direction in which the
/// road comes in.
fn level_end(line: &mut [P3]) -> Option<Axes> {
    let &[before, _, end] = line.last_chunk::<3>()?;
    let mut y = line[0][1];
    for p in line {
        if hypot(p[0] - end[0], p[2] - end[2]) > 2.0 * TURN {
            y = p[1];
        } else {
            p[1] = y;
        }
    }
    let u = unit([before[0], before[2]], [end[0], end[2]]);
    Some(Axes::new([end[0] - u[0] * (TURN - 1.0), end[2] - u[1] * (TURN - 1.0)], u))
}
/// The round place to turn, on a drum of stone that reaches down to `low`, with a ring of blocks as its wall.
fn turning_place(city: &mut City, cx: &Ctx, hub: &Axes, y: f64, low: f64) {
    const BLOCKS: usize = 30;
    let Axes { o: c, u, .. } = *hub;
    let b = city.b.at(c[0], c[1]);
    b.prism(&ngon(c, TURN + 0.5, TURN + 0.5, 32), y + low, y, &STONE);
    city.g.at(c[0], c[1]).cap(&ngon(c, TURN, TURN, 32), y + 0.09, &ASPHALT);
    city.circles.push([c[0], y + 0.07, c[1], TURN]);
    cx.keep(c[0], c[1], TURN + 7.0);
    for i in 0..BLOCKS {
        let a = (i as f64 + 0.5) / BLOCKS as f64 * TAU;
        let v = [cos(a), sin(a)];
        if v[0] * -u[0] + v[1] * -u[1] > 0.84 {
            continue; // here the road comes in
        }
        let at = [c[0] + v[0] * (TURN + 0.2), c[1] + v[1] * (TURN + 0.2)];
        let len = TAU * (TURN + 0.3) / BLOCKS as f64 + 0.1;
        b.cuboid(at, [-v[1], v[0]], len, 0.56, y - 0.2, y + 0.95, &PALE);
    }
}
/// The part of a road that has walls: from `start` metres to where the wall round the place to turn begins.
fn beside_road(path: &Path, hub: P2, start: f64) -> Path {
    let far = |q: P3| hypot(q[0] - hub[0], q[2] - hub[1]);
    let stop = (TURN * TURN - WALL * WALL).sqrt() + 0.7;
    let mut last = path.p.len() - 1;
    while last > 1 && far(path.p[last]) < stop {
        last -= 1;
    }
    let mut line = path.p[..=last].to_vec();
    if let Some(b) = path.p.get(last + 1) {
        let a = path.p[last];
        let at = |t: f64| -> P3 { std::array::from_fn(|k| lerp(a[k], b[k], t)) };
        let mut t = 0.0;
        while t < 1.0 && far(at(t + 0.05)) > stop {
            t += 0.05;
        }
        if t > 0.0 {
            line.push(at(t));
        }
    }
    let whole = Path::new(line);
    let rest = whole.p.iter().zip(&whole.s).filter(|(_, s)| **s > start + 0.5).map(|(p, _)| *p);
    Path::new(std::iter::once(whole.at(start)).chain(rest).collect())
}
