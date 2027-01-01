//! The shape of the land and what grows where. North is -Z, east +X, one unit is a metre.
//!
//! A gravel track runs from the plain in the south past a lane of poppies and over a green hill. Behind it lie rough pastures at
//! the foot of the first mountain. A stream has cut a wooded valley into that, and at its head falls over the last wall of rock
//! that it has not worn down yet. The track goes up beside the stream as far as the pool.
//!
//! What is computed here for the plants is computed again in `land.wgsl` for the ground, and both have to agree.

use crate::noise::*;
use glam::{Vec2, Vec3, vec2, vec3};
use std::future::Future;

/// Cells along each side of both height maps.
pub const N: usize = 1024;
/// Metres between two heights, near and far.
pub const NEAR_STEP: f32 = 2.0;
pub const FAR_STEP: f32 = 16.0;
/// Half the way across.
pub const NEAR_HALF: f32 = N as f32 * NEAR_STEP * 0.5;
pub const FAR_HALF: f32 = N as f32 * FAR_STEP * 0.5;
/// How far from the track its distance is known.
pub const LANE_FAR: f32 = 60.0;
/// No two neighbouring cells on one side of the track differ that much in their distance from it.
const JUMP: f32 = 8.0;

/// Metres that the track goes up in one at most.
const STEEPEST: f32 = 0.17;
/// The middle of the track from the plain to the waterfall. It comes from farther off: its metres count from where visitors ride.
const TRACK: &[[f32; 2]] = &[
    [58.0, 1070.0],
    [70.0, 970.0],
    [98.0, 870.0],
    [104.0, 780.0],
    [92.0, 700.0],
    [88.0, 640.0],
    [84.0, 560.0],
    [80.0, 480.0],
    [75.0, 400.0],
    [62.0, 332.0],
    [34.0, 274.0],
    [6.0, 226.0],
    [-6.0, 172.0],
    [-10.0, 118.0],
    [5.0, 66.0],
    [11.0, 12.0],
    [-20.0, -38.0],
    [-58.0, -80.0],
    [-78.0, -130.0],
    [-64.0, -182.0],
    [-36.0, -226.0],
    [-32.0, -272.0],
    [-52.0, -320.0],
    [-38.0, -372.0],
    [-6.0, -424.0],
    [28.0, -474.0],
    [50.0, -526.0],
    [58.0, -580.0],
    [70.0, -630.0],
    [98.0, -676.0],
    [114.0, -722.0],
    [112.0, -768.0],
    [118.0, -804.0],
    [120.0, -826.0],
];

/// How many of these points lie before that.
const BEFORE: usize = 4;
/// The trampled place by the pool where the track ends, and how far it is worn all over.
pub const END: Vec2 = vec2(122.6, -829.2);
const END_R: f32 = 3.4;

/// The drive of the farm: from its door straight down the knoll between two rows of cypresses, then round a bend to the track.
/// Where it begins, which way it goes, how far to the bend, the radius of that and how much it turns.
const DRIVE: Vec2 = vec2(-261.64, -106.67);
const DRIVE_WAY: Vec2 = vec2(0.92916, 0.36967);
const DRIVE_LONG: f32 = 156.0;
const DRIVE_BEND: f32 = 65.82;
const DRIVE_TURN: f32 = 1.1817;

/// The stream from the pool under the waterfall: x, z and how high the water stands.
pub const STREAM: &[[f32; 3]] = &[
    [150.0, -860.0, 22.0],
    [146.0, -812.0, 21.4],
    [128.0, -768.0, 19.2],
    [130.0, -716.0, 16.8],
    [115.0, -660.0, 14.0],
    [92.0, -612.0, 11.6],
    [82.0, -560.0, 9.4],
    [102.0, -506.0, 7.6],
    [158.0, -468.0, 6.2],
    [236.0, -440.0, 5.0],
    [316.0, -400.0, 3.6],
    [390.0, -330.0, 1.6],
    [436.0, -230.0, -0.6],
    [470.0, -90.0, -2.0],
    [540.0, 90.0, -3.5],
    [620.0, 300.0, -5.0],
    [760.0, 560.0, -7.0],
    [900.0, 900.0, -9.0],
    [1050.0, 1250.0, -11.0],
];

/// Middle of the pool under the waterfall, at the height of its water.
pub const POOL: Vec3 = vec3(150.0, 22.0, -855.0);
pub const POOL_R: f32 = 30.0;
/// Where the water goes over the edge, and how wide it is there.
pub const LIP: Vec3 = vec3(150.0, 127.0, -882.0);
pub const LIP_WIDE: f32 = 40.0;

/// Foot of the first mountain: x, z, how high it rises.
const FRONT: &[[f32; 3]] = &[
    [-2600.0, -1900.0, 60.0],
    [-1024.0, -1250.0, 120.0],
    [-600.0, -960.0, 135.0],
    [-330.0, -775.0, 150.0],
    [-120.0, -650.0, 160.0],
    [20.0, -590.0, 165.0],
    [150.0, -575.0, 172.0],
    [300.0, -560.0, 185.0],
    [500.0, -480.0, 190.0],
    [800.0, -290.0, 175.0],
    [1100.0, -140.0, 165.0],
    [2600.0, 600.0, 140.0],
];

/// The valley of the stream from its head to where it opens to the pastures: x, z, half the width of its floor, how steep its
/// sides are.
const VALLEY: &[[f32; 4]] = &[
    [149.0, -850.0, 43.0, 0.95],
    [137.0, -812.0, 30.0, 0.95],
    [124.0, -768.0, 23.0, 0.92],
    [125.0, -718.0, 23.0, 0.92],
    [107.0, -666.0, 25.0, 0.88],
    [80.0, -614.0, 27.0, 0.82],
    [69.0, -562.0, 36.0, 0.70],
    [80.0, -512.0, 64.0, 0.50],
    [110.0, -468.0, 110.0, 0.35],
];

/// Rounded hills: x, z, half length along x and z, height, turn.
const HILLS: &[[f32; 6]] = &[
    [-112.0, -258.0, 190.0, 165.0, 35.0, 0.3],
    [-300.0, -90.0, 190.0, 150.0, 21.0, 0.5],
    [-420.0, 230.0, 300.0, 200.0, 17.0, -0.3],
    [215.0, 90.0, 190.0, 260.0, 9.0, 0.2],
    [330.0, -210.0, 150.0, 190.0, 15.0, 0.4],
    [300.0, 430.0, 260.0, 190.0, 11.0, 0.1],
    [-180.0, 520.0, 260.0, 160.0, 8.0, 0.0],
    [-560.0, -420.0, 260.0, 230.0, 34.0, 0.2],
    // the first folds of the mountain
    [-215.0, -545.0, 210.0, 170.0, 40.0, 0.35],
    [330.0, -520.0, 230.0, 150.0, 38.0, -0.25],
    [600.0, -330.0, 240.0, 170.0, 30.0, 0.4],
];

/// A point of the track.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub pos: Vec3,
    /// Which way it goes, level.
    pub dir: Vec2,
}

/// What grows at a place, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cover {
    /// How tall the grass is, in metres.
    pub tall: f32,
    /// A field of ripening wheat.
    pub wheat: f32,
    /// Under trees.
    pub wood: f32,
    /// Bare earth or rock.
    pub bare: f32,
    /// How golden the grass is.
    pub dry: f32,
    pub poppies: f32,
    /// White and yellow flowers.
    pub daisies: f32,
    /// Differs from field to field.
    pub tone: f32,
}

pub struct Land {
    /// Heights at the corners of the cells, row by row from the north-west, near and far.
    pub near: Vec<f32>,
    pub far: Vec<f32>,
    /// Distance from the middle of the track, to the right positive, for the cells of the near map.
    pub lane: Vec<f32>,
    pub cover: Vec<Cover>,
    /// The track, a point to every metre, and how many of them lie before its beginning.
    pub track: Vec<Mark>,
    pub start: f32,
    /// Where the bicycle leans against the rails; the grass is trodden down there.
    pub rest: Vec2,
}

/// A place on a line through points at even steps, by Catmull and Rom.
pub fn curve<const D: usize>(p: &[[f32; D]], i: usize, t: f32) -> [f32; D] {
    let at = |k: isize| p[(i as isize + k).clamp(0, p.len() as isize - 1) as usize];
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    std::array::from_fn(|k| {
        let (a, b, c, d) = (a[k], b[k], c[k], d[k]);
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    })
}

/// The row of a table at `x`, its first column, with rounded steps between the rows.
fn table<const D: usize>(rows: &[[f32; D]], x: f32) -> [f32; D] {
    let i = rows.iter().rposition(|r| r[0] <= x).unwrap_or(0).min(rows.len() - 2);
    let t = ((x - rows[i][0]) / (rows[i + 1][0] - rows[i][0])).clamp(0.0, 1.0);
    std::array::from_fn(|k| mix(rows[i][k], rows[i + 1][k], if k == 1 { t } else { t * t * (3.0 - 2.0 * t) }))
}

/// Distance from a line through points, how far along it (in steps between points), nearest first.
pub fn along<const D: usize>(line: &[[f32; D]], p: Vec2) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    for i in 0..line.len() - 1 {
        let (a, b) = (vec2(line[i][0], line[i][1]), vec2(line[i + 1][0], line[i + 1][1]));
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        let d = p.distance(a + (b - a) * t);
        if d < best.0 {
            best = (d, i as f32 + t);
        }
    }
    best
}

/// Distance from the middle of the drive, to the right positive as one leaves the farm, and how far along it.
/// The first is in `land.wgsl` too.
pub fn drive(p: Vec2) -> (f32, f32) {
    let q = p - DRIVE;
    let (u, v) = (q.dot(DRIVE_WAY), q.dot(DRIVE_WAY.perp()));
    if u < DRIVE_LONG {
        return (vec2(u.min(0.0), v).length() * v.signum(), u.max(0.0));
    }
    let w = vec2(u - DRIVE_LONG, v + DRIVE_BEND);
    let turn = w.x.atan2(w.y);
    let off = w.length() - DRIVE_BEND;
    if turn < DRIVE_TURN {
        return (off, DRIVE_LONG + turn * DRIVE_BEND);
    }
    let end = vec2(DRIVE_TURN.sin(), DRIVE_TURN.cos()) * DRIVE_BEND;
    (w.distance(end) * off.signum(), DRIVE_LONG + DRIVE_TURN * DRIVE_BEND)
}

/// The middle of the drive so many metres from the farm.
fn driven(s: f32) -> Vec2 {
    let turn = (s - DRIVE_LONG).max(0.0) / DRIVE_BEND;
    let (u, v) = (s.min(DRIVE_LONG) + turn.sin() * DRIVE_BEND, (turn.cos() - 1.0) * DRIVE_BEND);
    DRIVE + DRIVE_WAY * u + DRIVE_WAY.perp() * v
}

/// Distances from the middle of the track and of the drive as one: their edges run into each other in a curve, and where they
/// meet the ground is worn like under wheels.
fn joined(track: f32, drive: f32) -> f32 {
    let (a, b) = (track.abs(), drive.abs());
    let k = (1.0 - (a - b).abs() / 3.0).max(0.0);
    (a.min(b) - k * k * 0.75).max(k * 0.8).copysign(if a < b { track } else { drive })
}

/// The same with all that is worn like it: the track, whose distance is given, the drive and the place at the end.
fn roads(track: f32, p: Vec2) -> f32 {
    joined(joined(track, drive(p).0), (p.distance(END) - END_R).max(0.9))
}

/// Steps that the stream goes down between two points of [`STREAM`], with pools between them.
pub const STEPS: f32 = 4.0;

/// How much of a step there is so many points along [`STREAM`]; it has them in the valley.
fn stair(t: f32) -> f32 {
    0.88 * smooth(8.0, 6.0, t) * smooth(0.6, 1.0, t)
}

/// How high the stream stands there.
pub fn stream_level(t: f32) -> f32 {
    let i = (t.max(0.0) as usize).min(STREAM.len() - 2);
    let f = t - i as f32;
    let u = f * STEPS;
    mix(STREAM[i][2], STREAM[i + 1][2], mix(f, (u.floor() + smooth(0.62, 1.0, u.fract())) / STEPS, stair(t)))
}

/// Whether it rushes down a step there.
pub fn stream_white(t: f32) -> f32 {
    let u = (t * STEPS).fract();
    smooth(0.58, 0.70, u) * smooth(1.08, 0.94, u) * stair(t)
}

/// Metres from the middle of the stream, as if it were of even width, and how far along it, with uneven steps.
pub fn stream_at(p: Vec2) -> (f32, f32) {
    let (s, t) = along(STREAM, p);
    if s > 60.0 {
        return (s, t);
    }
    let uneven = 3.4 * fbm2(p / 15.0, 2, 44) + 1.5 * fbm2(p / 5.5, 2, 45);
    let last = STREAM.len() as f32 - 1.001;
    ((s + uneven * smooth(60.0, 30.0, s)).max(0.0), (t + 0.085 * fbm2(p / 5.0, 2, 47) * stair(t)).min(last))
}

/// How high the water stands at a place, if the pool or the stream is no more than `beside` metres away.
pub fn level(p: Vec2, beside: f32) -> Option<f32> {
    if p.distance(vec2(POOL.x, POOL.z)) < POOL_R + 4.0 + beside {
        return Some(POOL.y);
    }
    let (d, t) = stream_at(p);
    (d < 12.0 + beside).then(|| stream_level(t))
}

/// Where the middle of the stream is, by the same measure as `stream_level`.
pub fn streamed(t: f32) -> Vec2 {
    let i = (t.max(0.0) as usize).min(STREAM.len() - 2);
    let (a, b) = (STREAM[i], STREAM[i + 1]);
    vec2(a[0], a[1]).lerp(vec2(b[0], b[1]), t - i as f32)
}

/// Smooth noise from -1 to 1 on a lattice of whole metres; the ground shader has the same.
fn lumps(p: Vec2, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let v = |dx, dy| (h2(x + dx, y + dy, seed) >> 16) as f32 / 32767.5 - 1.0;
    mix(mix(v(0, 0), v(1, 0), u.x), mix(v(0, 1), v(1, 1), u.x), u.y)
}

/// Unevenness of the ground that is too fine for the height map, `lane` metres from the middle of the track.
pub fn relief(p: Vec2, lane: f32) -> f32 {
    let d = lane.abs();
    let wild = smooth(1.2, 3.0, d);
    let bell = |x: f32, w: f32| (-(x / w) * (x / w)).exp();
    let rut = -0.045 * bell(d - 0.80, 0.24) + 0.028 * bell(d, 0.36) + 0.050 * bell(d - 1.75, 0.40);
    let ditch = -0.16 * bell(d - 3.6, 0.8);
    rut + ditch + lumps(p * 0.62, 5) * 0.045 * (0.25 + 0.75 * wild) + lumps(p * 0.17, 6) * 0.14 * wild + lumps(p * 2.1, 7) * 0.012
}

/// One of the fields that the country is divided into: random bits of its own, and how far its edge is.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub id: u32,
    pub edge: f32,
}

/// Metres across a field, along and across the slope of the pattern.
const FIELD: Vec2 = vec2(190.0, 118.0);

/// `field` in `land.wgsl` is the same.
pub fn field(p: Vec2) -> Field {
    let bend = vec2(lumps(p / 260.0, 21), lumps(p / 260.0, 22)) * 26.0;
    let p = p + bend;
    let q = vec2(p.x * 0.92 + p.y * 0.39, -p.x * 0.39 + p.y * 0.92) / FIELD;
    let i = q.floor();
    let point = |c: Vec2| {
        let h = h2(c.x as i32, c.y as i32, 77);
        (c + vec2((h & 255) as f32, (h >> 8 & 255) as f32) / 255.0 * 0.64 + 0.18, h)
    };
    let mut best = (f32::MAX, Vec2::ZERO, 0);
    for y in -1..=1 {
        for x in -1..=1 {
            let (c, h) = point(i + vec2(x as f32, y as f32));
            let d = ((c - q) * FIELD).length_squared();
            if d < best.0 {
                best = (d, c, h);
            }
        }
    }
    let mut edge = f32::MAX;
    for y in -2..=2 {
        for x in -2..=2 {
            let (c, h) = point(i + vec2(x as f32, y as f32));
            let way = (c - best.1) * FIELD;
            if h != best.2 && way.length_squared() > 1.0 {
                edge = edge.min(((c + best.1) * 0.5 * FIELD - q * FIELD).dot(way.normalize()));
            }
        }
    }
    Field { id: best.2, edge }
}

/// What a farmer has done with a field, by its random bits: its cover, away from the edges.
pub fn crop(id: u32) -> Cover {
    let tone = (id >> 24) as f32 / 255.0;
    match (id >> 16 & 255) * 100 / 256 {
        0..30 => Cover { tall: 0.30, wheat: 1.0, dry: 0.55 + 0.45 * tone, tone, ..Default::default() },
        30..42 => Cover { tall: 0.05, bare: 0.95, dry: 0.3, tone, ..Default::default() },
        42..68 => Cover { tall: 0.12, dry: 0.15, daisies: 0.15, tone, ..Default::default() },
        68..84 => Cover { tall: 0.40, dry: 0.55, daisies: 0.35, poppies: 0.12, tone, ..Default::default() },
        _ => Cover { tall: 0.25, dry: 0.30, daisies: 0.2, tone, ..Default::default() },
    }
}

impl Land {
    /// The land without any pause.
    pub fn build() -> Self {
        let work = std::pin::pin!(Self::raise(async |_| ()));
        match work.poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
            std::task::Poll::Ready(land) => land,
            std::task::Poll::Pending => unreachable!("nothing here waits"),
        }
    }

    /// The same bit by bit: `tick` hears how much is done, from 0 to 1.
    pub async fn raise(mut tick: impl AsyncFnMut(f32)) -> Self {
        let mut land = Self { near: vec![], far: vec![], lane: vec![], cover: vec![], track: vec![], start: 0.0, rest: Vec2::ZERO };
        // the track, first without heights
        let mut line = vec![];
        for i in 0..TRACK.len() - 1 {
            for k in 0..64 {
                line.push(Vec2::from(curve(TRACK, i, k as f32 / 64.0)));
            }
        }
        let mut flat = vec![line[0]];
        let mut gone = 0.0;
        for w in line.windows(2) {
            gone += w[0].distance(w[1]);
            while gone >= 1.0 {
                gone -= 1.0;
                flat.push(w[1].move_towards(w[0], gone));
            }
        }
        // it does not follow every bump
        let rough: Vec<f32> = flat.iter().map(|p| shape(*p)).collect();
        let even = |v: &[f32], r: usize| -> Vec<f32> {
            (0..v.len())
                .map(|i| {
                    let part = &v[i.saturating_sub(r)..(i + r + 1).min(v.len())];
                    part.iter().sum::<f32>() / part.len() as f32
                })
                .collect()
        };
        let mut heights = even(&even(&rough, 16), 12);
        // nor is it steeper anywhere than one can ride: what is too steep is shared with its neighbours
        for _ in 0..4000 {
            for i in 1..heights.len() {
                let climb = heights[i] - heights[i - 1];
                let over = (climb.abs() - STEEPEST).max(0.0) * climb.signum() * 0.5;
                heights[i - 1] += over;
                heights[i] -= over;
            }
        }
        let heights = even(&heights, 7);
        for i in 0..flat.len() {
            let (a, b) = (flat[i.saturating_sub(1)], flat[(i + 1).min(flat.len() - 1)]);
            land.track.push(Mark { pos: vec3(flat[i].x, heights[i], flat[i].y), dir: (b - a).normalize() });
        }
        land.start = land.progress(TRACK[BEFORE].into());
        let m = land.mark(land.progress(vec2(4.0, 217.0)));
        land.rest = vec2(m.pos.x, m.pos.z) + vec2(m.dir.y, -m.dir.x) * 3.24;

        // how far every cell is from it
        let mut at = vec![(f32::MAX, 0u32); N * N];
        let reach = (LANE_FAR / NEAR_STEP) as i32 + 1;
        for (i, m) in land.track.iter().enumerate() {
            let c = ((vec2(m.pos.x, m.pos.z) + NEAR_HALF) / NEAR_STEP).round().as_ivec2();
            for y in (c.y - reach).max(0)..(c.y + reach).min(N as i32) {
                for x in (c.x - reach).max(0)..(c.x + reach).min(N as i32) {
                    let d = near_place(x as usize, y as usize).distance_squared(vec2(m.pos.x, m.pos.z));
                    let best = &mut at[y as usize * N + x as usize];
                    if d < best.0 {
                        *best = (d, i as u32);
                    }
                }
            }
        }
        land.lane = vec![LANE_FAR; N * N];
        land.near = vec![0.0; N * N];
        for y in 0..N {
            if y % 128 == 64 {
                tick(0.40 * y as f32 / N as f32).await;
            }
            for x in 0..N {
                let (k, p) = (y * N + x, near_place(x, y));
                let mut h = shape(p);
                if at[k].0 < f32::MAX {
                    // to the nearer of the two pieces that meet at the nearest point
                    let i = at[k].1 as usize;
                    let (mut lane, mut bed) = (LANE_FAR, 0.0);
                    for j in i.saturating_sub(1)..(i + 1).min(land.track.len() - 1) {
                        let (a, b) = (land.track[j].pos, land.track[j + 1].pos);
                        let way = vec2(b.x - a.x, b.z - a.z);
                        let from = p - vec2(a.x, a.z);
                        let t = (from.dot(way) / way.length_squared()).clamp(0.0, 1.0);
                        let off = from - way * t;
                        if off.length() < lane.abs() {
                            lane = off.length() * (way.x * from.y - way.y * from.x).signum();
                            bed = mix(a.y, b.y, t);
                        }
                    }
                    h = mix(bed, h, smooth(2.6, 11.0, lane.abs()));
                    land.lane[k] = lane;
                }
                land.near[k] = h;
            }
        }
        // the drive of the farm lies in the ground like the track, and meets it level
        let long = DRIVE_LONG + DRIVE_TURN * DRIVE_BEND;
        let lie: Vec<f32> = (0..=long as usize).map(|s| spline(&land.near, (driven(s as f32) + NEAR_HALF) / NEAR_STEP - 0.5)).collect();
        let bed = even(&even(&lie, 14), 9);
        for (k, h) in land.near.iter_mut().enumerate() {
            let (off, s) = drive(near_place(k % N, k / N));
            if off.abs() < 10.0 {
                let i = (s as usize).min(bed.len() - 2);
                let bed = mix(bed[i], bed[i + 1], (s - i as f32).min(1.0));
                *h = mix(*h, mix(bed, *h, smooth(2.2, 10.0, off.abs())), smooth(1.5, 9.0, land.lane[k].abs()));
            }
        }
        // far off, every other cell is enough, and lies between its neighbours
        let coarse = |x: usize, y: usize| {
            let p = far_place(x, y);
            p.x.abs().max(p.y.abs()) > 0.42 * FAR_HALF && x + 1 < N && y + 1 < N
        };
        land.far = vec![0.0; N * N];
        for y in 0..N {
            if y % 128 == 64 {
                tick(0.40 + 0.35 * y as f32 / N as f32).await;
            }
            for x in 0..N {
                if x % 2 == 0 && y % 2 == 0 || !coarse(x, y) {
                    land.far[y * N + x] = shape(far_place(x, y));
                }
            }
        }
        for y in 0..N {
            for x in 0..N {
                if (x % 2 == 1 || y % 2 == 1) && coarse(x, y) {
                    let (l, r) = (x - x % 2, x + x % 2);
                    let (u, d) = ((y - y % 2) * N, (y + y % 2) * N);
                    land.far[y * N + x] = 0.25 * (land.far[u + l] + land.far[u + r] + land.far[d + l] + land.far[d + r]);
                }
            }
        }
        land.cover.reserve_exact(N * N);
        for y in 0..N {
            if y % 128 == 64 {
                tick(0.75 + 0.25 * y as f32 / N as f32).await;
            }
            for x in 0..N {
                let at = |x: usize, y: usize| land.near[y.min(N - 1) * N + x.min(N - 1)];
                let slope = vec2(at(x + 1, y) - at(x.saturating_sub(1), y), at(x, y + 1) - at(x, y.saturating_sub(1))) / (2.0 * NEAR_STEP);
                let cover = land.grown(near_place(x, y), land.lane[y * N + x], slope.length());
                land.cover.push(cover);
            }
        }
        land
    }

    /// What grows at a place.
    fn grown(&self, p: Vec2, lane: f32, steep: f32) -> Cover {
        let f = field(p);
        let d = roads(lane, p).abs();
        let mut c = crop(f.id);
        // the strip along the track is left to itself
        let edge = smooth(1.0, 5.0, f.edge);
        let blend = |a: Cover, b: Cover, t: f32| Cover {
            tall: mix(a.tall, b.tall, t),
            wheat: mix(a.wheat, b.wheat, t),
            wood: mix(a.wood, b.wood, t),
            bare: mix(a.bare, b.bare, t),
            dry: mix(a.dry, b.dry, t),
            poppies: mix(a.poppies, b.poppies, t),
            daisies: mix(a.daisies, b.daisies, t),
            tone: mix(a.tone, b.tone, t),
        };
        let border = Cover { tall: 0.55, dry: 0.45, poppies: 0.12, daisies: 0.4, tone: 0.5, ..Default::default() };
        c = blend(border, c, edge);
        let patch = 0.5 + 0.5 * fbm2(p / 14.0, 3, 41);
        let broad = 0.5 + 0.5 * fbm2(p / 46.0, 3, 42);
        // the green cereals and the wheat beside the straight track on the plain
        let plain = smooth(300.0, 345.0, p.y) * (1.0 - smooth(780.0, 830.0, p.y));
        let green = Cover { tall: 0.26, wheat: 0.55, dry: 0.06, tone: 0.4, ..Default::default() };
        let gold = Cover { tall: 0.45, wheat: 1.0, dry: 0.85, poppies: 0.03, tone: 0.6, ..Default::default() };
        let beside = if lane < 0.0 { green } else { gold };
        c = blend(c, beside, plain * (1.0 - smooth(52.0, 58.0, d)));
        // the lane of poppies: meadow on the left, wheat behind a fence on the right
        let poppy = smooth(70.0, 100.0, p.y) * (1.0 - smooth(290.0, 330.0, p.y));
        let meadow = Cover {
            tall: 0.42 + 0.25 * patch,
            dry: 0.14 + 0.32 * broad,
            poppies: 0.55 * patch,
            daisies: 0.55,
            tone: 0.5,
            ..Default::default()
        };
        let beside = if lane < 0.0 { meadow } else { blend(meadow, gold, smooth(7.0, 8.5, d)) };
        c = blend(c, beside, poppy * (1.0 - smooth(46.0, 58.0, d)));
        // the hill is grazed
        let hill = smooth(88.0, 60.0, p.y)
            * smooth(-400.0, -360.0, p.y)
            * smooth(150.0, 100.0, vec2((p.x + 60.0) * 0.8, (p.y + 170.0) * 0.45).length());
        let pasture =
            Cover { tall: 0.10 + 0.07 * patch, dry: 0.10 + 0.12 * broad, daisies: 0.30 * patch, tone: 0.30, ..Default::default() };
        c = blend(c, pasture, hill);
        // rough pastures at the foot of the mountain, and long thin grass in the valley
        let (into, _) = front(p);
        let slope = smooth(-345.0, -400.0, p.y) * smooth(-250.0, -170.0, into + 40.0 * (broad - 0.5));
        let rough = Cover { tall: 0.34 + 0.30 * patch, dry: 0.30 + 0.35 * broad, daisies: 0.55 * patch, tone: 0.45, ..Default::default() };
        c = blend(c, rough, slope);
        let low = valley(p);
        let alp = Cover { tall: 0.28 + 0.24 * patch, dry: 0.08 + 0.14 * broad, daisies: 0.75 * patch, tone: 0.2, ..Default::default() };
        c = blend(c, alp, smooth(14.0, -4.0, low.0));
        // verges
        let verge = (1.0 - smooth(3.4, 5.6, d)) * mix(1.0, 0.25, hill) * mix(1.0, 0.55, slope);
        let lush = Cover {
            tall: 0.50 + 0.30 * patch,
            dry: 0.22 + 0.30 * broad,
            poppies: (0.22 + 1.0 * poppy) * smooth(0.22, 0.55, patch) * (1.0 - hill),
            daisies: 0.75,
            tone: 0.5,
            ..Default::default()
        };
        c = blend(c, lush, verge);
        // woods on steep ground and in patches; rock where it is steeper still
        let grove = grove_at(low);
        let wood = wooded_at(p, steep, into, low) * smooth(mix(7.0, 2.2, grove), mix(14.0, 4.4, grove), d);
        c.wood = c.wood.max(wood);
        let near_fall = smooth(170.0, 100.0, p.distance(vec2(LIP.x, LIP.z)));
        let crag = smooth(0.95, 1.25, steep + 0.35 * (patch - 0.5)) * (1.0 - 0.75 * smooth(0.3, 0.7, broad));
        c.bare = c.bare.max(smooth(1.45, 1.9, steep)).max(crag * 0.55).max(near_fall * smooth(0.78, 1.02, steep + 1.1 * (patch - 0.66)));
        c.wood *= 1.0 - smooth(1.25, 1.7, steep);
        // stream, pool and their stones
        let (s, _) = stream_at(p);
        let wet = smooth(8.4, 4.4, s + 5.0 * (patch - 0.5)).max(smooth(POOL_R + 9.0, POOL_R, p.distance(vec2(POOL.x, POOL.z))));
        c.bare = c.bare.max(wet);
        // by its height the ground shader knows a bank of washed stones from a ploughed field
        c.tall = mix(c.tall, 0.45, wet);
        let left = 1.0 - c.bare.max(c.wood * 0.8);
        c.wheat *= left;
        c.poppies *= left;
        c.daisies *= left;
        c
    }

    /// Height of the ground.
    pub fn height(&self, p: Vec2) -> f32 {
        let q = (p + NEAR_HALF) / NEAR_STEP - 0.5;
        let inside = q.min_element() > 2.0 && q.max_element() < N as f32 - 3.0;
        if inside {
            return spline(&self.near, q) + relief(p, self.lane(p));
        }
        let q = ((p + FAR_HALF) / FAR_STEP - 0.5).clamp(Vec2::splat(2.0), Vec2::splat(N as f32 - 4.0));
        spline(&self.far, q)
    }

    /// The ground without its unevenness, at half the cost.
    pub fn smooth_height(&self, p: Vec2) -> f32 {
        let q = (p + NEAR_HALF) / NEAR_STEP - 0.5;
        if q.min_element() > 2.0 && q.max_element() < N as f32 - 3.0 {
            return spline(&self.near, q);
        }
        spline(&self.far, ((p + FAR_HALF) / FAR_STEP - 0.5).clamp(Vec2::splat(2.0), Vec2::splat(N as f32 - 4.0)))
    }

    pub fn at(&self, p: Vec2) -> Vec3 {
        vec3(p.x, self.height(p), p.y)
    }

    /// Which way is up from the ground, over a few steps.
    pub fn normal(&self, p: Vec2) -> Vec3 {
        let e = 0.75;
        let x = self.smooth_height(p + vec2(e, 0.0)) - self.smooth_height(p - vec2(e, 0.0));
        let z = self.smooth_height(p + vec2(0.0, e)) - self.smooth_height(p - vec2(0.0, e));
        vec3(-x, 2.0 * e, -z).normalize()
    }

    /// Distance from the middle of the track, to the right positive as one walks to the waterfall, or of the farm's drive.
    pub fn lane(&self, p: Vec2) -> f32 {
        roads(self.off_track(p), p)
    }

    fn off_track(&self, p: Vec2) -> f32 {
        let q = (p + NEAR_HALF) / NEAR_STEP - 0.5;
        if q.min_element() < 0.0 || q.max_element() > N as f32 - 2.0 {
            return LANE_FAR;
        }
        let i = q.floor();
        let (f, k) = (q - i, i.y as usize * N + i.x as usize);
        let v = [self.lane[k], self.lane[k + 1], self.lane[k + N], self.lane[k + N + 1]];
        // beyond the end of the track, and where it is too far off to count, the side jumps from one cell to the next
        if v.iter().fold(f32::MIN, |a, b| a.max(*b)) - v.iter().fold(f32::MAX, |a, b| a.min(*b)) > JUMP {
            return v.iter().fold(LANE_FAR, |a, b| a.min(b.abs()));
        }
        mix(mix(v[0], v[1], f.x), mix(v[2], v[3], f.x), f.y)
    }

    /// What grows at a place of the near map.
    pub fn cover_at(&self, p: Vec2) -> Cover {
        let q = ((p + NEAR_HALF) / NEAR_STEP - 0.5).clamp(Vec2::ZERO, Vec2::splat(N as f32 - 1.001));
        let i = q.floor();
        let f = q - i;
        let k = (i.y as usize).min(N - 2) * N + (i.x as usize).min(N - 2);
        let part = |c: Cover, w: f32, s: &mut [f32; 8]| {
            let v = [c.tall, c.wheat, c.wood, c.bare, c.dry, c.poppies, c.daisies, c.tone];
            s.iter_mut().zip(v).for_each(|(a, b)| *a += b * w);
        };
        let mut s = [0.0; 8];
        part(self.cover[k], (1.0 - f.x) * (1.0 - f.y), &mut s);
        part(self.cover[k + 1], f.x * (1.0 - f.y), &mut s);
        part(self.cover[k + N], (1.0 - f.x) * f.y, &mut s);
        part(self.cover[k + N + 1], f.x * f.y, &mut s);
        let [tall, wheat, wood, bare, dry, poppies, daisies, tone] = s;
        Cover { tall, wheat, wood, bare, dry, poppies, daisies, tone }
    }

    /// How deep the water is, if there is any.
    pub fn water(&self, p: Vec2) -> Option<f32> {
        Some(level(p, 0.0)? - self.smooth_height(p)).filter(|d| *d > 0.0)
    }

    /// How many metres of the track there are from its beginning on.
    pub fn end(&self) -> f32 {
        self.track.len() as f32 - self.start
    }

    /// The point of the track so many metres from its beginning.
    pub fn mark(&self, s: f32) -> Mark {
        let s = (s + self.start).clamp(0.0, self.track.len() as f32 - 1.001);
        let (a, b) = (self.track[s as usize], self.track[s as usize + 1]);
        Mark { pos: a.pos.lerp(b.pos, s.fract()), dir: a.dir.lerp(b.dir, s.fract()).normalize() }
    }

    /// How far along the track its nearest point is.
    pub fn progress(&self, p: Vec2) -> f32 {
        let near = |m: &Mark| vec2(m.pos.x, m.pos.z).distance_squared(p);
        (0..self.track.len()).min_by(|a, b| near(&self.track[*a]).total_cmp(&near(&self.track[*b]))).unwrap_or(0) as f32 - self.start
    }
}

/// The middle of a cell of the near map.
pub fn near_place(x: usize, y: usize) -> Vec2 {
    (vec2(x as f32, y as f32) + 0.5) * NEAR_STEP - NEAR_HALF
}

fn far_place(x: usize, y: usize) -> Vec2 {
    (vec2(x as f32, y as f32) + 0.5) * FAR_STEP - FAR_HALF
}

/// Rounded surface over a grid of heights: cubic B-splines, as in `land.wgsl`.
fn spline(v: &[f32], q: Vec2) -> f32 {
    let i = q.floor();
    let f = q - i;
    let w = |t: f32| {
        let u = 1.0 - t;
        [u * u * u, 3.0 * t * t * t - 6.0 * t * t + 4.0, 3.0 * u * u * u - 6.0 * u * u + 4.0, t * t * t].map(|a| a / 6.0)
    };
    let (wx, wy) = (w(f.x), w(f.y));
    let (x, y) = (i.x as usize - 1, i.y as usize - 1);
    let mut s = 0.0;
    for (j, wy) in wy.iter().enumerate() {
        let row = &v[(y + j) * N + x..][..4];
        s += wy * (row[0] * wx[0] + row[1] * wx[1] + row[2] * wx[2] + row[3] * wx[3]);
    }
    s
}

/// How much of a place is wood.
pub fn wooded(p: Vec2, steep: f32) -> f32 {
    wooded_at(p, steep, front(p).0, valley(p))
}
fn wooded_at(p: Vec2, steep: f32, into: f32, valley: (f32, f32)) -> f32 {
    let r = p.length();
    let patch = fbm2(p / 210.0, 4, 61) + 0.35 * fbm2(p / 70.0, 3, 62);
    let hills = smooth(0.13, 0.20, patch - 0.10 + 0.26 * smooth(500.0, 1800.0, r) * smooth(0.10, 0.45, steep));
    let slopes = smooth(0.42, 0.62, steep + 0.25 * patch) * smooth(260.0, 420.0, r);
    // the hill, the plain and the pastures stay open
    let open = smooth(330.0, 230.0, (p - vec2(-60.0, -200.0)).length()).max(smooth(250.0, 330.0, p.y) * smooth(420.0, 300.0, p.x.abs()));
    // single groves gather into the wood that covers the mountain
    let mountain =
        smooth(-0.05, 0.16, patch + 0.50 * smooth(-90.0, 50.0, into) - 0.34) * smooth(520.0, 380.0, into) * smooth(-200.0, -80.0, into);
    let grove = grove_at(valley);
    let floor = smooth(9.0, -3.0, valley.0 + 14.0 * patch) * (1.0 - grove);
    let fall = smooth(74.0, 48.0, p.distance(vec2(LIP.x, LIP.z + 24.0)));
    ((hills.max(slopes) * (1.0 - open)).max(slopes * 0.9).max(mountain).max(grove * 0.92))
        * (1.0 - fall.max(floor))
        * smooth(1.75, 1.25, steep)
}

/// Metres into the mountain from its foot, and how high it rises there.
fn front(p: Vec2) -> (f32, f32) {
    let [_, foot, high] = table(FRONT, p.x);
    if p.y - foot > 460.0 {
        return (-400.0, high); // nowhere near it
    }
    let ahead = (table(FRONT, p.x + 40.0)[1] - table(FRONT, p.x - 40.0)[1]) / 80.0;
    // spurs with hollows between them
    let foot = foot + 62.0 * fbm2(vec2(p.x / 190.0, 0.5), 3, 31);
    ((foot - p.y) / (1.0 + ahead * ahead).sqrt(), high)
}

/// Metres from the floor of the valley, less than zero on it, and where along it, in steps between the points.
pub fn valley(p: Vec2) -> (f32, f32) {
    let (s, t) = along(VALLEY, p);
    let i = (t as usize).min(VALLEY.len() - 2);
    (s - mix(VALLEY[i][2], VALLEY[i + 1][2], t - i as f32), t)
}

/// Where the track goes through a wood on the floor of the valley.
pub fn grove(p: Vec2) -> f32 {
    grove_at(valley(p))
}
fn grove_at((off, t): (f32, f32)) -> f32 {
    smooth(3.35, 3.75, t) * smooth(6.5, 6.0, t) * smooth(26.0, 6.0, off)
}

/// Where the foot of the wall of rock is at `x`, and how much farther south it lies a metre to the east.
pub fn scarp_foot(x: f32) -> (f32, f32) {
    let foot = |x: f32| {
        let off = (x - LIP.x).abs().min(230.0);
        LIP.z + 6.0 + 0.0022 * (off - 45.0).max(0.0).powi(2) + 13.0 * fbm2(vec2(x / 70.0, 0.5), 3, 37) * smooth(45.0, 100.0, off)
    };
    (foot(x), (foot(x + 6.0) - foot(x - 6.0)) / 12.0)
}

/// The land without the track.
pub fn shape(p: Vec2) -> f32 {
    let r = p.length();
    // the plain in the south is nearly level
    let level = smooth(250.0, 380.0, p.y) * smooth(330.0, 200.0, (p.x - 60.0).abs()) * smooth(1000.0, 800.0, p.y);
    let mut h = 2.6 + (1.5 * fbm2(p / 62.0, 3, 1) + 7.0 * fbm2(p / 230.0, 3, 2)) * (1.0 - 0.88 * level);
    for [x, z, a, b, high, turn] in HILLS {
        let q = Vec2::from_angle(-turn).rotate(p - vec2(*x, *z)) / vec2(*a, *b);
        let k = (1.0 - q.length_squared()).max(0.0);
        h += high * k * k * (1.0 - 0.6 * level);
    }
    // farther off the hills grow
    let out = smooth(520.0, 2000.0, r);
    if out > 0.0 {
        let north = smooth(-0.35, 0.75, -p.y / r) + 0.45 * smooth(0.1, 0.9, p.x / r);
        let rolling = 0.5 + 0.9 * fbm2(p / 760.0, 5, 11);
        h += out * rolling * 82.0;
        let peaks = smooth(1900.0, 7600.0, r) * (0.30 + 0.70 * north.min(1.0));
        h += peaks * (780.0 * ridge2(p / 3300.0 + 3.7, 6, 12) - 60.0);
    }
    // the first mountain, with gullies down its slope
    let (d, high) = front(p);
    if d > -190.0 {
        h += 13.0 * smooth(-190.0, 0.0, d).powi(2);
        if d > 0.0 {
            let wide = 300.0 * (1.0 + 0.28 * fbm2(p / 210.0, 2, 32));
            let t = (d / wide).min(1.0);
            let up = mix(t * t * (3.0 - 2.0 * t), t, 0.35);
            let bent = p.x + 0.3 * d + 40.0 * fbm2(p / 120.0, 2, 38);
            let gully = fbm2(vec2(bent / 82.0, d / 420.0), 3, 33) * 24.0 + fbm2(p / 34.0, 3, 39) * 4.0;
            let back = (d - wide).max(0.0);
            h += high * up
                + gully * (4.0 * t * (1.0 - t)).min(1.0)
                + 0.10 * back.min(900.0)
                + 13.0 * fbm2(p / 130.0, 3, 34) * smooth(0.0, 120.0, back);
        }
    }
    let aside = (p.x - LIP.x).abs();
    // the river comes to the edge down a high valley
    let back = (LIP.z - p.y).max(0.0);
    let bend = (p.x - LIP.x - 14.0 * ((back / 47.0).sin() * smooth(0.0, 60.0, back))).abs();
    if back < 800.0 && bend < 420.0 && d > 0.0 {
        let side = (bend - 22.0).max(0.0);
        let bed = LIP.y + 4.0 + 0.05 * back - 5.0 * (-(bend / (LIP_WIDE * 0.62)).powi(4)).exp();
        let rough = 1.0 + 0.35 * fbm2(p / 60.0, 3, 40);
        h = smin(h, bed + 0.44 * rough * side * side / (side + 16.0) + 300.0 * smooth(420.0, 800.0, back), 7.0);
    }
    // the valley below the wall
    let (s, t) = stream_at(p);
    let water = stream_level(t);
    let (off, along_it) = valley(p);
    let last = (VALLEY.len() - 1) as f32;
    if off >= 260.0 && s >= 90.0 {
        return h;
    }
    let (foot, ahead) = scarp_foot(p.x);
    if off < 260.0 && along_it < last {
        let i = (along_it as usize).min(VALLEY.len() - 2);
        let steep = mix(VALLEY[i][3], VALLEY[i + 1][3], along_it - i as f32);
        let rough = 1.0 + 0.34 * fbm2(p / 46.0, 3, 35) + 0.16 * fbm2(p / 15.0, 2, 36);
        let x = (off + 9.0 * fbm2(p / 30.0, 2, 43)).max(0.0);
        let mut side = water + 1.3 + steep * rough * x * x / (x + 11.0) + 260.0 * smooth(last - 1.0, last, along_it).powi(3);
        let d = (foot - p.y) / (1.0 + ahead * ahead).sqrt();
        // stones have fallen from the wall and lie in front of it
        side += 12.0 * smooth(-48.0, 0.0, d).powi(2) * smooth(18.0, 62.0, aside);
        if d > 0.0 {
            let t = (d / mix(9.0, 74.0, smooth(66.0, 185.0, aside))).min(1.0);
            // steep in the middle, with a rounded edge
            side += 160.0 * mix(t * t * (3.0 - 2.0 * t), t, 0.35);
        }
        h = smin(h, side, 4.0);
    }
    // stream and pool, which end at the foot of the wall
    let front = smooth(-3.0, 6.0, p.y - foot);
    if s < 90.0 && front > 0.0 {
        h = mix(h, smax(h, water + 0.7 + 0.012 * s, 1.5), front * smooth(85.0, 45.0, s));
        let bank = water
            + if s < 4.6 {
                (-0.85 + 0.045 * s * s) * (1.0 - 0.6 * stream_white(t))
            } else {
                0.1 + 0.9 * smooth(4.6, 10.0, s) + (s - 4.6).powf(1.4) * 0.05 + 0.6 * (s - 26.0).max(0.0)
            };
        h = mix(h, smin(h, bank, 1.2), front * smooth(90.0, 60.0, s));
    }
    let q = p - vec2(POOL.x, POOL.z);
    if q.length_squared() > 130.0 * 130.0 {
        return h;
    }
    let aside = s;
    let s = (q.length() * (1.0 + 0.10 * (q.y.atan2(q.x) * 3.0).sin()) + 4.5 * fbm2(p / 13.0, 2, 46)).max(0.0);
    if s < 90.0 && front > 0.0 {
        h = mix(h, smax(h, POOL.y + 0.9 + 0.01 * s, 1.5), front * smooth(85.0, 55.0, s) * smooth(5.0, 9.0, aside));
        let bank =
            if s < POOL_R { POOL.y - 3.5 * (1.0 - (s / POOL_R).powi(2)) - 0.2 } else { POOL.y - 0.2 + (s - POOL_R).powf(1.25) * 0.30 };
        h = mix(h, smin(h, bank, 1.0), front * smooth(60.0, 44.0, s));
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_track_reaches_the_waterfall_without_steep_pieces() {
        let land = Land::build();
        let last = land.track.last().unwrap().pos;
        assert!(last.distance(POOL) < 60.0, "{last}");
        assert!(land.mark(land.end()).pos.distance(last) < 0.1 && (land.end() - 1632.0).abs() < 3.0, "{} m", land.end());
        for w in land.track.windows(9) {
            let climb = (w[8].pos.y - w[0].pos.y).abs() / 8.0;
            assert!(climb < STEEPEST + 0.01, "{climb} at {}", w[0].pos);
        }
    }

    #[test]
    fn the_ground_shader_knows_the_same_numbers() {
        let s = include_str!("shaders/land.wgsl");
        for line in [
            format!("const LAND_N = {N}.0;"),
            format!("const NEAR_STEP = {NEAR_STEP:?};"),
            format!("const FAR_STEP = {FAR_STEP:?};"),
            format!("const FIELD = vec2f({:?}, {:?});", FIELD.x, FIELD.y),
            format!("let q = p - vec2f({:?}, {:?}); let way = vec2f({:?}, {:?});", DRIVE.x, DRIVE.y, DRIVE_WAY.x, DRIVE_WAY.y),
            format!("if (u < {DRIVE_LONG:?})"),
            format!("let w = vec2f(u - {DRIVE_LONG:?}, v + {DRIVE_BEND:?});"),
            format!("if (atan2(w.x, w.y) < {DRIVE_TURN:?})"),
            format!("vec2f({:.5}, {:.5}) * {DRIVE_BEND:?}", DRIVE_TURN.sin(), DRIVE_TURN.cos()),
            format!("max(distance(p, vec2f({:?}, {:?})) - {END_R:?}, 0.9)", END.x, END.y),
            format!("> {JUMP:?};"),
        ] {
            assert!(s.contains(&line), "{line}");
        }
    }

    #[test]
    fn no_track_leads_through_the_fields() {
        // what is far from both roads is so between the cells as well
        let land = Land::build();
        let mut r = crate::noise::Rng::new(5);
        for _ in 0..200000 {
            let p = vec2(r.s(), r.s()) * 1000.0;
            let near = land
                .track
                .iter()
                .step_by(4)
                .map(|m| vec2(m.pos.x, m.pos.z).distance(p))
                .fold(drive(p).0.abs(), f32::min)
                .min(p.distance(END));
            if near > 12.0 {
                assert!(land.lane(p).abs() > 7.0, "{p}: {} m, but {}", near, land.lane(p));
            }
        }
    }

    #[test]
    fn the_farms_drive_runs_into_the_track() {
        let land = Land::build();
        let long = DRIVE_LONG + DRIVE_TURN * DRIVE_BEND;
        assert!(land.off_track(driven(long)).abs() < 0.5, "{}", land.off_track(driven(long)));
        for s in 0..long as i32 {
            let (p, next) = (driven(s as f32), driven(s as f32 + 1.0));
            let (off, at) = drive(p);
            assert!(off.abs() < 0.01 && (at - s as f32).abs() < 0.01, "{off} {at} {s}");
            assert!((land.smooth_height(next) - land.smooth_height(p)).abs() < 0.2, "steep at {s} m");
        }
    }
}
