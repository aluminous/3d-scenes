//! Long bridges that carry a stretch of an expressway or a railway.

use crate::prelude::*;

/// A long bridge.
pub struct Span {
    /// whether the columns of the line are left out at a point of it, s metres along
    pub skip: Box<dyn Fn(P3, f64) -> bool>,
    /// its middle
    pub c: P3,
    pub dir: P2,
}
impl Default for Span {
    fn default() -> Self {
        Self { skip: Box::new(|_, _| false), c: [0.0; 3], dir: [0.0; 2] }
    }
}

/// The stretch of a raised line that a bridge carries, from s0 to s1 along it.
pub(in crate::places) struct Stretch<'a> {
    pub path: &'a Path,
    pub s0: f64,
    pub s1: f64,
}
impl Stretch<'_> {
    /// The spot o metres to the right of the line, s metres along it.
    pub fn side(&self, s: f64, o: f64) -> P3 {
        let (p, d) = (self.path.at(s), self.path.dir(s));
        let l = hypot(d[0], d[2]);
        [p[0] - d[2] / l * o, p[1], p[2] + d[0] / l * o]
    }
    /// The same at height y.
    pub fn side_at(&self, s: f64, o: f64, y: f64) -> P3 {
        let p = self.side(s, o);
        [p[0], y, p[2]]
    }
    /// The girder below the line.
    pub fn deck(&self, b: &mut Builder, profile: &[P2], m: &Mat) {
        let point = |d: f64| self.path.s.iter().position(|&s| s >= d);
        if let (Some(from), Some(to)) = (point(self.s0), point(self.s1)) {
            b.chunked_part(self.path, profile, m, 40, from, to);
        }
    }
    /// The finished bridge. No column stands between a and b, and only every other one on the rest of it.
    fn span(&self, a: f64, b: f64) -> Span {
        let (s0, s1, mid) = (self.s0, self.s1, (self.s0 + self.s1) / 2.0);
        let every_other = move |s: f64| s > s0 - 8.0 && s < s1 + 8.0 && ((s - s0) % 72.0).abs() > 36.0;
        let d = self.path.dir(mid);
        Span { skip: Box::new(move |_, s| (s > a && s < b) || every_other(s)), c: self.path.at(mid), dir: [d[0], d[2]] }
    }
}

/// A suspension bridge from s0 to s1 along a line; h is the height of its towers (104 as a rule), w half its width (13.4).
pub fn suspend(city: &mut City, cx: &Ctx, path: &Line, s0: f64, s1: f64, h: f64, w: f64) -> Span {
    step!("suspend", Span::default());
    let (road, steel) = (Stretch { path, s0, s1 }, metal([198.0, 209.0, 217.0], 252.0));
    let l = s1 - s0;
    let towers = [s0 + l * 0.2, s1 - l * 0.2];
    for s in towers {
        portal(city, cx, &road, s, [w, h], &steel);
    }
    let n = round(l / 11.0) as usize;
    for o in [-w - 1.8, w + 1.8] {
        let mut last = None;
        for i in 0..=n {
            let s = s0 + l * i as f64 / n as f64;
            let deck = path.at(s)[1];
            let p = road.side_at(s, o, main_cable(&road, towers, h + 3.0, s));
            let b = city.b.at(p[0], p[2]);
            if let Some(last) = last {
                b.beam(last, p, 1.3, &steel);
            }
            if p[1] > deck + 2.0 {
                b.beam([p[0], deck, p[2]], p, 0.3, &steel);
            }
            last = Some(p);
        }
    }
    road.deck(&mut city.b, &[[-13.6, -5.4], [13.6, -5.4], [13.6, -2.4], [-13.6, -2.4]], &steel);
    road.span(towers[0] - 24.0, towers[1] + 24.0)
}
/// A tower of a suspension bridge: two legs that lean towards each other, on a pier if it stands in the water.
fn portal(city: &mut City, cx: &Ctx, road: &Stretch, s: f64, [w, h]: P2, m: &Mat) {
    let (p, d) = (road.path.at(s), road.path.dir(s));
    let b = city.b.at(p[0], p[2]);
    if cx.d.at(p[0], p[2]) < 4.0 {
        let pier = chamfer(&rect_poly([p[0], p[2]], [d[0], d[2]], 26.0, 52.0), 0.3);
        b.prism(&pier, city.sea - 5.0, -1.5, &concrete());
    }
    for o in [-w - 2.6, w + 2.6] {
        let head = road.side_at(s, o * 0.9, h);
        b.beam(road.side_at(s, o * 1.08, -1.0), head, 5.4, m);
        b.beam(head, [head[0], h + 5.0, head[2]], 3.0, m);
    }
    for y in [h * 0.2, h * 0.55, h * 0.78, h - 2.0] {
        b.beam2(road.side_at(s, -w - 2.0, y), road.side_at(s, w + 2.0, y), 3.6, 4.6, m);
    }
}
/// Height of the main cables s metres along: from both ends they climb to the top of the towers, and sag between them.
fn main_cable(road: &Stretch, [t0, t1]: P2, top: f64, s: f64) -> f64 {
    let climb = |t: f64| lerp(road.path.at(s)[1] + 1.0, top, pow(t, 1.25));
    if s <= t0 {
        climb((s - road.s0) / (t0 - road.s0))
    } else if s >= t1 {
        climb((road.s1 - s).max(0.0) / (road.s1 - t1))
    } else {
        let mid = (t0 + t1) / 2.0;
        let (low, q) = (road.path.at(mid)[1] + 5.0, (s - mid) / ((t1 - t0) / 2.0));
        low + (top - low) * q * q
    }
}

/// A tower like a leaf on its stem, through which the road passes: its place along the road, its foot, its height.
struct Leaf {
    s: f64,
    foot: f64,
    h: f64,
}
impl Leaf {
    /// Half its width at height y.
    fn half(&self, y: f64) -> f64 {
        let t = clamp((y - self.foot) / (self.h - self.foot), 0.0, 1.0);
        1.2 + 25.0 * pow(sin(PI * pow(t, 0.72)), 0.85)
    }
    /// A spot at height y, k times as far to the right as its edge.
    fn at(&self, road: &Stretch, k: f64, y: f64) -> P3 {
        road.side_at(self.s, k * self.half(y), y)
    }
    fn build(&self, b: &mut Builder, road: &Stretch, m: &Mat) {
        const N: usize = 34;
        let (h, p) = (self.h, road.path.at(self.s));
        b.at(p[0], p[2]);
        b.prism(&ngon([p[0], p[2]], 17.0, 17.0, 20), self.foot, -1.6, &concrete());
        for k in [-1.0, 1.0] {
            for i in 0..N {
                let y = |i: usize| lerp(self.foot + 2.0, h, i as f64 / N as f64);
                let (from, to) = (self.at(road, k, y(i)), self.at(road, k, y(i + 1)));
                let t = lerp(7.4, 3.4, i as f64 / N as f64);
                b.beam2(from, [to[0], to[1] + 0.4, to[2]], t, t * 0.8, m);
            }
        }
        b.beam([p[0], h - 3.0, p[2]], [p[0], h + 16.0, p[2]], 1.4, m);
        for (y, t, t2) in [(p[1] - 5.0, 3.4, 3.6), (h * 0.72, 1.8, 2.4)] {
            b.beam2(self.at(road, -1.0, y), self.at(road, 1.0, y), t, t2, m);
        }
    }
    /// Cables in a fan down to the edges of the road, w metres from its middle, up to `reach` metres away.
    fn stays(&self, b: &mut Builder, road: &Stretch, reach: f64, w: f64, m: &Mat) {
        const N: usize = 17;
        for i in 1..=N {
            let s = self.s + reach * (0.1 + 0.9 * i as f64 / N as f64);
            let y = lerp(self.h * 0.56, self.h - 8.0, pow(i as f64 / N as f64, 0.8));
            for k in [-1.0, 1.0] {
                let end = road.side(s, k * w);
                b.at(end[0], end[2]);
                b.beam(road.side_at(self.s, k * self.half(y) * 0.92, y), end, 0.42, m);
            }
        }
    }
}
/// A cable-stayed bridge with two leaf-shaped towers, 176 m high as a rule.
pub fn stayed(city: &mut City, _cx: &Ctx, path: &Line, s0: f64, s1: f64, h: f64, w: f64) -> Span {
    step!("stayed", Span::default());
    let (road, white) = (Stretch { path, s0, s1 }, metal([234.0, 238.0, 241.0], 253.0));
    let l = s1 - s0;
    let towers = [s0 + l * 0.24, s1 - l * 0.24];
    let b = &mut city.b;
    for (s, out) in towers.into_iter().zip([-1.0, 1.0]) {
        let tower = Leaf { s, foot: city.sea - 4.0, h };
        tower.build(b, &road, &white);
        tower.stays(b, &road, out * ((s - s0).min(s1 - s) - 10.0), w + 0.6, &white);
        tower.stays(b, &road, -out * (l * 0.26 - 4.0), w + 0.6, &white);
    }
    road.deck(b, &[[-9.0, -5.0], [9.0, -5.0], [14.2, -1.8], [-14.2, -1.8]], &white);
    road.span(towers[0] - 30.0, towers[1] + 30.0)
}
