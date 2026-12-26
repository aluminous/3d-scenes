//! Grows the land of the scene. `cargo run --release -p grow -- erg|pan OUT` works in OUT and picks up what is already there.
mod bare;
mod dust;
mod picture;
mod ripples;
mod rocks;
mod sim;
mod slips;

use rayon::prelude::*;
use rocks::rock;
use rolling_dunes::pack::{pack, Grid, MOST};
use rolling_dunes::rocks::{noise, Outcrop, ERG, PAN};
use sim::{cascade, settle, slide, Around, Land, Sim, Wind};
use std::time::Instant;

// the land was grown with these rounded turns, and other digits would grow another land
#[allow(clippy::approx_constant)]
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
    let part = |a: &[f32]| from.part(a, n, cell, corner);
    let (ground, rock) = (part(&from.ground()), part(&from.rock));
    let sand = ground.iter().zip(&rock).map(|(g, r)| (g - r).max(0.)).collect();
    Land { n, cell, sand, rock, round }
}

/// How far below the hollows between the dunes the hard ground lies: the wind never gets down to it.
const DEEP: f32 = 30.;

/// Puts other rocks into the sand, and hard ground `deep` below 0. The surface stays, except where rock looks out.
fn set(land: &mut Land, corner: [f32; 2], all: &[Outcrop], deep: f32) {
    let n = land.n;
    let ground = land.ground();
    let cell = land.cell;
    land.rock.par_iter_mut().enumerate().for_each(|(i, r)| {
        let (x, y) = ((i % n) as f32 * cell + corner[0], (i / n) as f32 * cell + corner[1]);
        *r = rock(all, x, y, cell * 1.5, deep);
    });
    for i in 0..n * n {
        land.sand[i] = (ground[i] - land.rock[i]).max(0.);
    }
}

/// Low waves in the sand, or the wind has nothing to begin with where it lies flat. `long`: from one to the next, against
/// the side of a cell; `high`: in meters, more or less.
fn stir(land: &mut Land, long: f32, high: f32) {
    let waves = numbers(land.n, land.cell, 1., long, 0.10, 33);
    land.sand.iter_mut().zip(waves).for_each(|(s, w)| {
        if *s > 5. {
            *s += (w - 1.) * high;
        }
    });
}

fn blow(
    name: &str,
    land: &mut Land,
    around: Option<&Around>,
    steps: usize,
    slides: usize,
    wind: impl Fn(usize) -> Wind,
) -> Vec<f32> {
    let sim = Sim::new(land.n);
    let (start, before) = (Instant::now(), land.sand.iter().map(|v| f64::from(*v)).sum::<f64>());
    let mut flux = vec![];
    for i in 0..steps {
        flux = sim.step(land, wind(i), around).flux;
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

/// A part of the land on a finer grid, and what the wind does to it there: above all, sharper crests. `more`: gives it
/// something to begin with, so that small dunes grow, too.
fn window(from: Around, at: [f32; 2], cell: f32, rocks: &[Outcrop], wind: f32, more: bool, path: &str) -> Land {
    kept(path, 1024, cell, false).unwrap_or_else(|| {
        let mut land = finer(from.land, 1024, cell, from.corner, false);
        set(&mut land, at, rocks, DEEP);
        settle(&mut land);
        if more {
            stir(&mut land, 18., 0.9);
        }
        blow(path, &mut land, Some(&from), 140, 0, |i| Wind {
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
    let half: Vec<f32> = (0..n * n / 4)
        .map(|i| {
            let i = i / (n / 2) * 2 * n + i % (n / 2) * 2;
            [i, i + 1, i + n, i + n + 1].iter().map(|k| (land.sand[*k] / (land.cell * 0.4)).min(1.)).sum::<f32>() / 4.
        })
        .collect();
    let mut ground = land.ground();
    bare::cover(&mut ground, &half, n, land.round);
    let grid = Grid::new(n, &ground, step);
    assert!(grid.values.iter().all(|v| *v < MOST), "too high for steps this small");
    pack(&grid, &mut bytes);
    println!("{path}: {} KB", bytes.len() / 1024);
    std::fs::write(path, bytes).expect("cannot write");
}

/// Corners of the finer squares: 2048, 512 and 256 meters wide.
const ERG_NEAR: [[f32; 2]; 3] = [[5256., 2880.], [6016., 3648.], [6032., 3784.]];
const ERG_STAR: [[f32; 2]; 2] = [[672., -824.], [1312., 128.]];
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
        "once" => {
            for (name, round) in [
                ("erg", true),
                ("erg-near", false),
                ("erg-near-fine", false),
                ("erg-feet", false),
                ("erg-star", false),
                ("erg-star-fine", false),
                ("pan", true),
                ("pan-near", false),
            ] {
                let path = format!("{data}/{name}.bin");
                let all = std::fs::read(&path).expect("no such land");
                let mut rest = &all[12..];
                let (h, thin) = (rolling_dunes::pack::unpack(&mut rest), rolling_dunes::pack::unpack(&mut rest));
                let (mut ground, thin) = (h.numbers(), thin.numbers());
                let before = ground.clone();
                bare::cover(&mut ground, &thin, 1024, round);
                let most = before.iter().zip(&ground).map(|(a, b)| a - b).fold(0f32, f32::max);
                let grid = Grid::new(1024, &ground, h.step);
                let mut bytes = all[..12].to_vec();
                pack(&grid, &mut bytes);
                println!(
                    "{name}: {} KB, before {} KB; rock stood {most:.1} m out",
                    bytes.len() / 1024,
                    all.len() / 1024
                );
                std::fs::write(&path, bytes).expect("cannot write");
            }
        }
        "ripples" => {
            let grid = Grid::new(ripples::N, &ripples::ripples(), 1. / 100.);
            let mut bytes = vec![];
            pack(&grid, &mut bytes);
            println!("ripples: {} KB", bytes.len() / 1024);
            std::fs::write(format!("{data}/ripples.bin"), bytes).expect("cannot write");
        }
        "erg" => {
            // the giants, by winds from three sides over thousands of years. There is not the same sand everywhere
            let path = format!("{out}/giants.f32");
            let giants = kept(&path, 512, 16., true).unwrap_or_else(|| {
                let sand = numbers(512, 16., 50., 90., 0.10, 5);
                let more = numbers(512, 16., 1., 300., 0.14, 8);
                let sand = sand.iter().zip(&more).map(|(a, b)| a * b.clamp(0.15, 2.2)).collect();
                let mut land = Land { n: 512, cell: 16., sand, rock: vec![0.; 512 * 512], round: true };
                blow("giants", &mut land, None, 900, 6, |i| {
                    let season = i / 60;
                    let r = noise(season as f32 + 0.5, 0.5, 77);
                    Wind {
                        to: [10., 130., 250.][season % 3] + 70. * (r - 0.5),
                        strength: 1.25,
                        dt: 100.,
                        reach: 14.,
                        creep: 1.2,
                    }
                });
                keep(&path, &land);
                land
            });
            // younger dunes run over them and between them, before the wind that blows now
            let path = format!("{out}/erg.f32");
            let erg = kept(&path, 1024, 8., true).unwrap_or_else(|| {
                let mut land = finer(&giants, 1024, 8., [0., 0.], true);
                // the giants grew on hard ground, which kept them apart. From here on there is sand everywhere
                set(&mut land, [0., 0.], &ERG, DEEP);
                stir(&mut land, 14., 4.);
                blow("erg", &mut land, None, 900, 6, |i| Wind {
                    to: sway(i, ERG_WIND, 30.),
                    strength: 1.25,
                    dt: 6.,
                    reach: 5.,
                    creep: 0.6,
                });
                keep(&path, &land);
                land
            });
            let mut erg = erg;
            slips::lay(&mut erg, false);
            store(&format!("{data}/erg.bin"), &erg, [0., 0.], 0.01);
            // and where people look closely the same goes on, finer and finer
            let part = |name: String, from: Around, at: [f32; 2], cell: f32| {
                let path = format!("{out}/{name}.f32");
                let mut land = window(from, at, cell, &ERG, ERG_WIND, cell > 1., &path);
                slips::lay(&mut land, true);
                store(&format!("{data}/{name}.bin"), &land, at, 0.0015 + cell * 0.002);
                land
            };
            let from = |corner| Around { land: &erg, corner, around: None };
            let less = |a: [f32; 2], b: [f32; 2]| [a[0] - b[0], a[1] - b[1]];
            std::thread::scope(|s| {
                s.spawn(move || {
                    let [wide, fine] = ERG_STAR;
                    let around = from(wide);
                    let land = part("erg-star".into(), around, wide, 2.);
                    let corner = less(fine, wide);
                    part("erg-star-fine".into(), Around { land: &land, corner, around: Some(&around) }, fine, 0.5);
                });
                let [wide, fine, finest] = ERG_NEAR;
                let around = from(wide);
                let land = part("erg-near".into(), around, wide, 2.);
                let around = Around { land: &land, corner: less(fine, wide), around: Some(&around) };
                let land = part("erg-near-fine".into(), around, fine, 0.5);
                let around = Around { land: &land, corner: less(finest, fine), around: Some(&around) };
                part("erg-feet".into(), around, finest, 0.25);
            });
        }
        "pan" => {
            // one wind and plenty of sand: ridges that wind and join like rows of crescents
            let path = format!("{out}/ridges.f32");
            let ridges = kept(&path, 512, 4., true).unwrap_or_else(|| {
                let sand = numbers(512, 4., DEEP, 14., 0.032, 21);
                let mut land = Land { n: 512, cell: 4., sand, rock: vec![-DEEP; 512 * 512], round: true };
                set(&mut land, [0., 0.], &PAN, DEEP);
                blow("ridges", &mut land, None, 300, 6, |i| Wind {
                    to: sway(i, PAN_WIND, 22.),
                    strength: 1.25,
                    dt: 6.4,
                    reach: 4.,
                    creep: 0.7,
                });
                keep(&path, &land);
                land
            });
            let path = format!("{out}/pan.f32");
            let pan = kept(&path, 1024, 2., true).unwrap_or_else(|| {
                let mut land = finer(&ridges, 1024, 2., [0., 0.], true);
                set(&mut land, [0., 0.], &PAN, DEEP);
                stir(&mut land, 20., 0.8);
                blow("pan", &mut land, None, 160, 6, |i| Wind {
                    to: sway(i, PAN_WIND, 18.),
                    strength: 1.25,
                    dt: 1.6,
                    reach: 2.,
                    creep: 0.6,
                });
                keep(&path, &land);
                land
            });
            store(&format!("{data}/pan.bin"), &pan, [0., 0.], 0.005);
            let from = Around { land: &pan, corner: PAN_NEAR, around: None };
            let near = window(from, PAN_NEAR, 0.5, &PAN, PAN_WIND, false, &format!("{out}/pan-near.f32"));
            store(&format!("{data}/pan-near.bin"), &near, PAN_NEAR, 0.002);
        }
        _ => panic!("erg or pan"),
    }
}
