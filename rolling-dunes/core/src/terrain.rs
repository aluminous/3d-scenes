//! The land that the scene has now: that which it had from the beginning, or a new one, made from a number (`make.rs`) while
//! somebody waits for it or, more slowly, while they look at something else.

use crate::desk::{blown, laid, Errand, Shared};
use crate::gpu::Gpu;
use crate::land::{self, Land, Level};
use crate::lookouts::{self, AHEAD};
use crate::make::{Ground, Kind, Making, Origin, Recipe};
use crate::map::Sight;
use crate::places::{Place, Which, PLACES};
use crate::rocks::Outcrop;
use crate::spots;
use crate::wind::Works;
use crate::work::STOP;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn kind(which: Which) -> Kind {
    match which {
        Which::Pan | Which::Rocks => Kind::Pan,
        Which::Star | Which::Crest => Kind::Erg,
    }
}

/// All of a new land, without its finer squares.
pub(crate) struct Base {
    pub recipe: Rc<Recipe>,
    pub ground: Ground,
}

/// A piece of a new land, with its finer squares and the places in it.
struct Piece {
    levels: Vec<Arc<Level>>,
    outcrops: Arc<[Outcrop]>,
    places: Vec<(usize, Place)>,
    red: f32,
}

/// The finer squares of each piece: how large their cells are, and where their middle is, seen from the first of the places as
/// it is on the first land. Where one looks another way from there on a new one they lie that way, too.
fn squares(which: Which) -> &'static [(f32, [f32; 2])] {
    match which {
        Which::Star => &[(2., [201., -318.]), (0.5, [73., -134.])],
        Which::Crest => &[(2., [90., -40.]), (0.5, [60., -40.]), (0.25, [16., -16.])],
        Which::Pan => &[(0.5, [66., 70.])],
        Which::Rocks => &[(0.5, AHEAD)],
    }
}

enum Stage {
    All(Box<Making>),
    /// The finer squares.
    Finer(Errand<Piece>, Rc<Known>),
}

/// What is known already of a piece while it gets its finer squares.
#[derive(Default)]
struct Known {
    /// Where the first of its places will be, more or less.
    to: Cell<Option<[f32; 2]>>,
    /// How many finer squares are done.
    squares: Cell<usize>,
}

struct Work {
    which: Which,
    stage: Stage,
    /// Whether all of the land had to be made for it.
    all: bool,
}

/// How much may be done beside a picture.
#[derive(Clone, Copy, PartialEq)]
pub enum Rush {
    /// Something else is shown, and nobody should notice.
    Beside,
    /// Somebody waits, and sees the land from above. As long as nothing moves the pictures may wait, too.
    Still,
    /// The same, but the view moves, and each picture has to come in time.
    Moving,
}

impl Rush {
    /// For how long the graphics card may be busy at once, in seconds.
    fn most(self) -> f32 {
        match self {
            Self::Beside => 0.006,
            Self::Still => 0.040,
            Self::Moving => 0.008,
        }
    }

    /// How many pieces of about 0.2 ms the processor may work out beside a picture `dt` seconds after the last one.
    fn pieces(self, dt: f32) -> usize {
        match self {
            Self::Beside => 12,
            Self::Still => 150, // `piece` knows that
            Self::Moving => (dt * 2400.).clamp(10., 40.) as usize,
        }
    }
}

/// How much the graphics card may do at once: as much as it does in a given time.
pub(crate) struct Pace {
    /// How long it takes for one step of wind over 1024 x 1024 points, in seconds, as far as is known.
    each: f32,
    /// How many steps it was allowed to do last.
    steps: f32,
    /// Whether it is still at work, and how many steps' worth that is.
    busy: Option<(Arc<AtomicBool>, f32)>,
    waited: f32,
}

impl Default for Pace {
    fn default() -> Self {
        Self { each: f32::INFINITY, steps: 1., busy: None, waited: 0. }
    }
}

impl Pace {
    /// How much to do now, `dt` seconds after the last call, in steps of wind over 1024 x 1024 points. `most`: seconds that
    /// it may take. Seconds are those of a clock here, also where time passes more slowly in the scene.
    pub fn next(&mut self, gpu: &Gpu, dt: f32, most: f32) -> Option<f32> {
        self.waited += dt;
        if let Some((busy, given)) = &self.busy {
            let _ = gpu.device.poll(wgpu::PollType::Poll);
            if busy.load(Ordering::Acquire) {
                return None;
            }
            // it got done at some time since the call before this one
            if *given >= 0.5 {
                self.each = self.each.min(self.waited / given).max((self.waited - dt) / given).max(1e-5);
            }
        }
        self.busy = None;
        self.steps = (most / self.each).min(self.steps * 2.).clamp(1., 256.);
        Some(self.steps)
    }

    /// The work has been handed over.
    pub fn begun(&mut self, gpu: &Gpu, works: &Works) {
        let busy = Arc::new(AtomicBool::new(true));
        self.busy = Some((busy.clone(), works.given()));
        self.waited = 0.;
        gpu.queue.on_submitted_work_done(move || busy.store(false, Ordering::Release));
    }
}

/// One land, new or not.
pub struct Terrain {
    pub origin: Origin,
    works: Option<Rc<Works>>,
    bases: [Option<Rc<Base>>; 2],
    pieces: [Option<Piece>; 4],
    work: Option<Work>,
    pace: Pace,
}

impl Terrain {
    pub fn new(origin: Origin) -> Self {
        Self {
            origin,
            works: None,
            bases: [None, None],
            pieces: [const { None }; 4],
            work: None,
            pace: Pace::default(),
        }
    }

    /// Whether this piece of it can be looked at.
    pub fn has(&self, which: Which) -> bool {
        self.origin.is_first() || self.pieces[which as usize].is_some()
    }

    /// The land there. `None`: it is not made yet.
    pub fn land(&self, which: Which) -> Option<Land> {
        if self.origin.is_first() {
            return Some(crate::scene::load(which));
        }
        let piece = self.pieces[which as usize].as_ref()?;
        let to = crate::make::TODAY[kind(which) as usize].to_radians();
        let mut land = Land::new(piece.levels.clone(), piece.outcrops.clone(), [to.cos(), to.sin()]);
        land.red = piece.red;
        Some(land)
    }

    /// All of a new land, if it has been made.
    pub(crate) fn base(&self, kind: Kind) -> Option<Rc<Base>> {
        self.bases[kind as usize].clone()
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
        let all = if work.all { 5. } else { 0. };
        let done = match &work.stage {
            Stage::All(m) => m.share() * all,
            Stage::Finer(errand, known) => all + known.squares.get() as f32 + errand.share(),
        };
        (done / (all + many)).clamp(0., 0.99)
    }

    /// The land from above, while it is being made (`map.rs`).
    pub fn growing(&self, which: Which) -> Option<Sight> {
        let share = self.share(which);
        Some(match &self.work.as_ref()?.stage {
            Stage::All(m) => {
                let (land, cell, floor) = m.land()?;
                let tall = m.recipe.bed.tall;
                Sight { land: land.clone(), cell, to: None, share, floor: floor.seen(), tall }
            }
            Stage::Finer(errand, known) => {
                let base = self.bases[kind(which) as usize].as_ref()?;
                let (cell, floor, tall) = (base.ground.cell, base.ground.floor, base.recipe.bed.tall);
                Sight { land: errand.land()?, cell, to: known.to.get(), share, floor: floor.seen(), tall }
            }
        })
    }

    /// Goes on with this piece, if it is not there. Returns whether it has been finished just now.
    pub fn go_on(&mut self, gpu: &Gpu, next: Which, dt: f32, rush: Rush) -> bool {
        if self.has(next) {
            // what makes a land takes much memory
            (self.work, self.works) = (None, None);
            return false;
        }
        let mut next = next;
        if let Some(work) = self.work.as_mut().filter(|w| w.which != next) {
            if matches!(work.stage, Stage::All(_)) && kind(work.which) == kind(next) {
                // as long as all of the land is still to be made, that is the same work
                work.which = next;
            } else if rush != Rush::Beside {
                // somebody watches how this one is made
                self.work = None;
            } else {
                // what has been begun is finished first: who tries one place after the other would never get any
                next = work.which;
            }
        }
        let works = self.works.get_or_insert_with(|| Rc::new(Works::new(gpu))).clone();
        let base = &mut self.bases[kind(next) as usize];
        let work = self.work.get_or_insert_with(|| {
            let stage = match base {
                Some(base) => finer(works.clone(), Pace::default(), next, base.clone()),
                None => {
                    let file = crate::scene::files(next)[0];
                    Stage::All(Box::new(Making::of(works.clone(), kind(next), self.origin, file)))
                }
            };
            Work { which: next, stage, all: base.is_none() }
        });
        match &mut work.stage {
            Stage::All(making) => {
                let Some(much) = self.pace.next(gpu, dt, rush.most()) else { return false };
                if let Some(ground) = making.go_on(gpu, much, rush.pieces(dt)) {
                    let made = Rc::new(Base { recipe: making.recipe.clone(), ground });
                    *base = Some(made.clone());
                    work.stage = finer(works.clone(), std::mem::take(&mut self.pace), next, made);
                }
                self.pace.begun(gpu, &works);
                false
            }
            Stage::Finer(errand, _) => {
                let Some(piece) = errand.go_on(gpu, dt, rush.most(), rush.pieces(dt)) else { return false };
                self.pieces[next as usize] = Some(piece);
                self.work = None;
                true
            }
        }
    }
}

/// Makes a piece of a land finer, one square inside the other.
fn finer(works: Rc<Works>, pace: Pace, which: Which, base: Rc<Base>) -> Stage {
    let known = Rc::new(Known::default());
    Stage::Finer(Errand::new(works, pace, |desk| piece(desk, which, base, known.clone())), known)
}

async fn piece(desk: Shared, which: Which, base: Rc<Base>, known: Rc<Known>) -> Piece {
    let work = &mut crate::work::Work::default();
    // whoever waits for it can see the land then
    laid(&desk, base.clone()).await;
    let Base { recipe, ground } = &*base;
    let (sands, skin) = (ground.all_sands(work).await, ground.skin(None, work).await);
    let mut levels: Vec<Arc<Level>> = vec![land::leveled(ground.cell, ground.corner, sands, skin, work).await.into()];
    let to = recipe.today().to_radians();
    let wind = [to.cos(), to.sin()];
    // among the rocks each land has places of its own, with another way to look
    let own = if which == Which::Rocks {
        lookouts::find(&Land::new(levels.clone(), recipe.rocks.clone(), wind), work).await
    } else {
        vec![]
    };
    let mut places = if which == Which::Rocks {
        spots::of(which)
            .iter()
            .map(|i| (*i, own.iter().find(|o| o.0 == *i).map_or(PLACES[*i].at, |o| o.1.at)))
            .collect()
    } else {
        spots::find(which, &levels[0], |x, y| recipe.bed.rocky(x, y), work).await
    };
    let turned = own.first().map_or(0f32, |(i, p)| p.to - PLACES[*i].to).to_radians().sin_cos();
    known.to.set(Some(places[0].1));
    // the view sets out with this picture, so nothing more is done beside it
    work.step(150 * STOP).await;

    let mut last: Option<Ground> = None;
    for (cell, by) in squares(which) {
        let (at, (s, c)) = (places[0].1, turned);
        let from = last.as_ref().unwrap_or(ground);
        let middle = [at[0] + by[0] * c - by[1] * s, at[1] + by[0] * s + by[1] * c];
        let begun = recipe.window(from, *cell, middle, work).await;
        let ground = blown(&desk, begun).await;
        known.squares.set(levels.len());
        let sands = ground.all_sands(work).await;
        let skin = ground.skin(levels.last().map(|l| &**l), work).await;
        let level = land::leveled(ground.cell, ground.corner, sands, skin, work).await;
        let k = levels.len();
        let reach = if k == 1 { 24. } else { 5. } * if which == Which::Pan { 0.6 } else { 1. };
        for (place, at) in places.iter_mut().filter(|p| which != Which::Rocks && p.0 != 3) {
            *at = spots::finer(*place, *at, &level, k, reach, work).await;
        }
        levels.push(level.into());
        last = Some(ground);
    }

    let (outcrops, red) = (recipe.rocks.clone(), recipe.red);
    let land = Land::new(levels.clone(), outcrops.clone(), wind);
    let place = |(i, at): (usize, [f32; 2])| {
        let own = own.iter().find(|o| o.0 == i).map(|o| o.1);
        (i, own.unwrap_or_else(|| spots::place(i, at, &land)))
    };
    let places = places.into_iter().map(place).collect();
    Piece { levels, outcrops, places, red }
}
