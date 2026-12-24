//! Falling water.

use super::*;

const WHITE: Mat = plain([240.0, 248.0, 252.0]).tone(255.0);
const PALE: Mat = plain([206.0, 234.0, 248.0]).tone(251.0);
const BLUE: Mat = plain([150.0, 208.0, 240.0]).flag(flag::BLUE).tone(246.0);

/// A stream that follows the rock, w0 metres wide at its start and w1 at its end.
pub fn waterfall(city: &mut City, cx: &Ctx, line: &[P2], w0: f64, w1: f64) {
    step!("waterfall");
    let stream = Stream::new(cx, line, [w0, w1]);
    let paint: [Mat; STRIPS] = std::array::from_fn(|k| {
        if k % 3 == 1 {
            BLUE
        } else {
            plain([city.rng.int(222, 246) as f64, 244.0, 250.0]).tone(254.0)
        }
    });
    let last = stream.p.len() - 1;
    for i in 0..last {
        stream.flow(&mut city.b, i, &paint);
    }
    for (i, p) in stream.p.iter().enumerate().step_by(3) {
        cx.keep(p[0], p[2], 13.0 + lerp(w0, w1, i as f64 / stream.p.len() as f64) * 0.5);
    }
    // boulders on both sides
    for _ in 0..46 {
        let rng = &mut city.rng;
        let (i, side) = (rng.int(2, last as i32) as usize, if rng.chance(0.5) { 1.0 } else { -1.0 });
        let [x, _, z] = stream.across(i, side * rng.range(1.1, 1.9), 0.0);
        let (y, size) = (cx.ground(x, z), rng.range(1.2, 3.6));
        let turns = [rng.next() * 3.0, rng.next() * 3.0, 0.0];
        boulder(city.b.at(x, z), [x, z], size, [y - 1.0, y + size * 0.8], turns, 246.0);
    }
}
/// Where a stream falls, it is drawn as this many narrow strips.
const STRIPS: usize = 11;

/// A stream on its bed.
struct Stream {
    /// its middle line, which never runs uphill
    p: Vec<P3>,
    /// how wide it is at its start and at its end
    w: P2,
}
impl Stream {
    fn new(cx: &Ctx, line: &[P2], w: P2) -> Self {
        let line = curve2(line, false, 5.0);
        let mut p: Vec<P3> = line.p.iter().map(|p| [p[0], cx.ground(p[0], p[2]), p[2]]).collect();
        for i in (1..p.len()).rev() {
            p[i - 1][1] = p[i - 1][1].max(p[i][1] + 0.05);
        }
        Self { p, w }
    }
    /// A spot h metres above the bed at point i; o runs from -1 on one side to 1 on the other.
    fn across(&self, i: usize, o: f64, h: f64) -> P3 {
        let (p, last) = (&self.p, self.p.len() - 1);
        let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(last)]);
        let u = unit([a[0], a[2]], [b[0], b[2]]);
        let w = lerp(self.w[0], self.w[1], i as f64 / last as f64);
        [p[i][0] - u[1] * o * w / 2.0, p[i][1] + h, p[i][2] + u[0] * o * w / 2.0]
    }
    /// The water from point i to the next: strips of white and blue where it falls, one calm sheet where it runs.
    fn flow(&self, b: &mut Builder, i: usize, paint: &[Mat; STRIPS]) {
        let (p, q) = (self.p[i], self.p[i + 1]);
        let drop = p[1] - q[1];
        let out = [(q[0] - p[0]) * 0.2 * drop, 1.0, (q[2] - p[2]) * 0.2 * drop];
        b.at(p[0], p[2]);
        let mut strip = |k: usize, from: f64, to: f64| {
            let h = 1.1 + (k * 7 % 5) as f64 * 0.28;
            let near = [self.across(i, from, h), self.across(i, to, h)];
            let far = [self.across(i + 1, to, h), self.across(i + 1, from, h)];
            b.face(&[near[0], near[1], far[0], far[1]], out, &paint[k]);
        };
        if drop < 1.2 {
            return strip(1, -1.0, 1.0);
        }
        for k in 0..STRIPS {
            let from = -1.0 + 2.0 * k as f64 / STRIPS as f64;
            strip(k, from, from + 2.0 / STRIPS as f64);
        }
    }
}
/// A boulder that reaches from one height to another. Its foot, its shoulders and its top are turned by three angles.
fn boulder(b: &mut Builder, c: P2, size: f64, y: P2, turns: [f64; 3], tone: f64) {
    let stone = mat(layer::STONE, pal::CONCRETE[1]);
    let foot = ngon_turned(c, size, size * 0.8, 6, turns[0]);
    let narrow = |turn: f64| ngon_turned(c, size * 0.6, size * 0.5, 6, turn);
    b.loft(&foot, &narrow(turns[1]), y[0], y[1], &stone.tone(236.0));
    b.cap(&narrow(turns[2]), y[1], &stone.tone(tone));
}

/// A free fall from a ledge at a into a pool at b, w0 metres wide at the ledge and w1 at the pool.
pub fn plume(city: &mut City, cx: &Ctx, a: P2, b: P2, w0: f64, w1: f64) {
    step!("plume");
    let y = [cx.ground(a[0], a[1]) + 1.6, cx.ground(b[0], b[1]) + 0.4];
    let fall = Fall { f: Axes::new(a, unit(a, b)), len: dist2(b, a), y, w: [w0, w1] };
    let [x, z] = fall.f.at(fall.len / 2.0, 0.0);
    city.b.at(x, z);
    for layer in 0..3 {
        for number in 0..THREADS {
            fall.thread(city, layer, number);
        }
    }
    fall.spray(city, cx);
    let [x, z] = fall.f.at(fall.len * 0.9, 0.0);
    cx.keep(x, z, w1 * 1.3);
    fall.pool(city, cx);
}
/// How many threads of water fall side by side.
const THREADS: usize = 13;

/// Where a free fall begins and ends.
struct Fall {
    /// from the ledge, in the direction of the stream
    f: Axes,
    len: f64,
    /// heights of ledge and pool
    y: P2,
    /// width above and below
    w: P2,
}
impl Fall {
    /// A thread of water that leaves the rock, spreads and breaks up on the way down. The threads fall in three layers,
    /// one behind the other.
    fn thread(&self, city: &mut City, layer: usize, number: usize) {
        const PIECES: usize = 26;
        let (rng, l, s) = (&mut city.rng, layer as f64, number as f64);
        let c = -1.0 + 2.0 * (s + 0.5) / THREADS as f64;
        let half = 1.0 / THREADS as f64 * rng.range(0.85, 1.5);
        let from = if layer > 0 { rng.range(0.0, 0.35) } else { 0.0 };
        let (to, drift) = (rng.range(0.93, 1.0), rng.range(-0.06, 0.06));
        let paint = [WHITE, PALE, WHITE, BLUE][(number * 5 + layer) % 4];
        let reach = self.len * (0.78 + 0.13 * l);
        // a spot on one of its edges, after a share t of the fall
        let at = |t: f64, edge: f64| {
            let w = lerp(self.w[0], self.w[1], pow(t, 1.6)) / 2.0;
            let side = c + edge * half * (1.0 + 0.8 * t) + drift * t + 0.05 * sin(t * 9.0 + s * 2.0);
            self.f.up(2.0 + (reach - 2.0) * t.sqrt(), side * w, lerp(self.y[0], self.y[1], t) + 0.6 * l)
        };
        let u = self.f.u;
        for i in 0..PIECES {
            let [t0, t1] = [i, i + 1].map(|i| lerp(from, to, i as f64 / PIECES as f64));
            let q = [at(t0, -1.0), at(t0, 1.0), at(t1, 1.0), at(t1, -1.0)];
            city.b.face(&q, [u[0], 0.3, u[1]], &paint);
            city.b.face(&q, [-u[0], -0.3, -u[1]], &paint);
        }
    }
    /// Spray where the water lands.
    fn spray(&self, city: &mut City, cx: &Ctx) {
        let w = self.w[1];
        for i in 0..34 {
            let rng = &mut city.rng;
            let c = self.f.at(self.len * rng.range(0.72, 1.12), rng.range(-0.75, 0.75) * w);
            let (s, y) = (rng.range(1.6, 4.6) * (w / 20.0), cx.ground(c[0], c[1]));
            let shape = [[s, y - 1.0], [s * 0.86, y + s * 0.6], [s * 0.5, y + s], [0.1, y + s * 1.2]];
            city.b.lathe(c, &shape, 9, if i % 3 == 0 { &PALE } else { &WHITE });
        }
    }
    /// The pool below, with boulders all round it.
    fn pool(&self, city: &mut City, cx: &Ctx) {
        let (f, len, w) = (&self.f, self.len, self.w[1]);
        let c = f.at(len, 0.0);
        let y = cx.ground(c[0], c[1]) + 1.2;
        let edge = ngon([0.0; 2], len * 0.2, w * 0.62, 22);
        let p = orient(edge.iter().map(|q| f.at(len + q[0], q[1])).collect());
        city.ponds.push(Pool { p, y: Some(y) });
        for i in 0..26 {
            let a = i as f64 / 26.0 * TAU;
            let c = f.at(len + cos(a) * len * 0.21, sin(a) * w * 0.65);
            let size = city.rng.range(1.8, 3.8);
            let low = y.min(cx.ground(c[0], c[1])) - 2.0;
            boulder(&mut city.b, c, size, [low, y + size * 0.4], [a * 3.0; 3], 248.0);
        }
    }
}
