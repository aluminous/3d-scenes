//! Finds places to look from on a new land. Of each place on the land of the scene it is known how the ground rises and falls
//! round about it, near and far, and most of all where it looks. The best place on another land is where the ground does so
//! most nearly in the same way. As the wind blows the same way there, the light then falls just as well.

use crate::land::{Land, Level, N};
use crate::places::{Place, Which, PLACES};
use crate::rocks::Outcrop;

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

/// How high the ground is round about a place, against that below it, for each square of the land from the widest on.
type Sight = Vec<[f32; MANY]>;

fn spread(place: &Place, cell: f32) -> impl Iterator<Item = ([f32; 2], f32, f32)> + '_ {
    TURNS.iter().flat_map(move |(turn, much)| {
        let (s, c) = (place.to + turn).to_radians().sin_cos();
        FAR.iter().map(move |far| ([c * far * cell, s * far * cell], far * cell, *much))
    })
}

/// The same for all places on the land of the scene, as the program holds it: `sights` makes it.
fn known(place: usize) -> Sight {
    let mut numbers = include_bytes!("../data/sights.bin").chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]));
    let mut next = || {
        let squares = numbers.next().unwrap_or(0);
        (0..squares).map(|_| std::array::from_fn(|_| f32::from(numbers.next().unwrap_or(0)) / 100.)).collect::<Sight>()
    };
    for _ in 0..place {
        next();
    }
    next()
}

/// What `known` reads, made from the land of the scene.
pub fn sights(land: impl Fn(Which) -> Land) -> Vec<u8> {
    let mut out: Vec<i16> = vec![];
    for p in &PLACES {
        let land = land(p.land);
        let here = land.height(p.at[0], p.at[1]);
        out.push(land.levels.len() as i16);
        for level in land.levels.iter() {
            let high = |by: [f32; 2]| land.height(p.at[0] + by[0], p.at[1] + by[1]) - here;
            out.extend(spread(p, level.cell).map(|(by, ..)| (high(by) * 100.).round() as i16));
        }
    }
    out.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// How unlike the ground is to what is known of a place, for every spot of a grid: `n` of them each way, `by` cells apart, from
/// the cell `first` on.
fn unlike(
    level: &Level,
    place: usize,
    sight: &[f32; MANY],
    first: [i32; 2],
    n: usize,
    by: i32,
    round: bool,
) -> Vec<f32> {
    let p = &PLACES[place];
    let on = |k: i32| if round { k.rem_euclid(N as i32) } else { k.clamp(0, N as i32 - 1) } as usize;
    let here: Vec<f32> = (0..n * n)
        .map(|i| {
            let [x, y] = [first[0] + (i % n) as i32 * by, first[1] + (i / n) as i32 * by];
            level.heights[on(y) * N + on(x)]
        })
        .collect();
    let mut sum = vec![0f32; n * n];
    let most = if round { FAR.len() } else { NEAR };
    for (k, (to, far, much)) in spread(p, level.cell).enumerate() {
        if k % FAR.len() >= most {
            continue;
        }
        let to = to.map(|v| (v / level.cell).round() as i32);
        // an angle, as the eye sees it
        let scale = 1. / (far + 4. * level.cell);
        let wanted = sight[k];
        for j in 0..n {
            let row = &level.heights[on(first[1] + j as i32 * by + to[1]) * N..][..N];
            for i in 0..n {
                let off = (row[on(first[0] + i as i32 * by + to[0])] - here[j * n + i] - wanted) * scale;
                sum[j * n + i] += much * (off * off).min(0.06);
            }
        }
    }
    sum
}

/// The least of what is round about, up to `r` spots away, on a land that goes round.
fn least(v: &[f32], n: usize, r: usize) -> Vec<f32> {
    let mut v = v.to_vec();
    for step in [1, n] {
        let other = if step == 1 { n } else { 1 };
        v = (0..n * n)
            .map(|i| {
                let (k, line) = (i / step % n, i / other % n * other);
                (0..=2 * r).map(|d| v[line + (k + n + d - r) % n * step]).fold(f32::MAX, f32::min)
            })
            .collect();
    }
    v
}

/// How far the ground ahead reaches above the horizon of an eye 20 m above it, as a slope, up to a kilometer away.
fn rises(land: &Level, at: [f32; 2], to: f32) -> f32 {
    let high = |x: f32, y: f32| {
        let on = |v: f32| (v / land.cell).round().rem_euclid(N as f32) as usize % N;
        land.heights[on(y) * N + on(x)]
    };
    let eye = high(at[0], at[1]) + 20.;
    let mut most = 0f32;
    for turn in [-24., -12., 0., 12., 24.] {
        let (s, c) = (to + turn).to_radians().sin_cos();
        for far in [40., 70., 110., 170., 260., 400., 620., 1000.] {
            most = most.max((high(at[0] + c * far, at[1] + s * far) - eye) / far);
        }
    }
    most
}

/// Which places belong together on a piece of land: the first one tells where its finer squares are.
pub fn of(which: Which) -> &'static [usize] {
    match which {
        Which::Star => &[0],
        Which::Crest => &[4, 1, 2, 5, 7],
        Which::Pan => &[6, 3, 8],
        Which::Flight => &[9],
    }
}

/// How far apart they may be, in meters, if they share the finer squares.
const TOGETHER: f32 = 130.;

/// Where the places of a piece of land are on another one, as far as its widest square tells. `rocky`: how many rocks there are,
/// 0 to 1.
pub fn find(which: Which, land: &Level, rocks: &[Outcrop], rocky: impl Fn(f32, f32) -> f32) -> Vec<(usize, [f32; 2])> {
    let n = N / 2;
    let step = 2. * land.cell;
    let at = |i: usize| [(i % n) as f32 * step, (i / n) as f32 * step];
    let bare: Vec<f32> = (0..n * n).map(|i| rocky((i % n) as f32 * step, (i / n) as f32 * step)).collect();
    // rocks close by, or far ahead
    let rocks_at = |i: usize, to: f32, far: f32| {
        let (s, c) = to.to_radians().sin_cos();
        let on = |v: f32| (v / step).round().rem_euclid(n as f32) as usize % n;
        bare[on((i / n) as f32 * step + s * far) * n + on((i % n) as f32 * step + c * far)]
    };
    let maps: Vec<(usize, Vec<f32>)> = (of(which).iter().filter(|p| **p != 8))
        .map(|place| {
            let p = &PLACES[*place];
            let mut v = unlike(land, *place, &known(*place)[0], [0; 2], n, 2, true);
            for (i, v) in v.iter_mut().enumerate() {
                let close = [0., 0.25, 0.5, 0.75].map(|k| rocks_at(i, k * 360., 8. * land.cell));
                *v += 0.5 * close.iter().fold(rocks_at(i, 0., 0.), |a, b| a.max(*b));
                // where one looks far some rocks are welcome
                let ahead: &[f32] = match place {
                    1 => &[1500., 2200., 3000.],
                    3 => &[180., 300., 450.],
                    _ => &[],
                };
                let seen = ahead.iter().map(|far| rocks_at(i, p.to, *far)).fold(0., f32::max);
                *v += 0.02 * (1. - seen) * f32::from(u8::from(!ahead.is_empty()));
                if *place == 9 {
                    // no dune should stand in the way of somebody who sets out to fly
                    let [x, y] = at(i);
                    // and the finer squares round about have to lie within the land (`flight.rs`)
                    if (4500. ..7000.).contains(&x) && (1500. ..6700.).contains(&y) {
                        *v += 6. * (rises(land, [x, y], p.to) - 0.04).max(0.);
                    } else {
                        *v = f32::MAX;
                    }
                }
            }
            (*place, v)
        })
        .collect();
    let best = |v: &[f32]| (0..n * n).min_by(|a, b| v[*a].total_cmp(&v[*b])).expect("a land");
    let mut found = vec![];
    if which == Which::Pan {
        found.extend(maps.iter().map(|(place, v)| (*place, at(best(v)))));
        found.push((8, before_rocks(land, rocks)));
        return found;
    }
    // where the first one is good, and the others are not far
    let r = (TOGETHER / step) as usize;
    let mut all = maps[0].1.clone();
    for (_, v) in &maps[1..] {
        all.iter_mut().zip(least(v, n, r)).for_each(|(a, b)| *a += 0.6 * b);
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
    found
}

/// Where one stands before a rock as large as can be, with others round about and nothing in the way.
fn before_rocks(land: &Level, rocks: &[Outcrop]) -> [f32; 2] {
    let p = &PLACES[8];
    let (s, c) = p.to.to_radians().sin_cos();
    let side = land.side();
    let away = |a: [f32; 2], o: &Outcrop| {
        [0, 1].map(|k| {
            let d = a[k] - o.at[k];
            d - (d / side).round() * side
        })
    };
    let high = |x: f32, y: f32| {
        let on = |v: f32| (v / land.cell).round().rem_euclid(N as f32) as usize % N;
        land.heights[on(y) * N + on(x)]
    };
    let mut best = (f32::MAX, [0.; 2]);
    for o in rocks.iter().filter(|o| o.half[0] > 12.) {
        // the rock may stand a little to the right, farther or nearer
        for k in 0..30 {
            let far = o.half[0] * 0.6 + o.half[1] * 0.5 + 14. + 9. * (k % 5) as f32;
            let aside = -14. + 6. * (k / 5) as f32;
            let at = [o.at[0] - c * far + s * aside, o.at[1] - s * far - c * aside];
            let mut bad = 0.;
            for r in rocks {
                let d = away(at, r);
                let (ahead, right) = (-d[0] * c - d[1] * s, -d[0] * s + d[1] * c);
                let gap = d[0].hypot(d[1]) - r.half[0];
                if gap < 9. {
                    bad += 1. + (9. - gap) * 0.2;
                } else if ahead > 0. && ahead < 140. && right.abs() < ahead * 0.6 {
                    // more of them, and larger ones, are better
                    bad -= (r.half[1] / ahead).min(0.5);
                }
            }
            let here = high(at[0], at[1]);
            for far in [6., 14., 24.] {
                for turn in [-0.4f32, 0., 0.4] {
                    let (s, c) = (p.to.to_radians() + turn).sin_cos();
                    // no ground in the way, and not a steep one
                    let up = (high(at[0] + c * far, at[1] + s * far) - here) / far;
                    bad += (up.abs() - 0.10).max(0.) * 3.;
                }
            }
            if bad < best.0 {
                best = (bad, at);
            }
        }
    }
    best.1
}

/// The same place more exactly, as a finer square tells: up to `reach` meters away. `k`: which square from the widest on.
pub fn finer(place: usize, at: [f32; 2], level: &Level, k: usize, reach: f32) -> [f32; 2] {
    let known = known(place);
    let (Some(sight), true) = (known.get(k), level.window().weight(at[0], at[1]) > 0.) else { return at };
    let by = ((reach / level.cell / 40.).ceil() as i32).max(1);
    let n = 2 * (reach / level.cell / by as f32) as usize + 1;
    let first = [0, 1].map(|k| ((at[k] - level.corner[k]) / level.cell).round() as i32 - (n / 2) as i32 * by);
    let v = unlike(level, place, sight, first, n, by, false);
    let half = (n / 2) as f32;
    // no farther than need be
    let cost = |i: usize| {
        let d = ((i % n) as f32 - half).hypot((i / n) as f32 - half) / half.max(1.);
        v[i] * (1. + 0.15 * d) + 0.002 * d
    };
    let i = (0..n * n).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).expect("some spot");
    [0, 1].map(|k| level.corner[k] + (first[k] + [i % n, i / n][k] as i32 * by) as f32 * level.cell)
}

/// The place there, with its slip face, if it has one.
pub fn place(number: usize, at: [f32; 2], land: &Land) -> Place {
    let old = &PLACES[number];
    let mut p = Place { at, ..*old };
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

    /// What the program holds about the places is still true.
    #[test]
    fn sights_are_up_to_date() {
        let now = sights(load);
        assert!(now == include_bytes!("../data/sights.bin"), "run: blow sights");
    }

    /// On the land of the scene the places are found where they are, or somewhere just as good.
    #[test]
    fn places_are_found_again() {
        for which in [Which::Star, Which::Crest, Which::Flight] {
            let land = load(which);
            for (place, at) in find(which, &land.levels[0], &[], |_, _| 0.) {
                let p = PLACES[place].at;
                let far = (at[0] - p[0]).hypot(at[1] - p[1]);
                println!("{}: {far:.0} m away", PLACES[place].name);
                assert!(far < 60., "{}: {at:?}, not {p:?}", PLACES[place].name);
            }
        }
    }
}
