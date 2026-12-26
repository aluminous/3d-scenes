//! Grows the land of the scene. `cargo run --release -p grow -- erg|pan OUT` works in OUT and picks up what is already there.
mod dust;
mod picture;
mod ripples;
mod rocks;
mod sim;

use rayon::prelude::*;
use rocks::{noise, rock, Outcrop};
use rolling_dunes::pack::{pack, Grid};
use sim::{cascade, settle, slide, Land, Sim, Wind};
use std::time::Instant;

fn numbers(n: usize, cell: f32, deep: f32, uneven: f32, rough: f32, seed: u32) -> Vec<f32> {
    // smooth noise that joins at the edges: a few waves of random direction
    let waves: Vec<[f32; 4]> = (0..90)
        .map(|i| {
            let r = |k| noise(i as f32 * 1.7 + 0.5, k as f32 * 3.1 + 0.5, seed);
            let turns = 1. + r(1) * n as f32 * cell / (9. * uneven);
            let a = r(2) * std::f32::consts::TAU;
            [(turns * a.cos()).round(), (turns * a.sin()).round(), r(3) * 6.283, r(4)]
        })
        .collect();
    (0..n * n)
        .into_par_iter()
        .map(|i| {
            let (x, y) = ((i % n) as f32 / n as f32 * 6.2832, (i / n) as f32 / n as f32 * 6.2832);
            let s: f32 = waves.iter().map(|w| (w[0] * x + w[1] * y + w[2]).sin() * w[3]).sum();
            (deep * (1. + s * rough)).max(0.)
        })
        .collect()
}

/// The same land on a finer grid: a window into it, or all of it.
fn finer(from: &Land, n: usize, cell: f32, corner: [f32; 2], round: bool) -> Land {
    let pick = |a: &[f32]| -> Vec<f32> {
        (0..n * n)
            .into_par_iter()
            .map(|i| {
                let x = ((i % n) as f32 * cell + corner[0]) / from.cell;
                let y = ((i / n) as f32 * cell + corner[1]) / from.cell;
                from.curve(a, x, y)
            })
            .collect()
    };
    let (ground, rock) = (pick(&from.ground()), pick(&from.rock));
    let sand = ground.iter().zip(&rock).map(|(g, r)| (g - r).max(0.)).collect();
    Land { n, cell, sand, rock, round }
}

/// Puts another shape of rock under the sand. Its surface stays where the sand was thicker.
fn set(land: &mut Land, corner: [f32; 2], all: &[Outcrop], sea: f32) {
    let n = land.n;
    let ground = land.ground();
    let cell = land.cell;
    land.rock.par_iter_mut().enumerate().for_each(|(i, r)| {
        let (x, y) = ((i % n) as f32 * cell + corner[0], (i / n) as f32 * cell + corner[1]);
        *r = rock(all, x, y, cell * 1.5) + sea;
    });
    // where there was sand there still is, except where rock looks out
    for i in 0..n * n {
        land.sand[i] = (ground[i] - land.rock[i]).max(0.);
    }
}

fn blow(name: &str, land: &mut Land, steps: usize, slides: usize, wind: impl Fn(usize) -> Wind) -> Vec<f32> {
    let sim = Sim::new(land.n);
    let (start, before) = (Instant::now(), land.sand.iter().map(|v| f64::from(*v)).sum::<f64>());
    let mut flux = vec![];
    for i in 0..steps {
        flux = sim.step(land, wind(i)).flux;
        if slides > 0 {
            slide(land, slides);
        } else {
            cascade(land);
            if i % 28 == 27 {
                settle(land);
            }
        }
    }
    let (rounds, steep) = settle(land);
    println!("{name}: came to rest after {rounds} rounds, {:.2} % still too steep", steep * 100.);
    let after = land.sand.iter().map(|v| f64::from(*v)).sum::<f64>();
    let h = land.ground();
    let (lo, hi) = h.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    println!(
        "{name}: {steps} steps in {:.0} s, {:.1} m from top to bottom, sand kept {:.4}",
        start.elapsed().as_secs_f32(),
        hi - lo,
        after / before
    );
    flux
}

fn keep(path: &str, land: &Land) {
    let all: Vec<u8> = land.sand.iter().chain(&land.rock).flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(path, all).expect("cannot write");
    picture::save(&path.replace(".f32", ".png"), land, &[]);
}

fn kept(path: &str, n: usize, cell: f32, round: bool) -> Option<Land> {
    let all = std::fs::read(path).ok()?;
    let v: Vec<f32> = all.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    (v.len() == 2 * n * n).then(|| Land { n, cell, sand: v[..n * n].to_vec(), rock: v[n * n..].to_vec(), round })
}

/// Where the wind of the scene blows to, in degrees from x toward y.
const ERG_WIND: f32 = 35.;
const PAN_WIND: f32 = 80.;

fn pan_rocks() -> Vec<Outcrop> {
    let o = |x, y, along, long, wide, top| Outcrop { at: [x, y], along, half: [long, wide], top };
    vec![
        o(420., 1500., 15., 95., 34., 27.),
        o(560., 1610., 40., 34., 18., 14.),
        o(1650., 520., 70., 120., 40., 33.),
        o(1480., 1700., 120., 70., 26., 21.),
        o(300., 480., 95., 60., 24., 18.),
    ]
}

/// The rocks of the great sand sea, in meters from its corner.
fn erg_rocks() -> Vec<Outcrop> {
    let o = |x, y, along, long, wide, top| Outcrop { at: [x, y], along, half: [long, wide], top };
    vec![
        o(900., 1250., 25., 170., 62., 74.),
        o(1130., 1420., 40., 70., 38., 60.),
        o(2650., 820., 100., 210., 70., 78.),
        o(2380., 2250., 155., 90., 45., 66.),
        o(3350., 2950., 60., 190., 80., 84.),
        o(3130., 3180., 20., 60., 32., 62.),
        o(1500., 3300., 130., 150., 55., 72.),
        o(700., 2700., 75., 80., 40., 62.),
        o(3700., 1500., 10., 110., 50., 70.),
    ]
}

/// A part of the land on a finer grid, and what the wind does to it there: above all, sharper crests.
fn window(from: &Land, corner: [f32; 2], at: [f32; 2], cell: f32, rocks: &[Outcrop], wind: f32, path: &str) -> Land {
    kept(path, 1024, cell, false).unwrap_or_else(|| {
        let mut land = finer(from, 1024, cell, [at[0] - corner[0], at[1] - corner[1]], false);
        set(&mut land, at, rocks, 0.);
        settle(&mut land);
        blow(path, &mut land, 140, 0, |i| Wind {
            to: sway(i * 2, wind, 20.),
            strength: 1.25,
            dt: 0.5 * cell * cell,
            reach: 5.,
            creep: 0.6,
        });
        keep(path, &land);
        land
    })
}

/// Writes a square of land for the scene to read (`land::read`).
fn store(path: &str, land: &Land, corner: [f32; 2], step: f32) {
    let n = land.n;
    let mut bytes = vec![];
    for v in [land.cell, corner[0], corner[1]] {
        bytes.extend(v.to_le_bytes());
    }
    let grid = Grid::new(n, &land.ground(), step);
    assert!(grid.values.iter().all(|v| *v < 65535), "too high for steps this small");
    pack(&grid, &mut bytes);
    let half: Vec<f32> = (0..n * n / 4)
        .map(|i| {
            let i = i / (n / 2) * 2 * n + i % (n / 2) * 2;
            [i, i + 1, i + n, i + n + 1].iter().map(|k| (land.sand[*k] / (land.cell * 0.4)).min(1.)).sum::<f32>() / 4.
        })
        .collect();
    pack(&Grid::new(n / 2, &half, 1. / 32.), &mut bytes);
    println!("{path}: {} KB", bytes.len() / 1024);
    std::fs::write(path, bytes).expect("cannot write");
}

/// Corners of the finer squares.
const ERG_NEAR: [f32; 2] = [1788., 988.];
const ERG_TOP: [f32; 2] = [1400., 1330.];
const ERG_STAR: [f32; 2] = [500., 0.];
const ERG_FEET: [f32; 2] = [2112., 1168.];
const PAN_NEAR: [f32; 2] = [450., 962.];

/// A wind that sways round a direction.
fn sway(i: usize, to: f32, by: f32) -> f32 {
    to + by * (0.7 * (i as f32 / 57.).sin() + 0.3 * (i as f32 / 19.).sin())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [what, out] = &args[..] else { panic!("light|ripples|erg|pan OUT") };
    std::fs::create_dir_all(out).expect("cannot write there");
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../core/data");
    match what.as_str() {
        "light" => {
            let all: Vec<u8> = dust::dust().iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(format!("{data}/dust.bin"), all).expect("cannot write");
        }
        "ripples" => {
            let grid = Grid::new(ripples::N, &ripples::ripples(), 1. / 100.);
            let mut bytes = vec![];
            pack(&grid, &mut bytes);
            println!("ripples: {} KB", bytes.len() / 1024);
            std::fs::write(format!("{data}/ripples.bin"), bytes).expect("cannot write");
        }
        "erg" => {
            // the great dunes, by winds from three sides
            let path = format!("{out}/great.f32");
            let great = kept(&path, 512, 8., true).unwrap_or_else(|| {
                let sand = numbers(512, 8., 34., 90., 0.10, 5);
                let mut land = Land { n: 512, cell: 8., sand, rock: vec![0.; 512 * 512], round: true };
                set(&mut land, [0., 0.], &erg_rocks(), 0.);
                blow("great dunes", &mut land, 1300, 6, |i| {
                    let season = i / 70;
                    let r = noise(season as f32 + 0.5, 0.5, 77);
                    Wind {
                        to: [10., 130., 250.][season % 3] + 70. * (r - 0.5),
                        strength: 1.25,
                        dt: 25.6,
                        reach: 8.,
                        creep: 0.7,
                    }
                });
                keep(&path, &land);
                land
            });
            // smaller dunes run over them before the wind that blows now
            let path = format!("{out}/erg.f32");
            let erg = kept(&path, 1024, 4., true).unwrap_or_else(|| {
                let mut land = finer(&great, 1024, 4., [0., 0.], true);
                set(&mut land, [0., 0.], &erg_rocks(), 0.);
                blow("erg", &mut land, 260, 6, |i| Wind {
                    to: sway(i, ERG_WIND, 35.),
                    strength: 1.25,
                    dt: 5.,
                    reach: 3.,
                    creep: 0.5,
                });
                keep(&path, &land);
                land
            });
            store(&format!("{data}/erg.bin"), &erg, [0., 0.], 0.01);
            // and where people look closely the same goes on, finer
            let near = window(&erg, [0., 0.], ERG_NEAR, 1., &erg_rocks(), ERG_WIND, &format!("{out}/erg-near.f32"));
            store(&format!("{data}/erg-near.bin"), &near, ERG_NEAR, 0.004);
            for (name, at) in [("top", ERG_TOP), ("star", ERG_STAR)] {
                let part = window(&erg, [0., 0.], at, 1., &erg_rocks(), ERG_WIND, &format!("{out}/erg-{name}.f32"));
                store(&format!("{data}/erg-{name}.bin"), &part, at, 0.004);
            }
            let feet = window(&near, ERG_NEAR, ERG_FEET, 0.25, &erg_rocks(), ERG_WIND, &format!("{out}/erg-feet.f32"));
            store(&format!("{data}/erg-feet.bin"), &feet, ERG_FEET, 0.0015);
        }
        "pan" => {
            // heaps of sand on bare ground, that the wind turns into crescents
            let path = format!("{out}/pan.f32");
            let pan = kept(&path, 1024, 2., true).unwrap_or_else(|| {
                let n = 1024;
                let heaps: Vec<[f32; 4]> = (0..46)
                    .map(|i| {
                        let r = |k: i32| noise(i as f32 * 2.3 + 0.5, k as f32 * 1.9 + 0.5, 21);
                        [r(1) * 2.2 - 0.6, r(2) * 2.2 - 0.6, 22. + 46. * r(3) * r(4), 0.13]
                    })
                    .collect();
                let sand = (0..n * n)
                    .into_par_iter()
                    .map(|i| {
                        let (x, y) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
                        let near = |a: f32, b: f32| (a - b - (a - b).round()) * n as f32 * 2.;
                        heaps
                            .iter()
                            .map(|h| {
                                let r2 = (near(x, h[0]).powi(2) + near(y, h[1]).powi(2)) / (h[2] * h[2]);
                                h[2] * h[3] * 1.6 * (-r2).exp()
                            })
                            .sum()
                    })
                    .collect();
                let mut land = Land { n, cell: 2., sand, rock: vec![0.; n * n], round: true };
                set(&mut land, [0., 0.], &pan_rocks(), 0.);
                blow("pan", &mut land, 900, 5, |i| Wind {
                    to: sway(i, PAN_WIND, 14.),
                    strength: 1.25,
                    dt: 1.6,
                    reach: 2.,
                    creep: 0.7,
                });
                keep(&path, &land);
                land
            });
            store(&format!("{data}/pan.bin"), &pan, [0., 0.], 0.005);
            let near = window(&pan, [0., 0.], PAN_NEAR, 0.5, &pan_rocks(), PAN_WIND, &format!("{out}/pan-near.f32"));
            store(&format!("{data}/pan-near.bin"), &near, PAN_NEAR, 0.002);
        }
        _ => panic!("erg or pan"),
    }
}
