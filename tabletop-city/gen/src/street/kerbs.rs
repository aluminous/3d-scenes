//! Along the kerbs: signals, lamps, parked cars and bus stops.

use super::furnish::Crew;
use super::{Prop, PropKind, Signal};
use crate::prelude::*;
use crate::roads::{Arm, Edge, AMBER, CLEAR};
use crate::vehicles::CARS;

/// Colours of parked vans.
const VANS: [Rgb; 3] = [[238.0, 239.0, 238.0], [206.0, 210.0, 212.0], [46.0, 90.0, 140.0]];

/// A piece of street from the end of one junction to the beginning of the next.
struct Stretch<'a> {
    e: &'a Edge,
    from: f64,
    to: f64,
    /// distance of its middle from the middle of the map
    r: f64,
}
impl Stretch<'_> {
    fn len(&self) -> f64 {
        self.to - self.from
    }
    /// The point s metres along the street and `lat` metres to the right of its centre line, and the direction there.
    fn side(&self, s: f64, lat: f64) -> (P3, P2) {
        let (p, h) = (self.e.spot(s), self.e.heading(s));
        ([p[0] - h[1] * lat, p[1], p[2] + h[0] * lat], h)
    }
}
/// The first of the spots `step` metres apart that are counted from the start of a grid line.
fn first(offset: f64, step: f64) -> f64 {
    (offset % step + step) % step
}

impl Crew<'_> {
    /// Signals at the stop lines on the driver's right, with an arm over the lanes, and small posts on the other side
    /// of the crossings.
    pub fn signals(&mut self) {
        let net = self.site.net;
        for (j, junction) in net.junctions.iter().enumerate() {
            if junction.sig && junction.r <= 1900.0 {
                junction.arms.iter().for_each(|&a| self.signals_at(j, &net.arms[a]));
            }
        }
    }
    fn signals_at(&mut self, j: usize, arm: &Arm) {
        let net = self.site.net;
        let junction = &net.junctions[j];
        let zebra = arm.z.map(|z| &net.zebras[z]);
        let (go, end) = zebra.map_or((0.0, 0.0), |z| {
            let green = if z.g != 0 { junction.ga } else { junction.gb };
            (clamp(green + 3.4 - (2.0 * z.half + 2.3) / 1.65, 4.0, green), green)
        });
        let from = if arm.g != 0 { 0.0 } else { junction.ga + AMBER + CLEAR };
        let signal = Signal { j, g: arm.g as usize, from, go, end };

        // the first free spot, d metres from the junction and `lat` metres to the right of the line that leads away
        let mut stand = |kind, d: f64, lat: f64, turn: f64, size: f64| {
            const TRIES: [P2; 7] =
                [[0.0, 0.0], [0.9, 0.0], [1.8, 0.0], [0.0, 0.6], [1.2, 0.8], [2.8, 0.4], [-0.9, 0.3]];
            for [u, v] in TRIES {
                let ((q, h), lat) = (net.at(arm.edge, arm.end, d + u), lat + sign(lat) * v);
                let p = [q[0] - h[1] * lat, q[1], q[2] + h[0] * lat];
                if !self.site.shaded(p, 0.8) && !self.site.built(p) && !self.site.driven(p, 1.55) {
                    let h = [h[0], 0.0, h[1]].map(|v| v * turn);
                    return self.add(kind, Prop { more: Some(signal), ..Prop::new(p, h, size) });
                }
            }
        };
        let (w, kerb) = (arm.w, arm.w + 0.85);
        let enters = !net.edges[arm.edge].lanes[1 - arm.end].is_empty();
        if enters {
            stand(
                if w > 9.0 { PropKind::LongMast } else { PropKind::Mast },
                arm.ds + arm.k * -kerb * 0.9 - 0.2,
                -kerb,
                1.0,
                1.0,
            );
        }
        if let (Some(_), Some([z0, z1]), false) = (zebra, arm.zebra, arm.plain) {
            let middle = (z0 + z1) / 2.0;
            stand(PropKind::Stand, middle + arm.k * w + if enters { 1.9 } else { 0.0 }, kerb, -1.0, 1.1);
            if !enters {
                stand(PropKind::Stand, middle - arm.k * w, -kerb, 1.0, 1.1);
            }
        }
    }

    /// Lamps, parked cars and bus stops.
    pub fn along_streets(&mut self) {
        let net = self.site.net;
        for e in &net.edges {
            let r = radius(e.mid[0], e.mid[2]);
            if r > 1600.0 || e.trucks {
                continue;
            }
            let start = |arm: Option<usize>| arm.map_or(0.0, |a| net.arms[a].ds);
            let (from, to) = if e.ring { (0.0, e.len) } else { (start(e.ja), e.len - start(e.jb)) };
            let road = Stretch { e, from, to, r };
            if !e.brick {
                self.lamps(&road);
            } else if !e.deck && e.w < 6.0 {
                self.lane_lights(&road);
            }
            let plain = !e.brick && !e.deck && !e.av && e.one == 0;
            if plain && (6.0..8.0).contains(&e.w) && r < 1500.0 && road.len() > 20.0 {
                self.parked_cars(&road);
            }
            if e.av && !e.deck && !e.ring && road.len() > 62.0 && r < 1450.0 {
                self.bus_stops(&road);
            }
        }
    }
    /// Lamps where the light falls on the road at night.
    fn lamps(&mut self, road: &Stretch) {
        const STEP: f64 = 26.0;
        let e = road.e;
        let (out, foot) = if e.deck { (-0.1, 0.34) } else { (0.6, 0.32) };
        let size = if e.w > 9.0 || e.quay { 1.0 } else { 0.78 };
        for s in every(first(13.0 - e.u0, STEP), road.to - 3.0, STEP).filter(|&s| s >= road.from + 3.0) {
            let odd = round(s / STEP) % 2.0 != 0.0;
            let kind = if e.av && !e.deck && odd && road.r < 1100.0 { PropKind::Banner } else { PropKind::Lamp };
            for k in [-1.0, 1.0] {
                let free = |p: P3| !self.site.shaded(p, 1.7) && !self.site.built(p);
                let mut tries = [0.0, 2.4, -2.4, 3.8, -3.8].iter().map(|o| road.side(s + o, k * (e.w + out)));
                if let Some(([x, y, z], h)) = tries.find(|&(p, _)| free(p)) {
                    self.add(kind, Prop::new([x, y + foot, z], [h[1] * k, 0.0, -h[0] * k], size));
                }
            }
        }
    }
    /// Over a lane between houses hangs a lantern on a wire; elsewhere there are posts.
    fn lane_lights(&mut self, road: &Stretch) {
        const STEP: f64 = 21.0;
        let e = road.e;
        for s in every(first(10.5 - e.u0, STEP), e.len - 6.0, STEP).filter(|&s| s > 6.0) {
            let h = e.heading(s);
            let house = |k: f64| [1.4, 3.6, 5.8].iter().any(|o| self.site.built(road.side(s, k * (e.w + o)).0));
            if e.one == 0 && house(1.0) && house(-1.0) {
                self.add(PropKind::Lantern, Prop::new(e.spot(s), [h[0], 0.0, h[1]], (e.w + 1.6) / 4.2));
                continue;
            }
            for k in [-1.0, 1.0] {
                let free = |&p: &P3| {
                    let [x, y, z] = p;
                    !self.site.built(p)
                        && !self.site.shaded(p, 1.1)
                        && !self.site.driven(p, 1.5)
                        && self.site.ways.nearest([x, y + 0.05, z], 0.75, None).is_none()
                };
                let mut tries = [0.0, 2.2, -2.2].iter().map(|o| road.side(s + o, k * (e.w + 0.35)).0);
                if let Some(p) = tries.find(free) {
                    self.add(PropKind::Post, Prop::new(p, [h[1] * k, 0.0, -h[0] * k], 1.15));
                }
            }
        }
    }
    /// Cars that face the way their side of the street drives.
    fn parked_cars(&mut self, road: &Stretch) {
        let (e, mid) = (road.e, road.e.mid);
        let share = 0.3 + 0.55 * self.cx.dens(mid[0], mid[2]);
        for k in [-1.0, 1.0] {
            let end = |s: f64| road.side(s, k * (e.w - 1.15)).0;
            let mut s = road.from + 5.2;
            while s < road.to - 5.0 {
                if self.rng.chance(share) {
                    self.park(end(s - 1.6), end(s + 1.6), k);
                } else {
                    s += self.rng.range(0.0, 4.0);
                }
                s += self.rng.range(6.3, 6.9);
            }
        }
    }
    /// Parks a vehicle between two points if there is room. It heads for b if k is 1, or for a if k is -1.
    fn park(&mut self, a: P3, b: P3, k: f64) {
        let q = self.rng.next();
        let in_way = |t: &f64| self.site.driven([lerp(a[0], b[0], *t), a[1], lerp(a[2], b[2], *t)], 2.15);
        if self.site.built(a) || self.site.built(b) || [-0.15, 0.5, 1.15].iter().any(in_way) {
            return;
        }
        let turned = if self.rng.chance(0.04) { -1.0 } else { 1.0 };
        let (kind, col) = match q {
            ..0.52 => (PropKind::Saloon, self.rng.pick(CARS)),
            ..0.9 => (PropKind::Estate, self.rng.pick(CARS)),
            _ => (PropKind::Van, self.rng.pick(&VANS)),
        };
        let p = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 + 0.01, (a[2] + b[2]) / 2.0];
        let h = std::array::from_fn(|i| (b[i] - a[i]) * k * turned);
        // in some bends the paving of a promenade reaches into the road
        let ways = self.site.ways;
        let near = ways.nearest([p[0], p[1] + 0.3, p[2]], 2.75, None);
        if near.is_none_or(|n| n.d >= ways.w[n.w].w + 1.25) {
            self.add(kind, Prop { col: Some(col), ..Prop::new(p, h, 1.0) });
        }
    }
    /// Bus stops on the avenues, a little way after the junction.
    fn bus_stops(&mut self, road: &Stretch) {
        let e = road.e;
        for (lanes, k) in e.lanes.iter().zip([1.0, -1.0]) {
            let Some(&lane) = lanes.last() else { continue };
            if !self.rng.chance(0.6) {
                continue;
            }
            let at = |s: f64| road.side(s, k * (e.w + 1.35));
            let place = |o: f64| if k > 0.0 { road.from + o } else { road.to - o };
            let free = |o: &f64| {
                let s = place(*o);
                ![-1.8, 0.0, 1.8].iter().any(|t| self.site.shaded(at(s + t).0, 2.3))
                    && !self.site.shaded(at(s + 3.0 * k).0, 1.4)
            };
            if let Some(o) = every(24.0, 44.0, 2.0).find(free) {
                let ([x, y, z], h) = at(place(o));
                self.bus_stop([x, y + 0.32, z], [h[1] * k, -h[0] * k]);
                self.stops[lane] = (o + 5.0) as f32;
            }
        }
    }
    /// A shelter that faces the road in direction f, and people who wait.
    fn bus_stop(&mut self, p: P3, f: P2) {
        self.add(PropKind::Stop, Prop::new(p, [f[0], 0.0, f[1]], 1.08));
        for i in 0..self.rng.int(1, 5) {
            let (t, sits) = (self.rng.range(-1.7, 1.7), i < 2);
            let (x, h) = if sits {
                (-0.3, f)
            } else {
                let x = self.rng.range(0.1, 0.55);
                let (a, b) = (self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
                (x, unit([0.0, 0.0], [f[0] + f[1] * a, f[1] - f[0] * b]))
            };
            self.stay([p[0] + f[0] * x - f[1] * t, p[1], p[2] + f[1] * x + f[0] * t], h, sits);
        }
    }
}
