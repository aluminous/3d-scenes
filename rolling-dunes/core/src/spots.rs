//! Finds places to look from on a new land. Of each place on the land of the scene it is known how the ground rises and falls
//! round about it, near and far, and most of all where it looks. The best place on another land is where the ground does so
//! most nearly in the same way. As the wind blows the same way there, the light then falls just as well. The great dune has to
//! be a great one there, too, so for that place it counts first what stands against the sky, whichever way one has to look.

use crate::land::{Land, Level, N};
use crate::lookouts::{FALLEN, LOOKOUT};
use crate::places::{Place, Which, PLACES};
use crate::work::Work;

/// Which way one looks, against the way of the place, in degrees, and how much that counts.
const TURNS: [(f32, f32); 14] = [
    (0., 1.),
    (-9., 1.),
    (9., 1.),
    (-18., 1.),
    (18., 1.),
    (-28., 0.7),
    (28., 0.7),
    (-45., 0.4),
    (45., 0.4),
    (-75., 0.2),
    (75., 0.2),
    (110., 0.15),
    (180., 0.15),
    (250., 0.15),
];
/// And how far, in cells.
const FAR: [f32; 12] = [2., 3.5, 6., 9., 14., 20., 30., 45., 70., 110., 180., 280.];
const MANY: usize = TURNS.len() * FAR.len();
/// The finer squares only tell about what is close by.
const NEAR: usize = 8;

/// The place that shows a single dune against the sky, and how much it counts if that skyline is off by a degree, squared.
pub const DUNE: usize = 0;
const OFF: f32 = 0.1;
/// Its skyline is known every so many degrees, so many times to both sides of the middle.
const STEP: usize = 3;
const SIDE: usize = 10;
/// As far as that something stands against the sky, in meters, and nearer than that it does not belong to it.
const LINE: [f32; 2] = [60., 1500.];

/// How high the ground is round about a place, against that below it, for each square of the land from the widest on.
type Sight = Vec<[f32; MANY]>;

/// Where to look at the ground if one looks that way: so many meters away, how far that is, and how much it counts.
fn spread(to: f32, cell: f32) -> impl Iterator<Item = ([f32; 2], f32, f32)> {
    TURNS.iter().flat_map(move |(turn, much)| {
        let (s, c) = (to + turn).to_radians().sin_cos();
        FAR.iter().map(move |far| ([c * far * cell, s * far * cell], far * cell, *much))
    })
}

/// Where to look for the skyline: so many meters away, and how far that is.
fn ways(to: f32) -> impl Iterator<Item = ([f32; 2], f32)> {
    let (s, c) = to.to_radians().sin_cos();
    std::iter::successors(Some(LINE[0]), |far| Some(far * 1.1))
        .take_while(|far| *far < LINE[1])
        .map(move |far| ([c * far, s * far], far))
}

/// How far a skyline is from that of the great dune, in degrees, squared. Both begin on the left.
fn off(line: impl Iterator<Item = f32>, known: &[f32]) -> f32 {
    // the middle is always in the picture
    let much = |k: usize| if k.abs_diff(SIDE) <= 4 { 1. } else { 0.5 };
    let (mut sum, mut all) = (0., 0.);
    for (k, (a, b)) in line.zip(known).enumerate() {
        sum += much(k) * (a - b).powi(2).min(25.);
        all += much(k);
    }
    sum / all
}

/// The numbers that `sights` makes.
fn numbers() -> impl DoubleEndedIterator<Item = i16> {
    include_bytes!("../data/sights.bin").chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]))
}

/// The skyline of the great dune, in degrees above the eye: from the left to the right.
fn dune() -> Vec<f32> {
    let mut line: Vec<f32> = numbers().rev().take(2 * SIDE + 1).map(|v| f32::from(v) / 100.).collect();
    line.reverse();
    line
}

/// The same for all places on the land of the scene, as the program holds it: `sights` makes it.
fn known(place: usize) -> Sight {
    let mut numbers = numbers();
    let mut next = || {
        let squares = numbers.next().unwrap_or(0);
        (0..squares).map(|_| std::array::from_fn(|_| f32::from(numbers.next().unwrap_or(0)) / 100.)).collect::<Sight>()
    };
    for _ in 0..place {
        next();
    }
    next()
}

/// What `known` and `dune` read, made from the land of the scene.
pub fn sights(land: impl Fn(Which) -> Land) -> Vec<u8> {
    let mut out: Vec<i16> = vec![];
    for p in &PLACES {
        let land = land(p.land);
        let here = land.height(p.at[0], p.at[1]);
        out.push(land.levels.len() as i16);
        for level in land.levels.iter() {
            let high = |by: [f32; 2]| land.height(p.at[0] + by[0], p.at[1] + by[1]) - here;
            out.extend(spread(p.to, level.cell).map(|(by, ..)| (high(by) * 100.).round() as i16));
        }
    }
    let p = &PLACES[DUNE];
    // finer squares would show it sharper than the wide one that is searched
    let land = land(p.land);
    let wide = Land::new(land.levels[..1].to_vec(), land.outcrops.clone(), land.wind);
    let high = |q: [f32; 2]| wide.height(p.at[0] + q[0], p.at[1] + q[1]);
    let eye = high([0.; 2]) + p.up;
    let left = p.to + (SIDE * STEP) as f32;
    out.extend((0..=2 * SIDE).map(|k| (above(left - (k * STEP) as f32, eye, high) * 100.).round() as i16));
    out.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// How unlike it is that the ground lies higher by `rise`, so far away, and not by `wanted`: an angle, as the eye sees it,
/// squared.
fn unlikely(rise: f32, wanted: f32, far: f32, cell: f32) -> f32 {
    ((rise - wanted) / (far + 4. * cell)).powi(2).min(0.06)
}

/// How unlike the ground is to what is known of a place, for every spot of a grid: `n` of them each way, `by` cells apart, from
/// the cell `first` on. `to`: which way one looks there.
#[allow(clippy::too_many_arguments)]
async fn unlike(
    level: &Level,
    to: f32,
    sight: &[f32; MANY],
    first: [i32; 2],
    n: usize,
    by: i32,
    round: bool,
    work: &mut Work,
) -> Vec<f32> {
    let on = |k: i32| if round { k.rem_euclid(N as i32) } else { k.clamp(0, N as i32 - 1) } as usize;
    let here: Vec<f32> = (0..n * n)
        .map(|i| {
            let [x, y] = [first[0] + (i % n) as i32 * by, first[1] + (i / n) as i32 * by];
            level.heights[on(y) * N + on(x)]
        })
        .collect();
    let mut sum = vec![0f32; n * n];
    let most = if round { FAR.len() } else { NEAR };
    for (k, (to, far, much)) in spread(to, level.cell).enumerate() {
        if k % FAR.len() >= most {
            continue;
        }
        let to = to.map(|v| (v / level.cell).round() as i32);
        for j in 0..n {
            let row = &level.heights[on(first[1] + j as i32 * by + to[1]) * N..][..N];
            for i in 0..n {
                let rise = row[on(first[0] + i as i32 * by + to[0])] - here[j * n + i];
                sum[j * n + i] += much * unlikely(rise, sight[k], far, level.cell);
            }
            work.step(n as u32 / 512 + 1).await;
        }
    }
    sum
}

/// How high the skyline stands above the eye there, in degrees. `high`: the ground so many meters away.
fn above(to: f32, eye: f32, high: impl Fn([f32; 2]) -> f32) -> f32 {
    ways(to).map(|(by, far)| (high(by) - eye) / far).fold(f32::MIN, f32::max).atan().to_degrees()
}

/// Where a great dune stands against the sky as on the land of the scene, one of each second cell of the land, and how far one
/// has to turn there to see it: such a dune is as good from any side. `bad`: what speaks against standing on one of them and
/// looking some way.
async fn great(land: &Level, bad: impl Fn(usize, f32) -> f32, work: &mut Work) -> (usize, f32) {
    /// One in so many is tried, each way, and round so many of the best all of them are.
    const APART: usize = 4;
    const BEST: usize = 300;
    const ROUND: usize = 360 / STEP;
    let (n, p, dune, sight) = (N / 2, &PLACES[DUNE], dune(), known(DUNE));
    // cells are counted from the one below the eye
    let cells = |by: [f32; 2]| by.map(|v| (v / land.cell).round() as i32 as usize);
    // which ones to look at for the skyline, and how far away they are: from the middle on to the right
    let round: Vec<Vec<_>> =
        (0..ROUND).map(|k| ways(p.to - (k * STEP) as f32).map(|(by, far)| (cells(by), far)).collect()).collect();
    let high = |i: usize, [dx, dy]: [usize; 2]| {
        let [x, y] = [(i % n * 2).wrapping_add(dx) % N, (i / n * 2).wrapping_add(dy) % N];
        land.heights[y * N + x]
    };
    let above = |i: usize, way: &[([usize; 2], f32)]| {
        let eye = high(i, [0; 2]) + p.up;
        way.iter().map(|(by, far)| (high(i, *by) - eye) / far).fold(f32::MIN, f32::max).atan().to_degrees()
    };
    // by so many steps to the left
    let on = |k: usize, turn: usize| (k + 2 * ROUND - SIDE - turn) % ROUND;
    let mut all = vec![];
    for i in (0..n * n).filter(|i| i % APART == 0 && i / n % APART == 0) {
        let line: Vec<f32> = round.iter().map(|way| above(i, way)).collect();
        let turns = (0..ROUND).map(|turn| (off((0..=2 * SIDE).map(|k| line[on(k, turn)]), &dune), turn));
        let (least, turn) = turns.min_by(|a, b| a.0.total_cmp(&b.0)).expect("some way");
        all.push((OFF * least + bad(i, p.to + (turn * STEP) as f32), i, turn));
        work.step(16).await;
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = (f32::MAX, 0, 0);
    for (_, first, turn) in all.into_iter().take(BEST) {
        // and how the ground rises and falls there
        let to = p.to + (turn * STEP) as f32;
        let ground: Vec<_> =
            spread(to, land.cell).map(|(by, far, much)| (cells(by), far, much)).zip(&sight[0]).collect();
        for k in 0..APART * APART {
            let by = [k % APART, k / APART].map(|k| k + n - APART / 2);
            let i = (first / n + by[1]) % n * n + (first % n + by[0]) % n;
            let here = high(i, [0; 2]);
            let unlike = |((by, far, much), wanted): &(([usize; 2], f32, f32), &f32)| {
                much * unlikely(high(i, *by) - here, **wanted, *far, land.cell)
            };
            let line = off((0..=2 * SIDE).map(|k| above(i, &round[on(k, turn)])), &dune);
            let sum = OFF * line + ground.iter().map(unlike).sum::<f32>() + bad(i, to);
            if sum < best.0 {
                best = (sum, i, turn);
            }
            work.step(4).await;
        }
    }
    let turned = (best.2 * STEP) as f32;
    (best.1, if turned > 180. { turned - 360. } else { turned })
}

/// The least of what is round about, up to `r` spots away, on a land that goes round.
async fn least(v: &[f32], n: usize, r: usize, work: &mut Work) -> Vec<f32> {
    let mut v = v.to_vec();
    for step in [1, n] {
        let other = if step == 1 { n } else { 1 };
        let mut next = Vec::with_capacity(n * n);
        for j in 0..n {
            next.extend((j * n..(j + 1) * n).map(|i| {
                let (k, line) = (i / step % n, i / other % n * other);
                (0..=2 * r).map(|d| v[line + (k + n + d - r) % n * step]).fold(f32::MAX, f32::min)
            }));
            work.step(((n * r) >> 7) as u32).await;
        }
        v = next;
    }
    v
}

/// Which places belong together on a piece of land: the first one tells where its finer squares are.
pub fn of(which: Which) -> &'static [usize] {
    match which {
        Which::Star => &[0],
        Which::Crest => &[4, 1, 2, 5, 7],
        Which::Pan => &[6, 3],
        // these are found in another way (`lookouts.rs`)
        Which::Rocks => &[LOOKOUT, FALLEN],
    }
}

/// How far apart they may be, in meters, if they share the finer squares.
const TOGETHER: f32 = 130.;

/// Where the places of a piece of land are on another one, as far as its widest square tells, and how far one has to turn there,
/// against how it is known. `rocky`: how many rocks there are, 0 to 1.
pub async fn find(
    which: Which,
    land: &Level,
    rocky: impl Fn(f32, f32) -> f32,
    work: &mut Work,
) -> (Vec<(usize, [f32; 2])>, f32) {
    let n = N / 2;
    let step = 2. * land.cell;
    let at = |i: usize| [(i % n) as f32 * step, (i / n) as f32 * step];
    let mut bare = Vec::with_capacity(n * n);
    for j in 0..n {
        bare.extend((0..n).map(|i| rocky(i as f32 * step, j as f32 * step)));
        work.step(n as u32 / 3).await;
    }
    // rocks close by, or far ahead
    let rocks_at = |i: usize, to: f32, far: f32| {
        let (s, c) = to.to_radians().sin_cos();
        let on = |v: f32| (v / step).round().rem_euclid(n as f32) as usize % n;
        bare[on((i / n) as f32 * step + s * far) * n + on((i % n) as f32 * step + c * far)]
    };
    // what speaks against a spot: one stands on sand, away from rocks
    let bad = |i: usize| {
        let close = [0., 0.25, 0.5, 0.75].map(|k| rocks_at(i, k * 360., 8. * land.cell));
        0.5 * close.iter().fold(rocks_at(i, 0., 0.), |a, b| a.max(*b)) + 0.5 * land.bare(at(i))
    };
    if which == Which::Star {
        // and none hides the great dune
        let before =
            |i: usize, to: f32| [150., 300., 450., 600.].map(|far| rocks_at(i, to, far)).into_iter().fold(0., f32::max);
        let (i, turned) = great(land, |i, to| bad(i) + 0.5 * before(i, to), work).await;
        return (vec![(DUNE, at(i))], turned);
    }
    let mut maps: Vec<(usize, Vec<f32>)> = vec![];
    for place in of(which) {
        let p = &PLACES[*place];
        let mut v = unlike(land, p.to, &known(*place)[0], [0; 2], n, 2, true, work).await;
        for (i, v) in v.iter_mut().enumerate() {
            if i % n == 0 {
                work.step(n as u32 / 5).await;
            }
            *v += bad(i);
            // where one looks far some rocks are welcome
            let ahead: &[f32] = match place {
                1 => &[1500., 2200., 3000.],
                3 => &[180., 300., 450.],
                _ => &[],
            };
            let seen = ahead.iter().map(|far| rocks_at(i, p.to, *far)).fold(0., f32::max);
            *v += 0.02 * (1. - seen) * f32::from(u8::from(!ahead.is_empty()));
        }
        maps.push((*place, v));
    }
    let best = |v: &[f32]| (0..n * n).min_by(|a, b| v[*a].total_cmp(&v[*b])).expect("a land");
    let mut found = vec![];
    if which == Which::Pan {
        found.extend(maps.iter().map(|(place, v)| (*place, at(best(v)))));
        return (found, 0.);
    }
    // where the first one is good, and the others are not far
    let r = (TOGETHER / step) as usize;
    let mut all = maps[0].1.clone();
    for (_, v) in &maps[1..] {
        all.iter_mut().zip(least(v, n, r, work).await).for_each(|(a, b)| *a += 0.6 * b);
    }
    let first = best(&all);
    found.push((maps[0].0, at(first)));
    for (place, v) in &maps[1..] {
        let near = (0..(2 * r + 1).pow(2)).map(|k| {
            let [dx, dy] = [k % (2 * r + 1), k / (2 * r + 1)].map(|d| d as f32 - r as f32);
            let i = (first / n + n + dy as usize) % n * n + (first % n + n + dx as usize) % n;
            let i = if dx < 0. || dy < 0. {
                let on = |a: usize, d: f32| (a as i32 + d as i32).rem_euclid(n as i32) as usize;
                on(first / n, dy) * n + on(first % n, dx)
            } else {
                i
            };
            (v[i], [dx, dy])
        });
        let (_, by) = near.min_by(|a, b| a.0.total_cmp(&b.0)).expect("some spot");
        // it may lie beyond the edge of the land, which goes round
        let from = at(first);
        found.push((*place, [0, 1].map(|k| from[k] + by[k] * step)));
    }
    (found, 0.)
}

/// The same place more exactly, as a finer square tells: up to `reach` meters away. `turned`: as `find` says. `k`: which square
/// from the widest on.
pub async fn finer(
    place: usize,
    turned: f32,
    at: [f32; 2],
    level: &Level,
    k: usize,
    reach: f32,
    work: &mut Work,
) -> [f32; 2] {
    let known = known(place);
    let (Some(sight), true) = (known.get(k), level.window().weight(at[0], at[1]) > 0.) else { return at };
    let by = ((reach / level.cell / 40.).ceil() as i32).max(1);
    let n = 2 * (reach / level.cell / by as f32) as usize + 1;
    let first = [0, 1].map(|k| ((at[k] - level.corner[k]) / level.cell).round() as i32 - (n / 2) as i32 * by);
    let v = unlike(level, PLACES[place].to + turned, sight, first, n, by, false, work).await;
    let half = (n / 2) as f32;
    // no farther than need be
    let cost = |i: usize| {
        let d = ((i % n) as f32 - half).hypot((i / n) as f32 - half) / half.max(1.);
        let at = [0, 1].map(|k| level.corner[k] + (first[k] + [i % n, i / n][k] as i32 * by) as f32 * level.cell);
        v[i] * (1. + 0.15 * d) + 0.002 * d + 0.5 * level.bare(at)
    };
    let i = (0..n * n).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).expect("some spot");
    [0, 1].map(|k| level.corner[k] + (first[k] + [i % n, i / n][k] as i32 * by) as f32 * level.cell)
}

/// The place there, with its slip face, if it has one, and turned so that the great dune stands where it should. `turned`: as
/// `find` says.
pub fn place(number: usize, turned: f32, at: [f32; 2], land: &Land) -> Place {
    let old = &PLACES[number];
    let mut p = Place { at, to: old.to + turned, noon: old.noon + turned, ..*old };
    if number == DUNE {
        /// So many degrees more, as the spot has been moved a little since then.
        const MOST: i32 = 12;
        let known = dune();
        let high = |q: [f32; 2]| land.height(at[0] + q[0], at[1] + q[1]);
        let eye = high([0.; 2]) + p.up;
        // from the left to the right, a degree apart
        let steps = (SIDE * STEP) as i32 + MOST;
        let line: Vec<f32> = (-steps..=steps).map(|k| above(p.to - k as f32, eye, high)).collect();
        let bad = |turn: &i32| off(line[(MOST - turn) as usize..].iter().step_by(STEP).copied(), &known);
        let turn = (-MOST..=MOST).min_by(|a, b| bad(a).total_cmp(&bad(b))).expect("some way") as f32;
        (p.to, p.noon) = (p.to + turn, p.noon + turn);
    }
    if let Some((edge, down, every)) = old.slides {
        // up from where the edge was seen from here, to where it is
        let guess = [0, 1].map(|k| at[k] + edge[k] - old.at[k]);
        let slope = |q: [f32; 2]| {
            let d = 1.;
            [
                (land.height(q[0] + d, q[1]) - land.height(q[0] - d, q[1])) / (2. * d),
                (land.height(q[0], q[1] + d) - land.height(q[0], q[1] - d)) / (2. * d),
            ]
        };
        let (s, c) = down.to_radians().sin_cos();
        // the steep face nearest to that
        let steep = (0..160)
            .map(|k| if k % 2 == 0 { k as f32 / 4. } else { -(k as f32) / 4. })
            .map(|far| [guess[0] + c * far, guess[1] + s * far])
            .find(|q| {
                let g = slope(*q);
                g[0].hypot(g[1]) > 0.55 && g[0] * c + g[1] * s < 0.
            });
        p.slides = steep.map(|mut q| {
            let g = slope(q);
            let to = [-g[0], -g[1]].map(|v| v / g[0].hypot(g[1]));
            for _ in 0..400 {
                let g = slope(q);
                if g[0].hypot(g[1]) < 0.45 {
                    break;
                }
                q = [0, 1].map(|k| q[k] - to[k] * 0.25);
            }
            (q, to[1].atan2(to[0]).to_degrees(), every)
        });
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::load;
    use crate::work::now;
    use std::f32::consts::TAU;

    /// What the program holds about the places is still true.
    #[test]
    fn sights_are_up_to_date() {
        let now = sights(load);
        assert!(now == include_bytes!("../data/sights.bin"), "run: blow sights");
    }

    /// The great dune is a great one on any land that has one: a single hill 75 m high among waves of 5 m, as nobody else sees
    /// it but who stands in the right place.
    #[test]
    fn a_great_dune_is_found() {
        let hill = [2600f32, 5100.];
        let (cell, all) = (8., 8. * N as f32);
        let heights = (0..N * N).map(|i| {
            let p = [i % N, i / N].map(|v| v as f32 * cell);
            let far = [0, 1].map(|k| (p[k] - hill[k] + all / 2.).rem_euclid(all) - all / 2.);
            let far = far[0].hypot(far[1]);
            let waves = 2.5 * (p[0] * TAU * 28. / all).sin() * (p[1] * TAU * 9. / all).cos();
            waves + 75. * (-(far / 170.).powi(2)).exp()
        });
        let level = Level { cell, corner: [0.; 2], heights: heights.collect(), skin: Default::default() };
        let (found, turned) = now(find(Which::Star, &level, |_, _| 0., &mut Work::default()));
        let (number, at) = found[0];
        let p = place(number, turned, at, &Land::new(vec![level.into()], [].into(), [1., 0.]));
        let to = [0, 1].map(|k| hill[k] - at[k]);
        let (far, aside) = (to[0].hypot(to[1]), to[1].atan2(to[0]).to_degrees() - p.to);
        let aside = (aside + 180.).rem_euclid(360.) - 180.;
        println!("from {far:.0} m away, {aside:.0} degrees to the left of the middle");
        assert!((350. ..900.).contains(&far) && aside.abs() < 8.);
    }

    /// Whoever stands a little beside the place turns toward the great dune, and the sun with them.
    #[test]
    fn the_great_dune_stays_in_the_picture() {
        let (land, old) = (load(Which::Star), &PLACES[DUNE]);
        for right in [-90f32, -45., 0., 45., 90.] {
            let by = crate::film::turned([0., right], old.to);
            let p = place(DUNE, 0., [0, 1].map(|k| old.at[k] + by[k]), &land);
            let turned = p.to - old.to;
            println!("{right} m to the right: turned by {turned} degrees");
            // it is 560 m away
            assert!((turned - (right / 560.).atan().to_degrees()).abs() < 4. && p.noon - old.noon == turned);
        }
    }

    /// On the land of the scene the places are found where they are, or somewhere just as good.
    #[test]
    fn places_are_found_again() {
        for which in [Which::Star, Which::Crest] {
            let land = load(which);
            let (found, turned) = now(find(which, &land.levels[0], |_, _| 0., &mut Work::default()));
            for (place, at) in found {
                let p = PLACES[place].at;
                let far = (at[0] - p[0]).hypot(at[1] - p[1]);
                println!("{}: {far:.0} m away, turned by {turned}", PLACES[place].name);
                // from there the great dune is a little farther round
                assert!(far < 60. && turned.abs() < 7., "{}: {at:?}, not {p:?}", PLACES[place].name);
            }
        }
    }
}
