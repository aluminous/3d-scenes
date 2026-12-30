//! Makes a land as the scene does it, and writes what comes of it:
//!
//!     blow erg|pan SEED OUT [CELL X Y]…
//!
//!     blow again erg|pan OLD.f32 OUT STEPS [CELL X Y]…
//!
//! lays the bedrock of the scene under a land that was grown without it. With 0 STEPS only the finer squares are made.
//!
//!     blow bed erg|pan SEED OUT.f32
//!
//! writes only what lies under the sand: how high the hard ground is, with the rocks on it, at 1024 x 1024 points.
//!
//!     blow sights
//!
//! has to be run after the land or a place of the scene has changed (`core/src/spots.rs`).
//!
//! `OUT.f32` holds the sand and then the rock of all of it, `OUT.red` how red it is, `OUT.bin` its surface as the scene reads
//! it, `OUT-1.f32` that of the first finer square around a point, and so on. SEED 0 is the land of the scene. With `SAND=1`
//! or 2 there is less of it, and the ground shows.
use native::*;
use rolling_dunes::land::{self, Level, SKIN};
use rolling_dunes::make::{Again, Floor, Ground, Grown, Kind, Making, Origin, Recipe, Sand, PIECE};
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
    // `grow` writes how thick the loose sand is and how red, then how red its surface, and what lies below; `blow` the last two
    let numbers = |ending| {
        let all = std::fs::read(old.replace(".f32", ending)).ok()?;
        Some(all.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect::<Vec<f32>>())
    };
    let red = match (numbers(".red"), numbers(".dye")) {
        (Some(v), _) => v.chunks_exact(2).map(|v| [v[0], v[1]]).collect(),
        (_, Some(v)) => (0..n * n)
            .map(|i| {
                let [loose, red, top, below] = [0, 1, 2, 3].map(|k| v[k * n * n + i]);
                [top, below + (red - below) * (1. - (-loose / 2.).exp())]
            })
            .collect(),
        _ => vec![],
    };
    let before = Ground {
        size: [n; 2],
        cell,
        corner,
        sand: sand.to_vec(),
        rock: rock.to_vec(),
        round: true,
        stone,
        floor: Floor::DEEP,
        red,
    };
    let (gpu, _) = open();
    let start = Instant::now();
    let works = Rc::new(Works::new(&gpu));
    let steps: usize = steps.parse().expect("a number");
    if steps == 0 {
        let land = recipe.lay([n; 2], cell, corner, true, &before.sands(), Floor::DEEP, 0.);
        let land = Ground { red: before.red, ..land };
        return look(&gpu, Grown::new(&gpu, works, recipe, land), out, rest);
    }
    let mut begun = recipe.under(&before.sands(), &before.stone);
    begun.0.red = before.red.clone();
    let mut again = Again::new(&gpu, works.clone(), recipe.clone(), begun, steps);
    let ground = loop {
        if let Some(ground) = again.go_on(&gpu, PIECE) {
            break ground.clone();
        }
        wait(&gpu.device);
    };
    println!("{:.0} s", start.elapsed().as_secs_f32());
    write(&ground, None, format!("{out}.f32"));
    look(&gpu, Grown::new(&gpu, works, recipe, ground), out, rest);
}

/// Finer squares.
fn look(gpu: &Gpu, mut grown: Grown, out: &str, rest: &[String]) {
    let mut last = level(grown.grounds().last().expect("a land"), None);
    let rest: Vec<f32> = rest.iter().map(|v| v.parse().expect("a number")).collect();
    for (k, w) in rest.chunks_exact(3).enumerate() {
        let start = Instant::now();
        grown.look(gpu, w[0], [w[1], w[2]]);
        while !grown.go_on(gpu, PIECE, usize::MAX) {
            wait(&gpu.device);
        }
        println!("{:.0} s", start.elapsed().as_secs_f32());
        last = write(grown.grounds().last().expect("a land"), Some(&last), format!("{out}-{}.f32", k + 1));
    }
}

/// As the scene has it. `wider`: the square around it.
fn level(g: &Ground, wider: Option<&Level>) -> Level {
    land::level(g.cell, g.corner, g.sands(), g.whole_skin(wider))
}

fn write(g: &Ground, wider: Option<&Level>, path: String) -> Level {
    let all: Vec<u8> = g.sand.iter().chain(&g.rock).flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(&path, all).expect("cannot write");
    if !g.red.is_empty() {
        let red: Vec<u8> = g.red.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(path.replace(".f32", ".red"), red).expect("cannot write");
    }
    // and as the scene reads it
    let mut bytes: Vec<u8> = [g.cell, g.corner[0], g.corner[1]].iter().flat_map(|v| v.to_le_bytes()).collect();
    let grid =
        Grid::new(g.size[0], &g.sands(), if g.round { 0.0025 + g.cell * 0.001 } else { 0.0015 + g.cell * 0.002 });
    assert!(grid.values.iter().all(|v| *v < MOST), "too high for steps this small");
    pack(&grid, &mut bytes);
    let level = level(g, wider);
    // nobody sees a smaller step
    for (skin, step) in [(&level.skin.red, 80.), (&level.skin.cover, 255.)].iter().filter(|s| !s.0.is_empty()) {
        let numbers: Vec<f32> = skin.iter().map(|v| f32::from(*v) / 255.).collect();
        pack(&Grid::new(SKIN, &numbers, 1. / step), &mut bytes);
    }
    std::fs::write(path.replace(".f32", ".bin"), bytes).expect("cannot write");
    println!("{path}: {} m cells from {:?}", g.cell, g.corner);
    if g.floor.shows {
        let bare = g.sand.iter().zip(&g.rock).filter(|(s, r)| **s < 0.05 && **r <= g.floor.high).count();
        println!("  {:.0} % of it bare", bare as f32 / g.sand.len() as f32 * 100.);
    }
    level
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
    if args[0] == "bed" {
        let kind = if args[1] == "erg" { Kind::Erg } else { Kind::Pan };
        let seed = args[2].parse().expect("a number");
        let recipe = if seed == 0 { Recipe::first(kind) } else { Recipe::new(kind, seed) };
        let (n, floor) = (land::N, Floor { high: -200., shows: true });
        let g = recipe.lay([n; 2], recipe.bed.side / n as f32, [0.; 2], true, &vec![-200.; n * n], floor, 0.);
        let all: Vec<u8> = g.rock.iter().flat_map(|v| v.to_le_bytes()).collect();
        return std::fs::write(&args[3], all).expect("cannot write");
    }
    let [kind, seed, out, rest @ ..] = &args[..] else { panic!("erg|pan SEED OUT [CELL X Y]…") };
    let kind = if kind == "erg" { Kind::Erg } else { Kind::Pan };
    let seed: u32 = seed.parse().expect("a number");
    let (gpu, card) = open();
    let start = Instant::now();
    let works = Rc::new(Works::new(&gpu));
    let sand = std::env::var("SAND").map_or(Sand::Deep, |v| Sand::ALL[v.parse::<usize>().expect("a number")]);
    let mut making = if seed == 0 && sand == Sand::Deep {
        Making::new(works.clone(), Rc::new(Recipe::first(kind)))
    } else {
        let file: &[u8] = match kind {
            Kind::Erg => include_bytes!("../../../core/data/erg.bin"),
            Kind::Pan => include_bytes!("../../../core/data/pan.bin"),
        };
        Making::of(works.clone(), kind, Origin { seed, sand }, file)
    };
    let recipe = making.recipe.clone();
    println!("{card}: {:?}, {} rocks", recipe.bed, recipe.rocks.len());
    let ground = loop {
        if let Some(ground) = making.go_on(&gpu, PIECE, usize::MAX) {
            break ground;
        }
        wait(&gpu.device);
        eprint!("\r{:3.0} %", making.share() * 100.);
    };
    println!("\r{:.0} s", start.elapsed().as_secs_f32());
    write(&ground, None, format!("{out}.f32"));
    look(&gpu, Grown::new(&gpu, works, recipe, ground), out, rest);
}
