//! Makes a land as the scene does it, and writes what comes of it:
//!
//!     blow erg|pan SEED OUT [CELL X Y]…
//!
//!     blow again erg|pan OLD.f32 OUT STEPS [CELL X Y]…
//!
//! lays the bedrock of the scene under a land that was grown without it. With 0 STEPS only the finer squares are made, and with
//! `ride` in their place small dunes are laid over it first (`core/src/riders.rs`).
//!
//!     blow bed erg|pan SEED OUT.f32
//!
//! writes only what lies under the sand: how high the hard ground is, with the rocks on it, at 1024 x 1024 points.
//!
//!     blow tops erg|pan OUT.f32
//!
//! writes how high the land of the scene is with all rocks as they are drawn, and then without them, at 2048 x 2048 points.
//! Also tells which walls have splinters that hang on nothing.
//!
//!     blow lookouts erg|pan [X/Y]
//!
//! tells which places among the rocks would be found on a land of the scene (`core/src/lookouts.rs`), or only near a point.
//!
//!     blow ways erg|pan crest|stones|ridge OUT SITE [MANY]
//!
//! finds ways to fly near a site of the land of the scene (`core/src/track.rs`), so MANY of each kind (4), and tells how badly
//! each goes. `OUT.f32` holds how high the sand lies round it, how high rock stands above that and how bare the ground is, each
//! at 640 x 640 points a meter apart; `OUT.txt` where each way is after each second.
//!
//!     blow sights
//!     blow worths
//!
//! have to be run after the land or a place of the scene has changed (`core/src/spots.rs`), and the second also after the
//! score of a view has (`core/src/day.rs`).
//!
//! `OUT.f32` holds the sand and then the rock of all of it, `OUT.red` how red it is, `OUT.bin` its surface as the scene reads
//! it, `OUT-1.f32` that of the first finer square around a point, and so on. SEED 0 is the land of the scene. With `SAND=1`
//! or 2 there is less of it, and the ground shows.
use native::*;
use rolling_dunes::land::{self, Level, SKIN};
use rolling_dunes::make::{Again, Floor, Ground, Grown, Kind, Making, Origin, Recipe, Sand, PIECE};
use rolling_dunes::pack::{pack, Grid, MOST};
use rolling_dunes::places::Which;
use rolling_dunes::relief::Relief;
use rolling_dunes::rocks;
use rolling_dunes::sites::{self, What};
use rolling_dunes::track::Kind as Way;
use rolling_dunes::wind::Works;
use rolling_dunes::work::{now, Work};
use rolling_dunes::Gpu;
use std::rc::Rc;
use std::time::Instant;

/// Ways near one of the sites of a land.
fn ways(which: Which, what: What, out: &str, site: usize, many: u32) {
    let mut land = rolling_dunes::load(which);
    let start = Instant::now();
    let all = now(sites::find(what, &land, &mut Work::default()));
    println!("{} sites after {:.0} ms", all.len(), start.elapsed().as_secs_f32() * 1000.);
    for (i, s) in all.iter().enumerate().take(12) {
        println!("  {i}: {:.0?}, along {:.0}, worth {:.2}", s.at, s.along, s.worth);
    }
    let site = sites::finer(all[site], &land);
    land.rocks = rolling_dunes::tops(&land, site.at);
    let start = Instant::now();
    let relief = now(Relief::new(&land, site.at, &mut Work::default()));
    println!("the relief took {:.0} ms", start.elapsed().as_secs_f32() * 1000.);
    const SIDE: usize = 640;
    let point = |i: usize| [i % SIDE, i / SIDE].map(|v| v as f32 - SIDE as f32 / 2.);
    let points = (0..SIDE * SIDE).map(|i| [site.at[0] + point(i)[0], site.at[1] + point(i)[1]]);
    let points: Vec<[f32; 2]> = points.collect();
    let kinds: [&dyn Fn([f32; 2]) -> f32; 3] =
        [&|p| land.height(p[0], p[1]), &|p| relief.rock(p), &|p| land.levels[0].bare(p)];
    let bytes: Vec<u8> = kinds.iter().flat_map(|k| points.iter().flat_map(|p| k(*p).to_le_bytes())).collect();
    std::fs::write(format!("{out}.f32"), bytes).expect("cannot write");
    let jobs: Vec<(Way, u32)> =
        Way::ALL.into_iter().filter(|k| k.suits(what)).flat_map(|k| (0..many).map(move |c| (k, c))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found = std::sync::Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some((kind, c)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let start = Instant::now();
                    let best = rolling_dunes::best_way(&land, &relief, &site, *kind, *c);
                    let took = start.elapsed().as_secs_f32() * 1000.;
                    found.lock().expect("nobody stops").push((*kind as usize, *c, best, took));
                }
            });
        }
    });
    let mut found = found.into_inner().expect("nobody stops");
    found.sort_by_key(|f| (f.0, f.1));
    let mut told = format!("{} {}\n", site.at[0], site.at[1]);
    for (kind, c, best, took) in found {
        let kind = Way::ALL[kind];
        let Some((bad, track)) = best else {
            println!("{kind:?} {c}: none, {took:.0} ms");
            continue;
        };
        println!("{kind:?} {c}: {bad:.2}, {:.0} s, {took:.0} ms", track.long());
        told += &format!("{kind:?}-{c} {bad:.2} {:.0}", track.heart);
        for t in 0..=track.long() as usize {
            let p = track.at(t as f32);
            told += &format!(" {:.1},{:.1},{:.2},{:.1},{:.1}", p.at[0], p.at[1], p.height, p.to, p.pitch);
        }
        told += "\n";
    }
    std::fs::write(format!("{out}.txt"), told).expect("cannot write");
}

/// All rocks of a land from above.
fn tops(which: Which, out: &str) {
    let land = rolling_dunes::load(which);
    let (n, side) = (2 * land::N, land.levels[0].side());
    let cell = side / n as f32;
    let sand: Vec<f32> = (0..n * n).map(|i| land.height((i % n) as f32 * cell, (i / n) as f32 * cell)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let high = std::sync::Mutex::new(sand.clone());
    let work = || {
        while let Some((i, o)) = {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            land.outcrops.get(i).map(|o| (i, o))
        } {
            let kind = if o.mesa.is_some() { 0 } else { 1 };
            let b = rocks::breaking(*o, i, 0, o.at, kind, [0.; 2], &land).finish();
            let mut high = high.lock().expect("nobody stops");
            for t in &b.triangles {
                let p = t.points.map(|p| p.at);
                let ends = [0, 1].map(|k| {
                    let v = p.map(|p| p[k] / cell);
                    [v[0].min(v[1]).min(v[2]).ceil() as i32, v[0].max(v[1]).max(v[2]).floor() as i32]
                });
                let by = |a: usize, b: usize, q: [f32; 2]| {
                    (p[b][0] - p[a][0]) * (q[1] - p[a][1]) - (p[b][1] - p[a][1]) * (q[0] - p[a][0])
                };
                let all = by(0, 1, [p[2][0], p[2][1]]);
                if all <= 1e-6 {
                    continue;
                }
                for y in ends[1][0]..=ends[1][1] {
                    for x in ends[0][0]..=ends[0][1] {
                        let q = [x as f32 * cell, y as f32 * cell];
                        let w = [by(1, 2, q), by(2, 0, q), by(0, 1, q)];
                        if w.iter().all(|w| *w >= -1e-3) {
                            let z = (0..3).map(|k| w[k] * p[k][2]).sum::<f32>() / all;
                            let k = y.rem_euclid(n as i32) as usize * n + x.rem_euclid(n as i32) as usize;
                            high[k] = high[k].max(z);
                        }
                    }
                }
            }
            drop(high);
            if o.mesa.is_some() {
                splinters(i, &b);
            }
        }
    };
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(work);
        }
    });
    let high = high.into_inner().expect("nobody stops");
    let all: Vec<u8> = high.iter().chain(&sand).flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(out, all).expect("cannot write");
}

/// Tells of the parts of a wall that hang together with few others.
fn splinters(number: usize, b: &rocks::Body) {
    let mut names = std::collections::HashMap::new();
    let mut up: Vec<usize> = vec![];
    fn top(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let walls: Vec<_> = b.triangles.iter().filter(|t| t.own >> 30 != 0).collect();
    let of: Vec<usize> = (walls.iter())
        .map(|t| {
            let k = t.points.map(|p| {
                *names.entry(p.at.map(f32::to_bits)).or_insert_with(|| {
                    up.push(up.len());
                    up.len() - 1
                })
            });
            for j in [1, 2] {
                let (a, b) = (top(&mut up, k[0]), top(&mut up, k[j]));
                up[a] = b;
            }
            k[0]
        })
        .collect();
    let mut many = std::collections::BTreeMap::<usize, (usize, [f32; 3])>::new();
    let mut edges = std::collections::HashMap::<([u32; 3], [u32; 3]), i32>::new();
    let mut ends = std::collections::BTreeMap::<usize, [[f32; 3]; 2]>::new();
    for (t, k) in walls.iter().zip(of) {
        let k = top(&mut up, k);
        let one = many.entry(k).or_insert((0, t.points[0].at));
        one.0 += 1;
        let e = ends.entry(k).or_insert([[f32::MAX; 3], [f32::MIN; 3]]);
        for p in &t.points {
            for i in 0..3 {
                e[0][i] = e[0][i].min(p.at[i]);
                e[1][i] = e[1][i].max(p.at[i]);
            }
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let [a, b] = [a, b].map(|i: usize| t.points[i].at.map(f32::to_bits));
            *edges.entry((a, b)).or_default() += 1;
            *edges.entry((b, a)).or_default() -= 1;
        }
    }
    let mut open = std::collections::BTreeMap::<usize, usize>::new();
    for ((a, _), n) in &edges {
        if *n > 0 {
            *open.entry(top(&mut up, names[a])).or_default() += 1;
        }
    }
    for (k, m) in many.iter().filter(|m| m.1 .0 < 60) {
        let e = ends[k];
        println!(
            "  {} triangles, {} open edges, from {:.1?} to {:.1?}",
            m.0,
            open.get(k).copied().unwrap_or(0),
            e[0],
            e[1]
        );
    }
    let small: Vec<_> = many.values().filter(|m| m.0 < 60).collect();
    println!("{number}: {} triangles in {} parts, {} of them small", walls.len(), many.len(), small.len());
    for (n, at) in small.iter().take(6) {
        println!("    {n} at {:.0} {:.0} {:.0}", at[0], at[1], at[2]);
    }
}

fn again(args: &[String]) {
    let [kind, old, out, steps, rest @ ..] = args else { panic!("again erg|pan OLD.f32 OUT STEPS") };
    let kind = if kind == "erg" { Kind::Erg } else { Kind::Pan };
    let recipe = Rc::new(Recipe::first(kind));
    let all: Vec<f32> = (std::fs::read(old).expect("no such land").chunks_exact(4))
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    let n = 1024;
    let (sand, rock) = all.split_at(n * n);
    let cell = recipe.bed.side / n as f32;
    let corner = [0.; 2];
    // where it had other rocks: they stand on the plate below the sand, and that itself is none, even where it lies bare
    let plate = |i: usize| recipe.bed.high((i % n) as f32 * cell, (i / n) as f32 * cell).max(Floor::DEEP.high);
    let stone: Vec<bool> = rock.iter().enumerate().map(|(i, r)| *r > plate(i)).collect();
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
    let ride = steps == "ride";
    let steps: usize = if ride { 0 } else { steps.parse().expect("a number") };
    if steps == 0 {
        let land = recipe.lay([n; 2], cell, corner, true, &before.sands(), Floor::DEEP, 0.);
        let mut land = Ground { red: before.red, ..land };
        if ride {
            land = made(&gpu, Making::ride(works.clone(), recipe.clone(), land));
            write(&land, None, format!("{out}.f32"));
        }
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

/// What comes of a land in the making.
fn made(gpu: &Gpu, mut making: Making) -> Ground {
    loop {
        if let Some(ground) = making.go_on(gpu, PIECE, usize::MAX) {
            return ground;
        }
        wait(&gpu.device);
        eprint!("\r{:3.0} %", making.share() * 100.);
    }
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
    let skins = [(&level.skin.red, 80.), (&level.skin.cover, 255.)];
    let last = skins.iter().rposition(|s| !s.0.is_empty()).map_or(0, |k| k + 1);
    for (skin, step) in &skins[..last] {
        let numbers: Vec<f32> = skin.iter().map(|v| f32::from(*v) / 255.).collect();
        // one that is not known, before one that is, has no numbers
        pack(&Grid::new(if skin.is_empty() { 0 } else { SKIN }, &numbers, 1. / step), &mut bytes);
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
    if args[0] == "worths" {
        let to = concat!(env!("CARGO_MANIFEST_DIR"), "/../core/data/worths.bin");
        return std::fs::write(to, rolling_dunes::worths()).expect("cannot write");
    }
    if args[0] == "again" {
        return again(&args[1..]);
    }
    if args[0] == "lookouts" {
        let start = Instant::now();
        let which = if args[1] == "erg" { Which::Crest } else { Which::Rocks };
        let near =
            args.get(2).map(|p| p.split_once('/').expect("X/Y")).map(|(x, y)| [x, y].map(|v| v.parse().unwrap()));
        for all in rolling_dunes::lookouts::first(which, near) {
            for (good, p) in all {
                println!(
                    "at={:.0}/{:.0},to={:.0},noon={:.0}  {good:.1}",
                    p.at[0],
                    p.at[1],
                    p.to,
                    p.noon.rem_euclid(360.)
                );
            }
            println!();
        }
        return println!("{:.1} s", start.elapsed().as_secs_f32());
    }
    if args[0] == "ways" {
        let what = match &args[2][..] {
            "crest" => What::Crest,
            "stones" => What::Stones,
            _ => What::Ridge,
        };
        let which = match (&args[1][..], what) {
            ("erg", _) => Which::Crest,
            (_, What::Ridge) => Which::Rocks,
            _ => Which::Pan,
        };
        let number = |k: usize, default| args.get(k).map_or(default, |v| v.parse().expect("a number"));
        return ways(which, what, &args[3], number(4, 0), number(5, 4) as u32);
    }
    if args[0] == "tops" {
        return tops(if args[1] == "erg" { Which::Star } else { Which::Pan }, &args[2]);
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
    let making = if seed == 0 && sand == Sand::Deep {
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
    let ground = made(&gpu, making);
    println!("\r{:.0} s", start.elapsed().as_secs_f32());
    write(&ground, None, format!("{out}.f32"));
    look(&gpu, Grown::new(&gpu, works, recipe, ground), out, rest);
}
