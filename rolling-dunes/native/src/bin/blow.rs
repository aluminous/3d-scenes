//! Makes a land as the scene does it, and writes what comes of it:
//!
//!     blow erg|pan SEED OUT [CELL X Y]…
//!
//!     blow again erg|pan OLD.f32 OUT STEPS [CELL X Y]…
//!
//! lays the bedrock of the scene under a land that was grown without it. With 0 STEPS only the finer squares are made.
//!
//!     blow sights
//!
//! has to be run after the land or a place of the scene has changed (`core/src/spots.rs`).
//!
//! `OUT.f32` holds the sand and then the rock of all of it, `OUT.bin` its surface as the scene reads it, `OUT-1.f32` that of the first finer square around a point, and so
//! on. SEED 0 is the land of the scene.
use native::*;
use rolling_dunes::make::{Again, Ground, Grown, Kind, Making, Recipe, DEEP, PIECE};
use rolling_dunes::pack::{pack, Grid, MOST};
use rolling_dunes::wind::Works;
use rolling_dunes::Gpu;
use std::rc::Rc;
use std::time::Instant;

fn again(args: &[String]) {
    let [kind, old, out, steps, rest @ ..] = args else { panic!("again erg|pan OLD.f32 OUT STEPS") };
    let kind = if kind == "erg" { Kind::Erg } else { Kind::Pan };
    let recipe = Rc::new(Recipe::first(kind));
    let all: Vec<f32> = (std::fs::read(old).expect("no such land").chunks_exact(4))
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    let n = 1024;
    let (sand, rock) = all.split_at(n * n);
    // where it had other rocks
    let stone: Vec<bool> = rock.iter().map(|r| *r > -20.).collect();
    let cell = recipe.bed.side / n as f32;
    let corner = [0.; 2];
    let before = Ground { size: [n; 2], cell, corner, sand: sand.to_vec(), rock: rock.to_vec(), round: true, stone };
    let (gpu, _) = pollster::block_on(open());
    let start = Instant::now();
    let works = Rc::new(Works::new(&gpu));
    let steps: usize = steps.parse().expect("a number");
    if steps == 0 {
        let land = recipe.lay([n; 2], cell, corner, true, &before.heights(), DEEP);
        return look(&gpu, Grown::new(&gpu, works, recipe, land), out, rest);
    }
    let begun = recipe.under(&before.sands(), &before.stone);
    let mut again = Again::new(&gpu, works.clone(), recipe.clone(), begun, steps);
    let ground = loop {
        if let Some(ground) = again.go_on(&gpu, PIECE) {
            break ground.clone();
        }
        wait(&gpu.device);
    };
    println!("{:.0} s", start.elapsed().as_secs_f32());
    write(&ground, format!("{out}.f32"));
    look(&gpu, Grown::new(&gpu, works, recipe, ground), out, rest);
}

/// Finer squares.
fn look(gpu: &Gpu, mut grown: Grown, out: &str, rest: &[String]) {
    let rest: Vec<f32> = rest.iter().map(|v| v.parse().expect("a number")).collect();
    for (k, w) in rest.chunks_exact(3).enumerate() {
        let start = Instant::now();
        grown.look(gpu, w[0], [w[1], w[2]]);
        while !grown.go_on(gpu, PIECE) {
            wait(&gpu.device);
        }
        println!("{:.0} s", start.elapsed().as_secs_f32());
        write(grown.grounds().last().expect("a land"), format!("{out}-{}.f32", k + 1));
    }
}

fn write(g: &Ground, path: String) {
    let all: Vec<u8> = g.sand.iter().chain(&g.rock).flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(&path, all).expect("cannot write");
    // and as the scene reads it
    let mut bytes: Vec<u8> = [g.cell, g.corner[0], g.corner[1]].iter().flat_map(|v| v.to_le_bytes()).collect();
    let grid =
        Grid::new(g.size[0], &g.sands(), if g.round { 0.0025 + g.cell * 0.001 } else { 0.0015 + g.cell * 0.002 });
    assert!(grid.values.iter().all(|v| *v < MOST), "too high for steps this small");
    pack(&grid, &mut bytes);
    std::fs::write(path.replace(".f32", ".bin"), bytes).expect("cannot write");
    println!("{path}: {} m cells from {:?}", g.cell, g.corner);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args[0] == "sights" {
        let to = concat!(env!("CARGO_MANIFEST_DIR"), "/../core/data/sights.bin");
        return std::fs::write(to, rolling_dunes::sights()).expect("cannot write");
    }
    if args[0] == "again" {
        return again(&args[1..]);
    }
    let [kind, seed, out, rest @ ..] = &args[..] else { panic!("erg|pan SEED OUT [CELL X Y]…") };
    let kind = if kind == "erg" { Kind::Erg } else { Kind::Pan };
    let seed: u32 = seed.parse().expect("a number");
    let (gpu, card) = pollster::block_on(open());
    let recipe = Rc::new(if seed == 0 { Recipe::first(kind) } else { Recipe::new(kind, seed) });
    println!("{card}: {:?}, {} rocks", recipe.bed, recipe.rocks.len());
    let start = Instant::now();
    let works = Rc::new(Works::new(&gpu));
    let mut making = Making::new(works.clone(), recipe.clone());
    let ground = loop {
        if let Some(ground) = making.go_on(&gpu, PIECE, usize::MAX) {
            break ground;
        }
        wait(&gpu.device);
        eprint!("\r{:3.0} %", making.share() * 100.);
    };
    println!("\r{:.0} s", start.elapsed().as_secs_f32());
    write(&ground, format!("{out}.f32"));
    look(&gpu, Grown::new(&gpu, works, recipe, ground), out, rest);
}
