//! The route through the city. Everything here depends only on the number of a chunk or on a distance, so the city is
//! endless and always the same city.

use crate::math::{TAU, Vec2, hash, modulo, v2};

/// How long a chunk is, in meters along the avenue.
pub const L: f64 = 64.;
/// Half the width of the avenue: nothing solid stands inside this.
pub const HW: f64 = 19.;

/// How far the middle of the avenue lies to the side, `z` meters along.
pub fn path_x(z: f64) -> f64 {
    92. * (z / 318.).sin() + 30. * (z / 151. + 1.3).sin()
}

/// How far through its two waves the avenue is, in radians: the shaders go on from there, see shaders/bounce_grid.wgsl.
pub fn waves(z: f64) -> [f64; 2] {
    [z / 318., z / 151. + 1.3].map(|a| a.rem_euclid(TAU))
}

/// How fast that changes.
pub fn path_dx(z: f64) -> f64 {
    92. / 318. * (z / 318.).cos() + 30. / 151. * (z / 151. + 1.3).cos()
}

/// The chunk that `z` is in.
pub fn chunk(z: f64) -> i32 {
    (z / L).floor() as i32
}

/// Districts run for nine chunks each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum District {
    Housing,
    Ministry,
    Monolith,
    Water,
    Garden,
}

const DISTRICTS: [District; 5] =
    [District::Housing, District::Ministry, District::Monolith, District::Water, District::Garden];
const RUN: i32 = 9;

pub fn district(i: i32) -> District {
    let d = i.div_euclid(RUN);
    if d == 0 {
        return DISTRICTS[0];
    }
    let first = |n: i32| if n == 0 { 0 } else { (hash(n, 5) * 5.) as usize };
    let mut v = first(d);
    // never the same district twice running
    if v == first(d - 1) {
        v = (v + 1 + (hash(d, 6) * 3.) as usize) % 5;
    }
    DISTRICTS[v]
}

/// The great halls: two chunks of covered street in the middle of some districts. 1 is the first half, 2 the second, 0 no
/// hall.
pub fn hall(i: i32) -> i32 {
    let (d, j) = (i.div_euclid(RUN), i.rem_euclid(RUN));
    if (j == 4 || j == 5) && (d == 0 || hash(d, 91) < 0.55) { j - 3 } else { 0 }
}

/// What lies along the middle of the avenue. Only a street carries traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Street,
    Canal,
    Hall,
    Garden,
}

pub fn place(i: i32) -> Place {
    match district(i) {
        _ if hall(i) != 0 => Place::Hall,
        District::Water => Place::Canal,
        District::Garden => Place::Garden,
        _ => Place::Street,
    }
}

/// The name of the place, as people would call it.
pub fn place_name(i: i32) -> &'static str {
    match district(i) {
        _ if hall(i) != 0 => "The great hall",
        District::Housing => "Housing estate",
        District::Ministry => "Civic quarter",
        District::Monolith => "Tower ward",
        District::Water => "Canalside",
        District::Garden => "Garden quarter",
    }
}

pub fn open(i: i32) -> bool {
    place(i) == Place::Street
}

/// Where the avenue is given over to water, lawn or a hall, the road dips by this much and runs on beneath.
pub const DIP: f64 = 6.6;

/// The height of the road.
pub fn road_y(z: f64) -> f64 {
    // a ramp with a bend at either end
    let slope = |u: f64| {
        let (u, e) = (u.clamp(0., 1.), 0.16);
        let k = 1. / (1. - e);
        if u < e {
            k * u * u / (2. * e)
        } else if u > 1. - e {
            1. - k * (1. - u) * (1. - u) / (2. * e)
        } else {
            k * (u - e / 2.)
        }
    };
    let i = chunk(z);
    if !open(i) {
        return -DIP;
    }
    let t = z / L - f64::from(i);
    let ahead = if open(i + 1) { 0. } else { slope((t - 0.06) / 0.94) };
    let behind = if open(i - 1) { 0. } else { slope((0.94 - t) / 0.94) };
    -DIP * ahead.max(behind)
}

/// The path through the gardens, as meters from the center line.
pub fn garden_path(z: f64) -> f64 {
    5.5 * (z / 31.).sin() + 2.6 * (z / 13.7 + 2.).sin()
}

/// Where people walk: nearest to and farthest from the center line, and the height of the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub near: f64,
    pub far: f64,
    pub y: f64,
}

const fn band(near: f64, far: f64, y: f64) -> Band {
    Band { near, far, y }
}

fn band_of(p: Place) -> Band {
    match p {
        Place::Street => band(9.9, 11.7, 0.165),
        Place::Canal => band(12.55, 14.2, 0.155),
        Place::Hall => band(6.25, 8.3, 0.17),
        Place::Garden => band(9.9, 11.7, 0.105),
    }
}

/// Round the foot of a bridge.
const ROUND: Band = band(14.25, 15.6, 0.155);
/// Across the forecourt between a canal and a hall.
const GATE: Band = band(10.6, 11.75, 0.16);
/// The water ends this many meters before a hall, whose doors open on a small forecourt.
pub const FORE: f64 = 6.;

fn ease(u: f64) -> f64 {
    let u = u.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn blend(a: Band, b: Band, k: f64) -> Band {
    if k <= 0. {
        a
    } else if k >= 1. {
        b
    } else {
        band(a.near + (b.near - a.near) * k, a.far + (b.far - a.far) * k, a.y)
    }
}

/// From one kind of place to the next, `d` meters past the join. The change comes where there is room for it: inside a
/// hall, behind the planter that closes the street; before a canal, whose end is a wall; and between those two across the
/// forecourt.
fn join(p: Place, q: Place, d: f64) -> Band {
    use Place::{Canal, Hall};
    let (a, b) = (band_of(p), band_of(q));
    let w = match (p, q) {
        _ if p == q => return a,
        (Canal, Hall) if d < 0. => blend(a, GATE, ease((d + 5.6) / 3.2)),
        (Canal, Hall) => blend(GATE, b, ease((d - 1.6) / 9.4)),
        (Hall, Canal) if d > 0. => blend(GATE, b, ease((d - 2.4) / 3.2)),
        (Hall, Canal) => blend(a, GATE, ease((d + 11.) / 9.4)),
        (_, Hall) => blend(a, b, ease((d - 2.2) / 8.8)),
        (Hall, _) => blend(a, b, ease((d + 11.) / 8.8)),
        (_, Canal) => blend(a, b, ease((d + 8.5) / 6.3)),
        (Canal, _) => blend(a, b, ease((d - 2.2) / 6.3)),
        _ => a,
    };
    band(w.near, w.far, a.y + (b.y - a.y) * ease(d + 0.5))
}

/// How much further out there is still room on one side: in a street or a garden unless a raised walkway or a row of ribs
/// brings the trees closer, and along the water just there, up to the pillars.
fn spare(i: i32, side: f64) -> f64 {
    let (p, c, up) = (place(i), crossing(i), walkway(i) == side);
    if p == Place::Hall || c == Some(Crossing::Ribs) {
        0.
    } else if p == Place::Canal {
        if up && !matches!(c, Some(Crossing::Oculus | Crossing::Portal)) { 1. } else { 0. }
    } else if up {
        0.
    } else {
        0.65
    }
}

/// Where people walk at `z`. `side` is 1 or -1 to use the room that this side has to spare, or 0.
pub fn walk_band(z: f64, side: f64) -> Band {
    let i = chunk(z);
    let (p, t) = (place(i), z - f64::from(i) * L);
    let w = if t < 12. {
        join(place(i - 1), p, t)
    } else if t > L - 12. {
        join(p, place(i + 1), t - L)
    } else if bridged(i) {
        blend(band_of(Place::Canal), ROUND, ease((9. - (t - L / 2.).abs()) / 6.6))
    } else {
        band_of(p)
    };
    let more = if side == 0. { 0. } else { spare(i, side) };
    if more == 0. {
        return w;
    }
    let mut k: f64 = 1.;
    for (q, left) in [(-1, t), (1, L - t)] {
        // too far away to matter
        if left > 14. {
            continue;
        }
        let next = place(i + q);
        if next != p || spare(i + q, side) == 0. {
            let from = if p != Place::Canal && next == Place::Canal {
                8.5
            } else if p == Place::Canal && next == Place::Hall {
                9.
            } else {
                0.8
            };
            k = k.min(ease((left - from) / 5.));
        }
    }
    let most = if p == Place::Canal { 15.6 } else { 99. };
    if k > 0. { band(w.near, w.far.max((w.far + more * k).min(most)), w.y) } else { w }
}

/// A raised walkway follows one side for whole runs of chunks: 1 or -1, or 0 where there is none.
pub fn walkway(i: i32) -> f64 {
    let run = i.div_euclid(3);
    if hall(i) != 0 || matches!(district(i), District::Garden | District::Monolith) || hash(run, 31) >= 0.45 {
        0.
    } else if hash(run, 32) < 0.5 {
        1.
    } else {
        -1.
    }
}

/// Level street from end to end, without a ramp.
pub fn level(i: i32) -> bool {
    open(i) && open(i - 1) && open(i + 1)
}

/// Where band 0 of the stripes for people to cross is, and how far it is from one band to the next.
pub const STRIPES: f64 = 95.8;
pub const STRIPES_APART: f64 = 2. * L;

/// Where people cross: band `n` of stripes, if the street is level there.
pub fn cross_at(n: i32) -> Option<f64> {
    level(2 * n + 1).then(|| STRIPES_APART * f64::from(n) + STRIPES)
}

/// A footbridge over the canal: its steps come down on the quay, and the way along the water leads round them.
pub fn bridged(i: i32) -> bool {
    place(i) == Place::Canal && i & 1 == 1 && crossing(i).is_none()
}

/// Structures that span the avenue. The camera threads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crossing {
    Sky,
    Road,
    Ribs,
    Portal,
    Oculus,
}

pub fn crossing(i: i32) -> Option<Crossing> {
    use Crossing::*;
    if i < 2 || hall(i - 1) != 0 || hall(i) != 0 || hall(i + 1) != 0 {
        return None;
    }
    let want = |n| hash(n, 11) < 0.5;
    if !want(i) || (want(i - 1) && i % 2 == 0) {
        return None;
    }
    let by = match district(i) {
        District::Housing => [Sky, Sky, Road, Ribs],
        District::Ministry => [Sky, Portal, Oculus, Ribs],
        District::Monolith => [Portal, Oculus, Road, Portal],
        District::Water => [Sky, Ribs, Road, Oculus],
        District::Garden => [Sky, Oculus, Ribs, Portal],
    };
    Some(by[(hash(i, 12) * 4.) as usize])
}

/// How far from the middle of a chunk the legs of such a structure keep the pavement busy.
pub fn legs(c: Crossing) -> Option<f64> {
    match c {
        Crossing::Portal => Some(17.),
        Crossing::Oculus => Some(6.),
        Crossing::Road => Some(11.),
        _ => None,
    }
}

/// 0 for the right side of the avenue and 1 for the left, to tell apart what the two sides hold.
fn which(side: f64) -> i32 {
    i32::from(side > 0.)
}

/// Where buses stop on one side of chunk `i`, as a distance along the path: well away from the crossings, never behind a
/// pillar, and of two places close to each other only one.
pub fn bus_stop(i: i32, side: f64) -> Option<f64> {
    let want = |i: i32| hash(i * 2 + which(side), 57);
    let room = |i: i32| {
        if !level(i) || walkway(i) == side || want(i) >= 0.72 {
            return None;
        }
        let slot = if i & 1 == 1 { 7 } else { 2 + (hash(i, 58) * 4.) as i32 };
        let z = f64::from(8 * slot + 4);
        match crossing(i).and_then(legs) {
            Some(legs) if (z - L / 2.).abs() < legs + 4.5 => None,
            _ => Some(f64::from(i) * L + z),
        }
    };
    let taken = |q: i32| want(i + q) < want(i) && room(i + q).is_some();
    room(i).filter(|_| ![-2, -1, 1, 2].into_iter().any(taken))
}

/// Where the camera flies.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eye {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Meters from the center line.
    pub off: f64,
    pub pitch: f64,
    pub yaw: f64,
    /// Which way the avenue runs here.
    pub heading: f64,
}

/// What the flight aims for in the middle of a chunk: height, meters from the center line, pitch, yaw.
fn key(i: i32) -> [f64; 4] {
    let side = hash(i, 22) - 0.5;
    let turn = hash(i, 24) - 0.5;
    // through a hall the camera keeps to the middle, over the lower bridge and under the upper one
    if hall(i) != 0 {
        return [8.1, side * 2., -0.05, turn * 0.16];
    }
    let (low, high, up) = match district(i) {
        District::Housing => (9., 34., 0.01),
        District::Ministry => (10., 30., 0.01),
        District::Monolith => (7.5, 24., 0.15),
        District::Water => (7., 26., 0.01),
        District::Garden => (6.5, 20., 0.03),
    };
    let near_hall = hall(i - 1) != 0 || hall(i + 1) != 0;
    let h = if near_hall { hash(i, 21) * 0.2 } else { hash(i, 21).powf(1.4) };
    let y = low + (high - low) * h * h * (3. - 2. * h);
    if near_hall {
        return [y.min(11.), side * 7., 0.02, turn * 0.3];
    }
    [y, side * 13., up + (hash(i, 23) - 0.45) * 0.16 - (y - 16.) * 0.0035, turn * 0.62]
}

/// The camera's flight at `z`: a smooth curve through the keys.
pub fn cam_at(z: f64) -> Eye {
    let f = z / L - 0.5;
    let (i, t) = (f.floor() as i32, f - f.floor());
    let [a, b, c, d] = [key(i - 1), key(i), key(i + 1), key(i + 2)];
    let m = |k: usize| {
        let [a, b, c, d] = [a[k], b[k], c[k], d[k]];
        0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t)
    };
    let (off, sl) = (m(1), path_dx(z));
    let n = 1. / 1f64.hypot(sl);
    Eye {
        x: path_x(z) + off * n,
        y: m(0).max(5.6),
        z: z - off * sl * n,
        off,
        pitch: m(2),
        yaw: m(3),
        heading: sl.atan(),
    }
}

/// The point `off` meters to the side of the center line, seen from above.
pub fn beside(z: f64, off: f64) -> Vec2 {
    let sl = path_dx(z);
    let n = 1. / 1f64.hypot(sl);
    v2(path_x(z) + off * n, z - off * sl * n)
}

/// Patterns on the ground come round again after this many meters.
const WRAP: f64 = 3072.;

pub fn wrap(z: f64) -> f64 {
    modulo(z, WRAP)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `street_at` does in shaders/bounce_grid.wgsl.
    #[test]
    fn waves_go_on_from_anywhere() {
        for z in [-1e6, 0., 95., 2690., 1e7] {
            let [a, b] = waves(z);
            for farther in [-190., 0., 200.] {
                let x = 92. * (a + farther / 318.).sin() + 30. * (b + farther / 151.).sin();
                assert!((x - path_x(z + farther)).abs() < 1e-6);
            }
        }
    }
}
