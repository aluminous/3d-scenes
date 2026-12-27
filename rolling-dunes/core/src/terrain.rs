//! The land that the scene has now: that which it had from the beginning, or a new one, made from a number (`make.rs`) while
//! somebody waits for it or, more slowly, while they look at something else.

use crate::gpu::Gpu;
use crate::land::{self, Land, Level};
use crate::make::{Ground, Grown, Kind, Making, Recipe};
use crate::map::Sight;
use crate::places::{Place, Which, PLACES};
use crate::rocks::Outcrop;
use crate::spots;
use crate::wind::Works;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn kind(which: Which) -> Kind {
    match which {
        Which::Pan => Kind::Pan,
        Which::Star | Which::Crest => Kind::Erg,
    }
}

/// All of a new land, without its finer squares.
struct Base {
    recipe: Rc<Recipe>,
    ground: Ground,
}

/// A piece of a new land, with its finer squares and the places in it.
struct Piece {
    levels: Arc<[Level]>,
    outcrops: Arc<[Outcrop]>,
    places: Vec<(usize, Place)>,
}

/// The finer squares of each piece: how large their cells are, and where their middle is, seen from the first of the places.
fn squares(which: Which) -> &'static [(f32, [f32; 2])] {
    match which {
        Which::Star => &[(2., [201., -318.]), (0.5, [73., -134.])],
        Which::Crest => &[(2., [90., -40.]), (0.5, [60., -40.]), (0.25, [16., -16.])],
        Which::Pan => &[(0.5, [66., 70.])],
    }
}

enum Stage {
    All(Box<Making>),
    /// The land itself, and the finer squares that are there; then where the places are, as far as is known.
    Finer(Grown, Vec<Level>, Vec<(usize, [f32; 2])>),
}

struct Work {
    which: Which,
    stage: Stage,
}

/// How much the graphics card may do at once: as much as it does in a given time.
struct Pace {
    steps: f32,
    busy: Option<Arc<AtomicBool>>,
    waited: f32,
}

impl Pace {
    /// How many steps to let the wind blow now. `most`: seconds that they may take.
    fn next(&mut self, gpu: &Gpu, dt: f32, most: f32) -> Option<usize> {
        self.waited += dt;
        if let Some(busy) = &self.busy {
            let _ = gpu.device.poll(wgpu::PollType::Poll);
            if busy.load(Ordering::Acquire) {
                return None;
            }
            self.steps = (self.steps * (most / self.waited.max(1e-3)).clamp(0.6, 1.5)).clamp(1., 32.);
        }
        self.busy = None;
        Some(self.steps as usize)
    }

    /// The work has been handed over.
    fn begun(&mut self, gpu: &Gpu) {
        let busy = Arc::new(AtomicBool::new(true));
        self.busy = Some(busy.clone());
        self.waited = 0.;
        gpu.queue.on_submitted_work_done(move || busy.store(false, Ordering::Release));
    }
}

/// One land, new or not.
pub struct Terrain {
    /// 0: the one from the beginning.
    pub seed: u32,
    works: Option<Rc<Works>>,
    bases: [Option<Rc<Base>>; 2],
    pieces: [Option<Piece>; 3],
    work: Option<Work>,
    pace: Pace,
}

impl Terrain {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            works: None,
            bases: [None, None],
            pieces: [None, None, None],
            work: None,
            pace: Pace { steps: 2., busy: None, waited: 0. },
        }
    }

    /// Whether this piece of it can be looked at.
    pub fn has(&self, which: Which) -> bool {
        self.seed == 0 || self.pieces[which as usize].is_some()
    }

    /// The land there. `None`: it is not made yet.
    pub fn land(&self, which: Which) -> Option<Land> {
        if self.seed == 0 {
            return Some(crate::scene::load(which));
        }
        let piece = self.pieces[which as usize].as_ref()?;
        let to = crate::make::TODAY[kind(which) as usize].to_radians();
        Some(Land {
            levels: piece.levels.clone(),
            outcrops: piece.outcrops.clone(),
            rocks: vec![],
            wind: [to.cos(), to.sin()],
        })
    }

    /// A place as it is on this land.
    pub fn place(&self, number: usize) -> Place {
        let there = |p: &Piece| p.places.iter().find(|p| p.0 == number).map(|p| p.1);
        self.pieces[PLACES[number].land as usize].as_ref().and_then(there).unwrap_or(PLACES[number])
    }

    /// How much of a piece is made, 0 to 1.
    pub fn share(&self, which: Which) -> f32 {
        if self.has(which) {
            return 1.;
        }
        let Some(work) = self.work.as_ref().filter(|w| w.which == which) else { return 0. };
        let many = squares(which).len() as f32;
        // what the wind has to do for all of the land, against one finer square
        let all = if self.bases[kind(which) as usize].is_some() { 0. } else { 5. };
        match &work.stage {
            Stage::All(m) => m.share() * all / (all + many),
            Stage::Finer(g, there, _) => {
                let done = there.len() as f32 - 1. + g.share();
                // the land itself is there now
                let all = if there.is_empty() { all } else { 5. };
                (all + done) / (all + many)
            }
        }
        .clamp(0., 0.99)
    }

    /// The land from above, while it is being made (`map.rs`).
    pub fn growing(&self, which: Which, light: f32) -> Option<Sight<'_>> {
        let share = self.share(which);
        Some(match &self.work.as_ref()?.stage {
            Stage::All(m) => Sight { land: m.land(), cell: m.cell(), to: None, share, light },
            Stage::Finer(g, _, places) => {
                let ground = g.grounds().next()?;
                Sight { land: g.land(), cell: ground.cell, to: Some(places[0].1), share, light }
            }
        })
    }

    /// Goes on with this piece, or if it is there already with another one. `most`: seconds of work at once for the graphics
    /// card. Returns whether a piece has been finished.
    pub fn go_on(&mut self, gpu: &Gpu, wanted: Which, dt: f32, most: f32) -> bool {
        if self.seed == 0 {
            return false;
        }
        let next = if self.has(wanted) {
            let begun = self.work.as_ref().map(|w| w.which);
            begun.into_iter().chain([Which::Crest, Which::Star, Which::Pan]).find(|w| !self.has(*w))
        } else {
            Some(wanted)
        };
        let Some(next) = next else {
            self.work = None;
            self.works = None;
            return false;
        };
        let Some(steps) = self.pace.next(gpu, dt, most) else { return false };
        // another one is more urgent; but if all of the land is still to be made, that is the same work
        if let Some(work) = self.work.as_mut().filter(|w| w.which != next) {
            if matches!(work.stage, Stage::All(_)) && kind(work.which) == kind(next) {
                work.which = next;
            } else {
                self.work = None;
            }
        }
        let works = self.works.get_or_insert_with(|| Rc::new(Works::new(gpu))).clone();
        let base = &mut self.bases[kind(next) as usize];
        let work = self.work.get_or_insert_with(|| {
            let stage = match base {
                Some(base) => finer(gpu, &works, next, base),
                None => Stage::All(Box::new(Making::new(gpu, works, Rc::new(Recipe::new(kind(next), self.seed))))),
            };
            Work { which: next, stage }
        });
        let mut done = false;
        match &mut work.stage {
            Stage::All(making) => {
                if let Some(ground) = making.go_on(gpu, steps) {
                    *base = Some(Rc::new(Base { recipe: making.recipe.clone(), ground }));
                    // the finer squares begin with the next step
                    self.work = None;
                }
            }
            Stage::Finer(grown, levels, places) => {
                let which = work.which;
                if grown.go_on(gpu, steps) {
                    let ground = grown.grounds().last().expect("a land");
                    let level = land::level(ground.cell, ground.corner, ground.sands());
                    let k = levels.len();
                    if k > 0 {
                        let reach = if k == 1 { 24. } else { 5. } * if which == Which::Pan { 0.6 } else { 1. };
                        for (place, at) in places.iter_mut().filter(|p| p.0 != 8 && p.0 != 3) {
                            *at = spots::finer(*place, *at, &level, k, reach);
                        }
                    }
                    levels.push(level);
                    if let Some((cell, by)) = squares(which).get(levels.len() - 1) {
                        let at = places[0].1;
                        grown.look(gpu, *cell, [at[0] + by[0], at[1] + by[1]]);
                    } else {
                        done = true;
                    }
                }
            }
        }
        self.pace.begun(gpu);
        if done {
            self.finish();
        }
        done
    }

    fn finish(&mut self) {
        let Some(Work { which, stage: Stage::Finer(grown, levels, places) }) = self.work.take() else { return };
        let levels: Arc<[Level]> = levels.into();
        let outcrops = grown.recipe.rocks.clone();
        let land = Land { levels: levels.clone(), outcrops: outcrops.clone(), rocks: vec![], wind: [1., 0.] };
        let places = places.into_iter().map(|(number, at)| (number, spots::place(number, at, &land))).collect();
        self.pieces[which as usize] = Some(Piece { levels, outcrops, places });
    }
}

fn finer(gpu: &Gpu, works: &Rc<Works>, which: Which, base: &Base) -> Stage {
    let Base { recipe, ground } = base;
    let grown = Grown::new(gpu, works.clone(), recipe.clone(), ground.clone());
    let level = land::level(ground.cell, ground.corner, ground.sands());
    let places = spots::find(which, &level, &recipe.rocks, |x, y| recipe.bed.rocky(x, y));
    Stage::Finer(grown, vec![], places)
}
