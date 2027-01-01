//! The maze has no end, and a wallpaper wanders through it for months. So no block of it may stop the program, however rare that is:
//! here many of them are laid out and furnished, and some are built with all that is drawn of them.

use poolrooms::faces::faces;
use poolrooms::lists::Lists;
use poolrooms::maze::{Kind, Level, Maze};
use poolrooms::mesh::mesh;
use poolrooms::near::Maze as _;
use poolrooms::scene::QUALITIES;
use poolrooms::tiles::{BLOCK, CHUNK};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

/// The n-th block: first all of those on seven levels that the slideshow knows (`picks::FAR`), then what lies beyond them.
fn block(n: i32) -> (i32, [i32; 2]) {
    let (deep, n) = (n % 7, n / 7);
    // a stride that has nothing in common with the width, so that a few blocks are already spread over all of them
    let n = n / 14641 * 14641 + (n % 14641 * 4999) % 14641;
    (deep, [n % 121 - 60, n / 121 - 60])
}

/// What is asked about a block before anybody gets there.
fn furnish(maze: &Maze, block: [i32; 2]) {
    let plan = maze.plan(block);
    let count = |kind: Kind| plan.rooms.iter().filter(|r| r.kind == kind).count();
    assert_eq!((count(plan.landmark), count(Kind::Landing)), (1, 1), "landmarks and landings");
    let hall = plan.rooms.iter().find(|r| r.kind == plan.landmark).unwrap();
    assert!(hall.area() >= 20, "a landmark of {} cells", hall.area());
    let spots = maze.spots(block);
    assert!(!spots.is_empty() && spots.iter().all(|s| s.eye.iter().chain(&s.to).all(|v| v.is_finite())), "{spots:?}");
    for (id, room) in plan.rooms.iter().enumerate() {
        let here = (block, id);
        let exits = maze.exits(here);
        assert!(!exits.is_empty(), "no way out of a {:?}", room.kind);
        for exit in exits {
            assert!(maze.exits(exit.to).iter().any(|e| e.to == here && e.mid == exit.mid), "no way back: {exit:?}");
        }
    }
}
/// How much coarser than asked for the light of a chunk gets at most, because there is so much in it.
fn build(maze: &Maze, block: [i32; 2]) -> f64 {
    let side = BLOCK / CHUNK;
    let mut most = 1_f64;
    for i in 0..side * side {
        let works = maze.build([block[0] * side + i % side, block[1] * side + i / side]);
        let mut sheets = faces(&works.solid, &works.paints);
        sheets.extend(works.sheets);
        let lists = Lists::new(&works.solid);
        assert!(lists.parts(0).iter().all(|(_, bytes)| !bytes.is_empty()));
        for care in QUALITIES.map(|q| q.care) {
            let made = mesh(works.solid.at, &sheets, &works.lamps, care.side, care.spacing);
            assert!(!made.corners.is_empty() && (made.above.len() + made.under.len()).is_multiple_of(3));
            most = most.max(made.spacing / care.spacing);
        }
    }
    most
}

/// `BLOCKS` and `BUILT` ask for more of them than what a quick look takes. The first 102487 are all there are in the slideshow.
#[test]
fn no_block_stops_the_program() {
    let asked = |name: &str, usual: i32| std::env::var(name).map_or(usual, |v| v.parse().expect("a number"));
    let (blocks, built) = (asked("BLOCKS", 3000), asked("BUILT", 60));
    let next = AtomicI32::new(0);
    let (faults, coarsest) = (Mutex::new(vec![]), Mutex::new(1_f64));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                if n >= blocks {
                    break;
                }
                let (deep, block) = block(n);
                let maze = Maze::new(Level { seed: 7, deep });
                let done = catch_unwind(AssertUnwindSafe(|| {
                    furnish(&maze, block);
                    if n < built {
                        let coarse = build(&maze, block);
                        let mut most = coarsest.lock().unwrap();
                        *most = most.max(coarse);
                    }
                }));
                if let Err(why) = done {
                    let why = why.downcast_ref::<String>().cloned();
                    faults.lock().unwrap().push(format!("level {deep}, block {block:?}: {}", why.unwrap_or_default()));
                }
            });
        }
    });
    let faults = faults.into_inner().unwrap();
    println!(
        "{} of {blocks} blocks have a fault; light is up to {} times as coarse",
        faults.len(),
        coarsest.lock().unwrap()
    );
    faults.iter().take(20).for_each(|f| println!("    {f}"));
    assert!(faults.is_empty());
}
