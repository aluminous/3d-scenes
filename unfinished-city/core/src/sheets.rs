//! Where the draughtsman sets up the board. Each sheet has a light of its own and a camera that moves with time. Some are a slow
//! move from one viewpoint to another; others join the long flight down the canyon, which never ends because the city repeats.
use crate::{
    city::{Deck, Site},
    math::*,
    plan::*,
};

pub struct Sheet {
    pub name: &'static str,
    /// Bearing and height of the sun.
    pub sun: P2,
    /// Seconds before the next one takes its place.
    pub stay: f64,
    /// Its camera joins the long flight.
    pub flies: bool,
}
const fn sheet(name: &'static str, sun: P2, stay: f64, flies: bool) -> Sheet {
    Sheet { name, sun, stay, flies }
}
pub const SHEETS: [Sheet; 9] = [
    sheet("The unfinished span", [-1.2, 0.7], 60.0, false),
    sheet("The gate", [2.4, 0.6], 62.0, true),
    sheet("The great stair", [-1.0, 0.6], 44.0, false),
    sheet("Hanging quarter", [2.6, 0.6], 44.0, false),
    sheet("Low water", [-1.0, 0.6], 40.0, false),
    sheet("Terminus", [1.6, 0.5], 60.0, true),
    sheet("The falls", [2.6, 0.6], 56.0, false),
    sheet("Rooftops", [-1.5, 0.65], 56.0, false),
    sheet("The spar", [-2.2, 0.8], 60.0, true),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub p: V3,
    pub yaw: f64,
    pub pitch: f64,
    pub fov: f64,
}
impl Camera {
    /// Close enough to this one to give the same picture.
    pub fn like(&self, b: &Camera) -> bool {
        let turned = (self.yaw - b.yaw).abs().max((self.pitch - b.pitch).abs()).max((self.fov - b.fov).abs());
        dist(self.p, b.p) < 1e-3 && turned < 1e-5
    }
    fn mix(self, b: Camera, k: f64) -> Camera {
        let f = |a, b| lerp(a, b, k);
        Camera { p: mix(self.p, b.p, k), yaw: f(self.yaw, b.yaw), pitch: f(self.pitch, b.pitch), fov: f(self.fov, b.fov) }
    }
}

/// Something the long flight turns to look at: where, from how far ahead to how close, how hard.
struct Sight {
    p: V3,
    close: f64,
    far: f64,
    pull: f64,
}

/// All that the cameras need to know about the city.
pub struct Tour {
    sights: [Sight; 7],
    span: Deck,
    approach: Deck,
    rail: fn(f64) -> f64,
}

/// Metres covered after t seconds, gathering speed from v0 to v1 over so many seconds.
fn gone(t: f64, v0: f64, v1: f64, over: f64) -> f64 {
    if t < over {
        v0 * t + (v1 - v0) * t * t / (2.0 * over)
    } else {
        (v0 + v1) * over / 2.0 + v1 * (t - over)
    }
}
/// From one viewpoint to another: already moving when the sheet opens, and never quite at rest.
fn dolly(a: Camera, b: Camera, over: f64, t: f64) -> Camera {
    let left = (1.0 - t / over).max(0.0);
    a.mix(b, 1.0 - left.powf(1.7) * 0.97 - 0.03 * left)
}
/// The clear way through the canyon: over the banners and through the ring, under one bridge, between the threads of a waterfall,
/// over one train.
fn clear(z: f64) -> V3 {
    let up = 50.0 * hump(z, [1165.0, 1290.0, 1420.0, 1640.0]) - 15.0 * hump(z, [2250.0, 2360.0, 2430.0, 2540.0])
        + 11.0 * hump(z, [3470.0, 3560.0, 3620.0, 3720.0]);
    [way_x(z) - 16.5 * hump(z, [2730.0, 2840.0, 2870.0, 2980.0]), way_y(z) + up, z]
}
/// Rises to 1 between two places in the canyon, and falls to 0 between two others.
fn hump(z: f64, [a, b, c, d]: [f64; 4]) -> f64 {
    ease(a, b, wrap(z, P)) * (1.0 - ease(c, d, wrap(z, P)))
}
/// How far the eye of a sheet may lean sideways, and up or down, as a share of the farthest that it ever does.
pub fn room(sheet: usize, z: f64) -> P2 {
    let past = |a, b| lerp(0.15, 1.0, ease(a, b, z));
    let between = 1.0 - 0.5 * hump(z, [2760.0, 2840.0, 2870.0, 2950.0]);
    match sheet {
        // first down among the crowd
        1 => [past(1141.0, 1280.0) * between, past(1141.0, 1280.0)],
        // first close under the clocks of the station
        5 => [between, past(2170.0, 2290.0)],
        // close beside a bridge
        6 => [0.7, 1.0],
        8 => [between, 1.0],
        _ => [1.0; 2],
    }
}
/// A viewpoint given by how far along the canyon, how far across, how high.
fn stand(z: f64, s: f64, y: f64, yaw: f64, pitch: f64, fov: f64) -> Camera {
    Camera { p: [gx(z) + s * gw(z), y, z], yaw: (gx(z + 260.0) - gx(z)).atan2(260.0) + yaw, pitch, fov }
}

impl Tour {
    pub fn new(site: Site) -> Self {
        let sight = |x, y, z, close, far, pull| Sight { p: [x, y, z], close, far, pull };
        let (rail, stairs) = (site.rails[0].x, wall(STAIR_Z + STAIR_W / 2.0, STAIR_SIDE, 90.0).o);
        let [island, s] = ISLANDS[1];
        let sights = [
            sight(gx(GATE_Z), 306.0, GATE_Z, 10.0, 620.0, 0.9),
            sight(rail(TERMINUS_Z[0]), 226.0, TERMINUS_Z[0], 60.0, 420.0, 0.75),
            sight(gx(island) + s * gw(island), 340.0, island, 40.0, 330.0, 0.5),
            sight(gx(FALLS_Z) - 0.36 * gw(FALLS_Z), 330.0, FALLS_Z, 60.0, 420.0, 0.55),
            sight(gx(HANGING_Z), 470.0, HANGING_Z, 90.0, 330.0, 0.6),
            sight(stairs[0], 270.0, stairs[2], 40.0, 420.0, 0.62),
            sight(gx(520.0), 640.0, 520.0, 120.0, 620.0, 0.55),
        ];
        Tour { sights, span: site.span, approach: site.approach, rail }
    }

    /// Where the camera of a sheet is after t seconds.
    pub fn pose(&self, sheet: usize, t: f64) -> Camera {
        match sheet {
            0 => self.along_the_span(t),
            1 => self.through_the_gate(t),
            2 => dolly(self.stair(20.0, 148.0, 70.0, -0.1, 0.4), self.stair(6.0, 232.0, 34.0, -0.02, 0.3), 60.0, t),
            3 => dolly(stand(2900.0, 0.1, 420.0, 0.0, 0.25, 1.1), stand(2990.0, 0.02, 452.0, 0.0, 0.2, 1.1), 60.0, t),
            4 => dolly(stand(3000.0, 0.0, 52.0, 0.1, 0.05, 1.05), stand(3064.0, 0.04, 48.0, 0.06, 0.08, 1.05), 60.0, t),
            5 => self.through_the_station(t),
            6 => {
                // down beside the falling water, turning to look back up at it
                let (lip, foot) = (stand(3040.0, 0.1, 532.0, 3.29, -0.02, 1.2), stand(3010.0, 0.12, 176.0, 3.34, 0.36, 1.3));
                lip.mix(foot, 0.12 * (t / 58.0).min(1.0) + 0.88 * smooth(6.0, 64.0, t))
            }
            7 => {
                // from over the whole city down to the height of its roofs
                let (high, roofs) = (stand(1130.0, 0.0, 2120.0, 0.0, -0.31, 1.0), stand(1600.0, 0.0, 1400.0, 0.0, -0.33, 1.0));
                high.mix(roofs, 0.2 * (t / 62.0).min(1.0) + 0.8 * smooth(4.0, 66.0, t))
            }
            _ => self.flight(120.0 + gone(t, 3.0, 15.0, 16.0)),
        }
    }

    /// Flying along the canyon, glancing at whatever is worth it.
    fn flight(&self, z: f64) -> Camera {
        let (p, q) = (clear(z), clear(z + 170.0));
        let mut d = norm([q[0] - p[0], (q[1] - p[1]) * 0.55, 170.0]);
        for s in &self.sights {
            let ahead = wrap(s.p[2] - z + P / 2.0, P) - P / 2.0;
            if ahead < s.close || ahead > s.far {
                continue;
            }
            let k = s.pull * smooth(s.far, s.far * 0.6, ahead) * smooth(s.close, s.close + 110.0, ahead);
            d = norm(mix(d, norm([s.p[0] - p[0], s.p[1] - p[1], ahead]), k));
        }
        Camera { p, yaw: d[0].atan2(d[2]), pitch: clamp(d[1], -1.0, 1.0).asin(), fov: 1.02 }
    }
    /// Out along the span, past its end, and on over the city.
    fn along_the_span(&self, t: f64) -> Camera {
        let t = if t < 150.0 { t } else { 190.0 - 40.0 * ((150.0 - t) / 40.0).exp() }; // rests before the first tower in the way
        let m = gone((t - 12.0).max(0.0), 0.0, 10.0, 30.0) + t * 0.35;
        let s = 0.8 + m / self.span.len;
        let (k, over) = (ease(0.86, 1.7, s), (s - 1.0).max(0.0) * self.span.len);
        let p = self.span.at(s.min(1.0), lerp(30.0, 15.0, k), 0.0);
        let y = 1264.0 + lerp(0.0, -4.0, k) - 30.0 * ease(1.4, 3.4, s);
        let (yaw, pitch) = (lerp(-0.55, -0.02, k), lerp(-0.28, -0.32, k));
        Camera { p: [p[0] + (-0.06_f64).sin() * over, y, p[2] + (-0.06_f64).cos() * over], yaw, pitch, fov: 1.1 }
    }
    /// Among the crowd, then up over their heads and through the ring.
    fn through_the_gate(&self, t: f64) -> Camera {
        let (d, gate) = (&self.approach, GATE_Z);
        let (e, a, b) = (d.at(0.022, 0.8, 2.5), d.at(0.022, 0.8, 0.0), d.at(0.122, 0.8, 0.0));
        let fall = (b[1] - a[1]) / (b[2] - a[2]);
        let z = e[2] + gone(t, 0.35, 0.9, 12.0) + gone((t - 9.0).max(0.0), 0.0, 14.0, 14.0);
        let x = lerp(e[0], gx(gate) + 8.0, (z - e[2]) / (gate - e[2]));
        let y = lerp(e[1] + fall * (z - e[2]).min(60.0), 298.0, ease(8.0, 25.0, t));
        let yaw = (gx(gate) - e[0]).atan2(gate - e[2]);
        let walk = Camera { p: [x, y, z], yaw, pitch: lerp(0.09, -0.07, ease(9.0, 24.0, t)), fov: 1.08 };
        if z < 1330.0 {
            walk
        } else {
            walk.mix(self.flight(z), ease(1330.0, 1600.0, z))
        }
    }
    /// Into the station with the trains, and out of the other end.
    fn through_the_station(&self, t: f64) -> Camera {
        let (rail, z) = (self.rail, 1888.0 + gone(t, 1.6, 9.0, 14.0));
        let k = ease(1888.0, 1952.0, z);
        let p = [lerp(gx(z) - 0.45 * gw(z), rail(z), k), lerp(232.0, 226.0, k), z];
        let yaw = (rail(z + 90.0) - rail(z)).atan2(90.0) - 0.02 * (1.0 - k);
        let ride = Camera { p, yaw, pitch: -0.02, fov: lerp(1.0, 1.1, k) };
        if z < 2172.0 {
            ride
        } else {
            ride.mix(self.flight(z), ease(2172.0, 2290.0, z))
        }
    }
    /// A viewpoint measured from the foot of the great stair, facing it.
    fn stair(&self, x: f64, y: f64, z: f64, yaw: f64, pitch: f64) -> Camera {
        let f = wall(STAIR_Z + STAIR_W / 2.0, STAIR_SIDE, 4.0);
        Camera { p: f.at(x, y, z), yaw: f.yaw + PI + yaw, pitch, fov: 1.2 }
    }
}
