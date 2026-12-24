//! The shape of the land: valley floors, the mountains that rise from their edges, and all that is cut into them.

use std::cell;

use super::*;

/// Valley floors along their middle lines: x, z, half the width, height. The main valley climbs from the lake past the
/// town and the dam to a second lake.
const VALLEY: [[f64; 4]; 13] = [
    [0.0, 430.0, 660.0, 3.0],
    [20.0, 40.0, 600.0, 4.0],
    [85.0, -250.0, 490.0, 6.0],
    [90.0, -480.0, 350.0, 8.0],
    [10.0, -800.0, 290.0, 12.0],
    [-110.0, -1090.0, 230.0, 20.0],
    [-140.0, -1400.0, 140.0, 40.0],
    [-165.0, -1640.0, 74.0, 60.0],
    [-175.0, -1730.0, 74.0, 62.0],
    [-215.0, -1960.0, 200.0, 100.0],
    [-240.0, -2400.0, 330.0, 100.0],
    [-160.0, -2900.0, 250.0, 125.0],
    [-60.0, -3300.0, 120.0, 220.0],
];
const LAKE_BED: [[f64; 4]; 9] = [
    [-3400.0, 1350.0, 250.0, 2.0],
    [-2600.0, 1300.0, 440.0, 2.0],
    [-1700.0, 1230.0, 500.0, 2.0],
    [-900.0, 1180.0, 690.0, 2.0],
    [0.0, 1250.0, 860.0, 2.0],
    [900.0, 1180.0, 770.0, 2.0],
    [1800.0, 1160.0, 590.0, 2.0],
    [2600.0, 1130.0, 480.0, 2.0],
    [3600.0, 1150.0, 300.0, 2.0],
];
/// The arm of the lake behind the castle, and the strip of land between the two.
const ARM: [[f64; 4]; 3] = [[-920.0, 130.0, 220.0, 2.0], [-1040.0, -80.0, 230.0, 2.0], [-1170.0, -260.0, 160.0, 2.0]];
const STRIP: [[f64; 4]; 3] = [[-690.0, 330.0, 60.0, 3.0], [-690.0, 110.0, 120.0, 4.0], [-660.0, -40.0, 90.0, 6.0]];
/// Summits: x, z, reach, height. The first carries the lookout; the second rises beside the arm of the lake.
const PEAKS: [[f64; 4]; 11] = [
    [985.0, -565.0, 640.0, 450.0],
    [-1420.0, 230.0, 340.0, 215.0],
    [-1330.0, -950.0, 900.0, 600.0],
    [-260.0, -3500.0, 1500.0, 1160.0],
    [980.0, -2650.0, 1250.0, 930.0],
    [-1560.0, -2250.0, 1200.0, 900.0],
    [1900.0, -1500.0, 1050.0, 800.0],
    [-2450.0, -1000.0, 1100.0, 780.0],
    [2650.0, -400.0, 900.0, 620.0],
    [-2500.0, -3500.0, 1500.0, 1080.0],
    [2300.0, -3600.0, 1600.0, 1100.0],
];
pub const SUMMIT: P2 = [PEAKS[0][0], PEAKS[0][1]];
/// Points of the shore: x, z, and how far each may be shifted at random. First east of the river's mouth, then west of
/// it round the arm of the lake, then along the far side.
const EAST: [P3; 11] = [
    [3300.0, 900.0, 0.0],
    [2700.0, 760.0, 0.0],
    [2100.0, 600.0, 30.0],
    [1680.0, 640.0, 30.0],
    [1360.0, 500.0, 30.0],
    [1130.0, 390.0, 30.0],
    [900.0, 350.0, 30.0],
    [680.0, 400.0, 30.0],
    [440.0, 452.0, 30.0],
    [230.0, 462.0, 30.0],
    [90.0, 446.0, 0.0],
];
const WEST: [P3; 20] = [
    [-95.0, 446.0, 0.0],
    [-260.0, 458.0, 30.0],
    [-430.0, 446.0, 30.0],
    [-570.0, 392.0, 30.0],
    [-690.0, 280.0, 30.0],
    [-752.0, 110.0, 0.0],
    [-890.0, -90.0, 0.0],
    [-1010.0, -290.0, 0.0],
    [-1150.0, -410.0, 30.0],
    [-1290.0, -370.0, 30.0],
    [-1310.0, -210.0, 0.0],
    [-1210.0, -30.0, 0.0],
    [-1130.0, 140.0, 0.0],
    [-1100.0, 330.0, 0.0],
    [-1130.0, 520.0, 30.0],
    [-1290.0, 690.0, 30.0],
    [-1620.0, 780.0, 30.0],
    [-2100.0, 730.0, 30.0],
    [-2700.0, 860.0, 0.0],
    [-3300.0, 1100.0, 0.0],
];
const SOUTH: [P3; 11] = [
    [-3300.0, 1560.0, 0.0],
    [-2600.0, 1760.0, 30.0],
    [-1750.0, 1740.0, 30.0],
    [-1100.0, 1890.0, 30.0],
    [-600.0, 2120.0, 30.0],
    [0.0, 2230.0, 30.0],
    [600.0, 2160.0, 30.0],
    [1200.0, 1950.0, 30.0],
    [1800.0, 1770.0, 30.0],
    [2400.0, 1680.0, 30.0],
    [3300.0, 1480.0, 0.0],
];
/// Where the river comes out of its gorge.
pub const SPRING: P2 = [VALLEY[6][0], -1418.0];
/// Height of the castle rock.
pub const ROCK: f64 = 150.0;
/// A road lies on a shelf in the slope that ends this far from its middle.
pub const SHELF: f64 = 32.0;

/// The smaller of two numbers, with a soft change from one to the other.
fn soft_min(a: f64, b: f64, k: f64) -> f64 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    lerp(b, a, h) - k * h * (1.0 - h)
}

/// A summit, longer in the direction `u` than across it.
struct Peak {
    c: P2,
    reach: f64,
    h: f64,
    u: P2,
}

/// The land as it was before anyone built roads.
pub struct Massif {
    /// phase of all noise
    ph: f64,
    /// stretches of valley floor: x, z, half the width and height at both ends
    floors: Vec<[[f64; 4]; 2]>,
    peaks: Vec<Peak>,
    /// middle of the castle rock; it moves to the block that the castle gets
    pub rock: cell::Cell<P2>,
    /// the ledge of the waterfall: a runs with the stream
    pub lip: Axes,
    /// the dam: a runs along it, b down the valley
    pub dam: Axes,
}
impl Massif {
    /// How far a spot is from the edge of the valley floor, less than 0 on the floor itself, and how high the floor is.
    pub fn floor(&self, x: f64, z: f64) -> (f64, f64) {
        let mut near = (1e9, 0.0);
        for [a, b] in &self.floors {
            let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
            let t = clamp(((x - a[0]) * ex + (z - a[1]) * ez) / (ex * ex + ez * ez), 0.0, 1.0);
            let (dx, dz, wide) = (x - a[0] - ex * t, z - a[1] - ez * t, lerp(a[2], b[2], t));
            // no root for a stretch that is further away than the nearest so far
            let most = near.0 + wide;
            if dx * dx + dz * dz > 1.000001 * most * most {
                continue;
            }
            let d = hypot(dx, dz) - wide;
            if d < near.0 {
                near = (d, lerp(a[3], b[3], t));
            }
        }
        near
    }
    fn height(&self, x: f64, z: f64) -> f64 {
        let h = self.slopes(x, z);
        let h = self.castle_rock(x, z, h);
        let h = self.ledge(x, z, h);
        self.gorge(x, z, h)
    }
    /// Valley floors, and the slopes and crests above them.
    fn slopes(&self, x: f64, z: f64) -> f64 {
        let ph = self.ph;
        let (q, floor) = self.floor(x, z);
        let wavy = 4.0 * (noise2(x / 210.0 + ph, z / 210.0) - 0.5);
        let h = floor * smooth(700.0, 80.0, q) + wavy * smooth(-120.0, 40.0, q);
        if q <= 0.0 {
            return h;
        }
        let steep = 0.36 + 0.62 * ridged(x / 640.0 + ph, z / 640.0 - ph, 4);
        let crest = pow(ridged(x / 1750.0 + ph, z / 1750.0 + 4.0, 5), 1.5);
        let top = 180.0 + 230.0 * smooth(0.0, 900.0, q) + 950.0 * crest * smooth(40.0, 1500.0, q);
        let mut rise = soft_min(q * steep, top, 50.0);
        let summit = self.summits(x, z);
        if summit > 0.0 {
            rise = -soft_min(-rise, -summit, 40.0);
        }
        // lower beyond the lake, so that the view stays open
        h + rise.min(q * 1.15) * lerp(1.0, 0.5, smooth(1700.0, 2600.0, z))
    }
    /// The highest summit at a spot, with ribs that run down from its top.
    fn summits(&self, x: f64, z: f64) -> f64 {
        let ph = self.ph;
        let mut top = 0.0f64;
        for p in &self.peaks {
            let (dx, dz, [c, s]) = (x - p.c[0], z - p.c[1], p.u);
            if dx.abs().max(dz.abs()) * 0.79 > p.reach {
                continue;
            }
            let e = hypot((dx * c + dz * s) * 0.8, (dz * c - dx * s) * 1.3);
            if e >= p.reach {
                continue;
            }
            let ribs = sin(2.5 * atan2(dz, dx) + p.c[0] + 2.6 * noise2(x / 170.0, z / 170.0)).abs();
            let rough = 0.72 + 0.44 * ridged(x / 520.0 - ph, z / 520.0 + ph, 4);
            let h = p.h
                * pow(1.0 - e / p.reach, 1.1)
                * (1.0 - 0.34 * smooth(10.0, 130.0, e) * ribs)
                * lerp(0.98, rough, smooth(0.0, 0.2, e / p.reach));
            let grain = 34.0 * (noise2(x / 58.0, z / 58.0) - 0.5);
            top = top.max(h + grain * smooth(24.0, 90.0, e) * smooth(0.0, 90.0, top));
        }
        top
    }
    fn castle_rock(&self, x: f64, z: f64, h: f64) -> f64 {
        let [cx, cz] = self.rock.get();
        let e = hypot(x - cx, z - cz);
        if e >= 250.0 {
            return h;
        }
        h.max(ROCK * (1.0 - smooth(112.0, 226.0, e + 26.0 * (noise2(x / 34.0, z / 34.0) - 0.5))))
    }
    /// The step in the slope over which the stream falls. The cliff beside the fall is cut into ribs and gullies.
    fn ledge(&self, x: f64, z: f64, mut h: f64) -> f64 {
        let ([a, b], ph) = (self.lip.local(x, z), self.ph);
        let e = b.abs();
        if a > -430.0 && a < 470.0 && e < 175.0 {
            let bed = if a < 0.0 {
                235.0 - a * 0.25 + 0.5 * (e - 16.0).max(0.0)
            } else {
                lerp(235.0, 74.0, smooth(0.0, 58.0, a)) - (a - 58.0).max(0.0) * 0.16 + 0.3 * (e - 50.0).max(0.0)
            };
            let end = if a < 0.0 { 1.0 - smooth(240.0, 425.0, -a) } else { 1.0 - smooth(320.0, 465.0, a) };
            h = lerp(h, bed, (1.0 - smooth(70.0, 172.0, e)) * end);
        }
        if a > -90.0 && a < 230.0 && e < 430.0 {
            let near =
                smooth(-90.0, -4.0, a) * smooth(230.0, 100.0, a) * smooth(430.0, 260.0, e) * smooth(17.0, 56.0, e);
            let ribs = 34.0 * (0.55 - (2.0 * noise2(b / 33.0 + 5.0, a / 170.0 + ph) - 1.0).abs());
            h += near * (ribs + 12.0 * (noise2(b / 19.0 + ph, a / 44.0) - 0.5));
        }
        h
    }
    /// The narrow place that the dam closes.
    fn gorge(&self, x: f64, z: f64, h: f64) -> f64 {
        let [a, b] = self.dam.local(x, z);
        let e = (b + 20.0).abs();
        if e >= 190.0 || a.abs() >= 420.0 {
            return h;
        }
        let wall = lerp(60.0, 100.0, smooth(-60.0, -160.0, b)) + 1.05 * (a.abs() - 62.0).max(0.0);
        lerp(h, h.max(wall), 1.0 - smooth(80.0, 188.0, e))
    }
}

/// The land with its waters, and with the shelves that carry two mountain roads.
pub struct Relief {
    pub massif: Massif,
    /// middle line of the river, from the lake up to its spring
    river: Path,
    /// outline of the lake and of the river
    pub lake: Vec<P2>,
    /// foot of the pass road: a runs along the wall that it climbs, b out into the valley
    pub wall: Axes,
    /// the pass road, and the quiet road to the dam
    pub pass: Line,
    pub glen: Line,
    shelves: [NearLine; 2],
}
impl Relief {
    pub fn make(rng: &mut Rng, tuned: bool, ph: f64) -> Self {
        let mut valley = VALLEY;
        for v in &mut valley[1..6] {
            v[0] += shift(rng, tuned, 38.0);
        }
        let axis: Vec<P2> = valley[..7].iter().map(|v| [v[0], v[1]]).collect();
        let river = curve2(&axis, false, 62.0);
        let lake = outline(rng, tuned, &river);
        let massif = Massif {
            ph,
            floors: [&valley[..], &LAKE_BED, &ARM, &STRIP]
                .iter()
                .flat_map(|line| line.windows(2).map(|w| [w[0], w[1]]))
                .collect(),
            peaks: PEAKS.iter().enumerate().map(|(i, p)| Peak::new(*p, rng, tuned || i < 2)).collect(),
            rock: cell::Cell::new([-745.0, -235.0]),
            lip: Axes::new([-640.0, -1330.0], unit([0.0; 2], [0.62, 0.785])),
            dam: Axes::new([-170.0, -1680.0], unit([0.0; 2], [0.992, -0.124])),
        };
        let wall = Axes::new([-322.0, -366.0], unit([0.0; 2], [0.52, -0.854]));
        let pass = Rc::new(hairpins(&wall, |x, z| massif.height(x, z)));
        let glen = Rc::new(Path::smooth(
            &[
                [168.0, 9.0, -590.0],
                [valley[4][0] + 112.0, 14.0, -800.0],
                [valley[5][0] + 118.0, 21.0, -1060.0],
                [valley[5][0] + 108.0, 34.0, -1290.0],
                [-48.0, 50.0, -1470.0],
                [-70.0, 60.0, -1590.0],
            ],
            false,
            10.0,
        ));
        let shelves = [NearLine::new(&pass, SHELF), NearLine::new(&glen, SHELF)];
        Self { massif, river, lake, wall, pass, glen, shelves }
    }
    /// Height of the ground, for roads and for everything else.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        let mut h = self.massif.height(x, z);
        for (d, y, _) in self.shelves.iter().filter_map(|s| s.at(x, z)) {
            h = lerp(y - 1.5, h, smooth(13.0, 31.0, d));
        }
        h
    }
    /// The upper end of the pass road, where an inn stands.
    pub fn inn(&self) -> P3 {
        self.pass.p[self.pass.p.len() - 1]
    }
    /// 0 on the shelf of a road, 1 away from it.
    pub fn firm(&self, x: f64, z: f64) -> f64 {
        self.shelves.iter().filter_map(|s| s.at(x, z)).fold(1.0, |f, (d, ..)| f.min(smooth(13.0, 31.0, d)))
    }
    /// Whether a road runs within `reach` metres; beyond `SHELF` nothing is known.
    pub fn near_road(&self, x: f64, z: f64, reach: f64) -> bool {
        self.shelves.iter().filter_map(|s| s.at(x, z)).any(|(d, ..)| d < reach)
    }
    /// x of the river at the latitude z.
    pub fn river_x(&self, z: f64) -> f64 {
        let mut near = (1e9, 0.0);
        for p in &self.river.p {
            if (p[2] - z).abs() < near.0 {
                near = ((p[2] - z).abs(), p[0]);
            }
        }
        near.1
    }
    /// 1 for the beach, 0 for the quays of the town and of the river, 2 for rocks.
    pub fn shore_kind(&self, x: f64, z: f64) -> Coast {
        if x > 755.0 && x < 1240.0 && z > 290.0 && z < 480.0 {
            return Coast::Beach;
        }
        let lakefront = x > -800.0 && x < 725.0 && z > -20.0 && z < 480.0;
        let river = z <= -20.0 && z > -585.0 && (x - self.river_x(z)).abs() < 90.0;
        if lakefront || river {
            Coast::Low
        } else {
            Coast::Cliff
        }
    }
    /// Whether the town may spread to a spot: the top of the castle rock, and the valley floor between lake and gorge.
    pub fn in_town(&self, x: f64, z: f64) -> bool {
        let (ph, q) = (self.massif.ph, dist2([x, z], self.massif.rock.get()));
        if q < 150.0 {
            return true;
        }
        let plain = z > -560.0 && z < 480.0 && x > -712.0 && q > 235.0;
        plain
            && self.massif.floor(x, z).0 + 90.0 * noise2(x / 150.0 + ph, z / 150.0) < 18.0
            && self.pass.dist(x, z) > 60.0
    }
}
impl Peak {
    fn new([x, z, reach, h]: [f64; 4], rng: &mut Rng, fixed: bool) -> Self {
        let c = [x + shift(rng, fixed, 160.0), z + shift(rng, fixed, 120.0)];
        let h = if fixed { h } else { h * rng.range(0.85, 1.1) };
        let a = c[0] * 0.0021 + 0.7;
        Self { c, reach, h, u: [cos(a), sin(a)] }
    }
}

/// Outline of the lake, with the river that reaches up the valley.
fn outline(rng: &mut Rng, tuned: bool, river: &Path) -> Vec<P2> {
    let mut shore = |line: &[P3]| -> Vec<P2> {
        let mut move_by = |k: f64| shift(rng, tuned || k == 0.0, k);
        line.iter().map(|&[x, z, k]| [x + move_by(k), z + move_by(k)]).collect()
    };
    let bank = |side: f64| -> Vec<P2> {
        let points = river.p.iter().zip(&river.s).map(|(p, &s)| {
            let (d, w) = (river.dir(s), lerp(34.0, 13.0, s / river.len));
            [p[0] - d[2] * w * side, p[2] + d[0] * w * side]
        });
        points.filter(|p| p[1] < 395.0).collect()
    };
    let (up, down) = (bank(1.0), bank(-1.0).into_iter().rev());
    let mut line = shore(&EAST);
    line.extend(up);
    line.push(SPRING);
    line.extend(down);
    line.extend(shore(&WEST));
    line.extend(shore(&SOUTH));
    line
}
/// The pass road: six legs up the wall of the valley, with a hairpin between each and the next.
fn hairpins(wall: &Axes, ground: impl Fn(f64, f64) -> f64) -> Path {
    const LEGS: usize = 6;
    const WIDE: f64 = 118.0;
    let out = |i: usize| i as f64 * 60.0;
    let mut heights: Vec<f64> = Vec::new();
    for i in 0..LEGS {
        let along = [-90.0, -30.0, 30.0, 90.0].map(|a| wall.at(a, -(34.0 + out(i))));
        let mean = along.iter().fold(0.0, |s, p| s + ground(p[0], p[1])) / 4.0;
        heights.push(match heights.last() {
            Some(y) => clamp(mean, y + 18.0, y + 36.0),
            None => clamp(mean, 18.0, 30.0),
        });
    }
    let mut line = vec![wall.up(-150.0, 22.0, 7.0)];
    for (i, y) in heights.iter().enumerate() {
        let (s, b) = (if i % 2 == 1 { 1.0 } else { -1.0 }, -(26.0 + out(i)));
        for a in [-1.0, -0.45, 0.45, 1.0] {
            line.push(wall.up(a * -s * WIDE, b - (a + 1.0) * 6.0, y + a * 9.0));
        }
        if let Some(next) = heights.get(i + 1) {
            line.push(wall.up(-s * (WIDE + 24.0), b - 34.0, (y + next) / 2.0));
        }
    }
    Path::smooth(&line, false, 8.0)
}
