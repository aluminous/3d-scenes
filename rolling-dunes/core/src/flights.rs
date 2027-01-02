//! The endless flight: one flight follows the other, each along a way of its own (`track.rs`) and in another light, and after
//! some of them over other land. While somebody flies, the next flight is planned, and the wind goes over the land for the one
//! after that, in small pieces, so that no picture has to wait. Where that takes too long, the next flight goes over the same
//! land once more.

use crate::ahead::Gaze;
use crate::charts::{Atlas, Chart, Filling, Pictures};
use crate::crowd::Broken;
use crate::desk::{blown, laid, made, Errand, Shared};
use crate::gpu::Gpu;
use crate::land::{self, Land, Level, N};
use crate::make::{Floor, Ground, Kind, Making, Origin, Recipe};
use crate::mood::Lamp;
use crate::places::{Place, Which, PLACES};
use crate::plume::Chance;
use crate::relief::Relief;
use crate::sites::{self, Site, What};
use crate::terrain::{self, Pace, Terrain};
use crate::track::{self, Kind as Sort, Lit, Track, LIGHTS, MOST_BAD};
use crate::wind::Works;
use crate::work::{now, Bits, Work};
use std::rc::Rc;
use std::sync::Arc;

/// Its number in the list of places.
pub const PLACE: usize = 9;
/// So many flights go over one land, if the next one is there by then.
const EACH: u32 = 2;
/// So many seconds of the first flight over a land have all rocks ready before it begins. The others come on the way.
pub const READY: usize = 12;
/// Whether the next land comes in time is known so many seconds before a flight is over.
const LAST: f32 = 12.;
/// So many ways are tried for each flight, and for the very first one, for which everybody waits.
const TRIES: usize = 160;
const FEW: usize = 40;
/// How many pieces of about 0.2 ms the processor works out for each second that passes, and how many with one picture. And how
/// long the graphics card may take at once, in seconds.
const PIECES: f32 = 900.;
const AT_ONCE: [f32; 2] = [5., 30.];
const MOST: f32 = 0.005;
/// So many bytes go to the graphics card with each picture.
const BYTES: usize = 1 << 19;

/// How many pieces of work belong to a picture that comes so many seconds after the last one.
fn pieces(dt: f32) -> usize {
    (dt * PIECES).clamp(AT_ONCE[0], AT_ONCE[1]) as usize
}

/// A land of this kind, and what one goes there for.
type Goal = (Kind, What);

/// Where one goes, one after the other: from the crests to the edge of the tableland and back, now in a sand sea and now where
/// little sand lies on hard ground.
const TOUR: [Goal; 5] = [
    (Kind::Pan, What::Ridge),
    (Kind::Erg, What::Crest),
    (Kind::Erg, What::Ridge),
    (Kind::Pan, What::Stones),
    (Kind::Erg, What::Crest),
];

/// What one can see at a site.
fn sorts(what: What) -> Vec<Sort> {
    Sort::ALL.into_iter().filter(|s| s.suits(what)).collect()
}

/// The finer squares round a site: how large their cells are.
fn cells((kind, what): Goal) -> &'static [f32] {
    match (kind, what) {
        (Kind::Erg, What::Crest) => &[2., 0.5, 0.25],
        (Kind::Erg, _) => &[2., 0.5],
        (Kind::Pan, _) => &[0.5],
    }
}

/// A flight as it has been thought out.
pub struct Plan {
    pub track: Track,
    /// The light it has to be in.
    lit: Lit,
}

impl Plan {
    /// Tries out so many ways of a kind near a site. Nothing: all of them go more badly than `most` (`track.rs`).
    #[allow(clippy::too_many_arguments)]
    pub async fn new(
        land: Land,
        relief: Rc<Relief>,
        site: Site,
        sort: Sort,
        fresh: [f32; LIGHTS.len()],
        (hour, size): (f32, [f32; 2]),
        c: u32,
        (tries, most): (usize, f32),
    ) -> Option<Self> {
        let work = &mut Work::default();
        let chart = track::Chart { land: &land, relief: &relief };
        let lamp = Lamp::new(hour, 0.);
        let mut best: Option<(f32, Self)> = None;
        // nobody should wait long for the very first one
        let some = if tries > FEW { usize::MAX } else { 3 };
        for (bad, track) in track::best(sort, &chart, &site, c, tries, work).await.into_iter().take(some) {
            if bad > most {
                break;
            }
            let lit = track::light(&track, &chart, &lamp, size, fresh, work).await;
            let good = lit.worth + fresh[lit.light] - bad;
            if best.as_ref().is_none_or(|b| good > b.0) {
                best = Some((good, Self { track: track.tilted(lit.tilt), lit }));
            }
        }
        best.map(|b| b.1)
    }

    /// Where the sun has to be at noon for this light at this hour.
    pub fn noon(&self, hour: f32) -> f32 {
        let to = Lamp::new(hour, 0.).to;
        (self.lit.from - to[1].atan2(to[0]).to_degrees()).rem_euclid(360.)
    }

    /// What somebody sees by this second. `at`: the middle of the place; `size`: of the picture.
    pub fn gaze(&self, time: f32, at: [f32; 2], size: [f32; 2]) -> Gaze {
        self.gaze_through(0., time, at, size)
    }

    /// The same through another lens: `closer` of `Now`.
    pub fn gaze_through(&self, closer: f32, time: f32, at: [f32; 2], size: [f32; 2]) -> Gaze {
        let mut lens = self.track.lens(time, at, size);
        lens.half = lens.half.map(|h| h / closer.exp2());
        Gaze { eye: lens.eye, planes: lens.planes() }
    }

    /// The place where all of this flight is seen from.
    pub fn place(&self, site: &Site, hour: f32) -> Place {
        let view = self.track.at(0.).view;
        Place { at: site.flat, view, noon: self.noon(hour), ..PLACES[PLACE] }
    }
}

/// All of a land, and where a flight over it is worth it.
struct Base {
    land: Rc<terrain::Base>,
    level: Arc<Level>,
    chart: Arc<Chart>,
    /// By `What`.
    sites: [Vec<Site>; 3],
}

/// What a base is made from.
enum From {
    /// As the program holds it, or made for something else already.
    File(&'static [u8]),
    Land(Rc<terrain::Base>),
    /// Has to be made. The land from the beginning is, if it has less sand now.
    Origin(Origin, &'static [u8]),
}

impl Base {
    /// `known`: its widest square, if it has been drawn already.
    async fn new(desk: &Shared, kind: Kind, from: From, known: Option<(Arc<Level>, Arc<Chart>)>) -> Self {
        let work = &mut Work::default();
        let (land, known_sands) = match from {
            From::File(file) => {
                let recipe = Rc::new(Recipe::first(kind));
                let Level { cell, corner, heights, skin } = land::raw(file, work).await;
                let mut ground = recipe.lays([N; 2], cell, corner, true, &heights, Floor::DEEP, 0., work).await;
                ground.red = skin.reds(work).await;
                (Rc::new(terrain::Base { recipe, ground }), Some((heights, skin)))
            }
            From::Land(land) => (land, None),
            From::Origin(origin, file) => {
                let works = desk.borrow().works.clone();
                let making = Making::of(works, kind, origin, file);
                let recipe = making.recipe.clone();
                let ground = made(desk, making).await;
                (Rc::new(terrain::Base { recipe, ground }), None)
            }
        };
        let terrain::Base { recipe, ground } = &*land;
        let (level, chart) = match known {
            Some(known) => known,
            None => {
                let (sands, skin) = match known_sands {
                    Some(known) => known,
                    None => (ground.all_sands(work).await, ground.skin(None, work).await),
                };
                let level: Arc<Level> = land::leveled(ground.cell, ground.corner, sands, skin, work).await.into();
                let land = Land::new(vec![level.clone()], [].into(), wind(recipe));
                (level, Chart::new(&land, 0, None, work).await.into())
            }
        };
        let mut sites = [vec![], vec![], vec![]];
        let bare = Land::new(vec![level.clone()], recipe.rocks.clone(), wind(recipe));
        for (_, what) in TOUR.iter().filter(|t| t.0 == kind) {
            if sites[*what as usize].is_empty() {
                sites[*what as usize] = sites::find(*what, &bare, work).await;
            }
        }
        Self { land, level, chart, sites }
    }
}

fn wind(recipe: &Recipe) -> [f32; 2] {
    let (s, c) = recipe.today().to_radians().sin_cos();
    [c, s]
}

/// A land to fly over, before the graphics card knows about it.
struct Found {
    base: Rc<Base>,
    land: Land,
    relief: Rc<Relief>,
    site: Site,
    atlas: Atlas,
    rocks: Broken,
    plan: Plan,
}

/// The next land, ready to be shown.
pub struct Stop {
    kind: Kind,
    pub site: Site,
    base: Rc<Base>,
    relief: Rc<Relief>,
    pub land: Land,
    pub atlas: Atlas,
    pub pictures: Pictures,
    pub rocks: Broken,
    pub plan: Plan,
}

/// What a scout has to look for.
struct Task {
    goal: Goal,
    base: Result<Rc<Base>, From>,
    known: Option<(Arc<Level>, Arc<Chart>)>,
    /// Where flights went over this land before.
    seen: Vec<[f32; 2]>,
    /// What one could do there, what one would like most first.
    sorts: Vec<Sort>,
    /// What each light is worth because one has not seen it for long.
    fresh: [f32; LIGHTS.len()],
    hour: f32,
    /// Of the picture.
    size: [f32; 2],
    chance: Chance,
}

/// Finds a site for the next flights, makes the land finer there, and plans the first of them.
async fn search(desk: Shared, mut task: Task) -> Option<Found> {
    let work = &mut Work::default();
    let base = match task.base {
        Ok(base) => base,
        Err(from) => Rc::new(Base::new(&desk, task.goal.0, from, task.known).await),
    };
    // one of the best where nobody has been yet
    let new = |s: &&Site| task.seen.iter().all(|p| (p[0] - s.at[0]).hypot(p[1] - s.at[1]) > 100.);
    let sites = &base.sites[task.goal.1 as usize];
    let mut good: Vec<&Site> = sites.iter().filter(new).take(10).collect();
    if good.is_empty() {
        good = sites.iter().take(10).collect();
    }
    let mut site = **good.get((task.chance.next() * good.len() as f32) as usize)?;

    laid(&desk, base.land.clone()).await;
    let recipe = &base.land.recipe;
    let outcrops = recipe.rocks.clone();
    let mut land = Land::new(vec![base.level.clone()], outcrops.clone(), wind(recipe));
    let mut last: Option<Ground> = None;
    for cell in cells(task.goal) {
        let middle = if *cell < 0.4 { [0, 1].map(|k| (site.at[k] + site.flat[k]) / 2.) } else { site.at };
        let from = last.as_ref().unwrap_or(&base.land.ground);
        let begun = recipe.window(from, *cell, middle, work).await;
        let ground = blown(&desk, begun).await;
        let sands = ground.all_sands(work).await;
        let skin = ground.skin(land.levels.last().map(|l| &**l), work).await;
        let level = land::leveled(ground.cell, ground.corner, sands, skin, work).await;
        land.levels.push(level.into());
        land = Land::new(land.levels, outcrops.clone(), land.wind);
        site = sites::finer(site, &land);
        last = Some(ground);
    }
    land.red = recipe.red;
    drop(last);
    // all of that takes much memory
    desk.borrow_mut().clear();

    // the rocks first, as one flies between them
    let mut rocks = Broken::new(&land, site.flat, work).await;
    land.rocks = rocks.tops();
    let relief = Rc::new(Relief::new(&land, site.at, work).await);
    land.rocks.clear();
    let mut plan = None;
    for (sort, most) in task.sorts.iter().map(|s| (*s, MOST_BAD)).chain(task.sorts.iter().map(|s| (*s, f32::MAX))) {
        let c = (task.chance.next() * 1e6) as u32;
        let now = (task.hour, task.size);
        plan = Plan::new(land.bare(), relief.clone(), site, sort, task.fresh, now, c, (TRIES, most)).await;
        if plan.is_some() {
            break;
        }
    }
    let plan = plan?;
    rocks.ahead(&land, (0..READY).map(|t| plan.gaze(t as f32, site.flat, task.size)), work).await;
    let lamp = Lamp::new(task.hour, plan.noon(task.hour));
    let atlas = Atlas::new(land.bare(), vec![base.chart.clone()], site.flat, Some(lamp.to)).await;
    Some(Found { base, land, relief, site, atlas, rocks, plan })
}

/// Goes ahead and gets the next land ready.
struct Scout {
    goal: Goal,
    search: Errand<Option<Found>>,
    found: Option<(Found, Pictures, Filling)>,
}

enum Report {
    Busy,
    /// There is nothing like that to be found.
    Lost(Goal),
    Ready(Box<Stop>),
}

impl Scout {
    fn new(works: Rc<Works>, task: Task) -> Self {
        Self { goal: task.goal, search: Errand::new(works, Pace::default(), |desk| search(desk, task)), found: None }
    }

    fn go_on(&mut self, gpu: &Gpu, own: &wgpu::BindGroupLayout, dt: f32) -> Report {
        if let Some((found, pictures, filling)) = &mut self.found {
            if !filling.go_on(gpu, pictures, &found.land, &found.atlas, BYTES) || !found.rocks.go_on(gpu, own) {
                return Report::Busy;
            }
            let Some((Found { base, land, relief, site, atlas, rocks, plan }, pictures, _)) = self.found.take() else {
                return Report::Busy;
            };
            let kind = self.goal.0;
            return Report::Ready(Stop { kind, site, base, relief, land, atlas, pictures, rocks, plan }.into());
        }
        match self.search.go_on(gpu, dt, MOST, pieces(dt)) {
            None => Report::Busy,
            Some(None) => Report::Lost(self.goal),
            Some(Some(found)) => {
                self.found = Some((found, Pictures::new(gpu), Filling::default()));
                Report::Busy
            }
        }
    }
}

/// What comes next.
pub enum Next {
    /// Another flight over the same land.
    Here(Plan),
    There(Box<Stop>),
}

/// All flights, one after the other.
pub struct Flights {
    origin: Origin,
    works: Rc<Works>,
    /// Of the picture.
    pub size: [f32; 2],
    chance: Chance,
    /// Chance hangs on the hour as well, once that is known.
    lucky: bool,
    /// How many flights have begun, how many of them over this land, and how many lands there were.
    flown: u32,
    here: u32,
    lands: u32,
    /// What one sees now.
    now: Option<Sort>,
    /// When there was a flight of each kind, and in each light, for the last time.
    sorts: [u32; track::KINDS],
    lights: [u32; LIGHTS.len()],
    kind: Kind,
    site: Site,
    /// The rocks round about it.
    relief: Rc<Relief>,
    bases: [Option<Rc<Base>>; 2],
    /// Over which sites flights have gone.
    seen: Vec<(Kind, [f32; 2])>,
    planning: Option<Bits<Option<Plan>>>,
    planned: Option<Plan>,
    /// How often there was no good way in a row.
    vain: u32,
    scout: Option<Scout>,
    /// The next land, once it is ready.
    next: Option<Box<Stop>>,
    /// What there is not on any land.
    empty: Vec<Goal>,
}

/// For how many flights a kind has to wait longer if the one before shows much the same.
const ALIKE: f32 = 4.;

/// When each kind of flight was there last, for whoever asks what comes after `before`: a little later if it is like that one.
fn after(before: Option<Sort>, sorts: [u32; track::KINDS], sort: Sort) -> f32 {
    sorts[sort as usize] as f32 + if before.is_some_and(|b| b.is_like(sort)) { ALIKE } else { 0. }
}

/// What has not been there for the longest time, with a little chance.
fn oldest(last: impl Fn(usize) -> f32, among: impl Iterator<Item = usize>, c: &mut Chance) -> usize {
    among.map(|k| (last(k) + 1.8 * c.next(), k)).min_by(|a, b| a.0.total_cmp(&b.0)).expect("something").1
}

/// What a light is worth for each flight that it was not there.
const WAITED: f32 = 0.15;

/// What each light is worth because one has not seen it for long, against how good the pictures are in it: whoever flies on
/// sees the sun from all sides, but more often from where it does most. `lights`: when each was there last.
fn fresh(lights: [u32; LIGHTS.len()], flown: u32, c: &mut Chance) -> [f32; LIGHTS.len()] {
    lights.map(|last| WAITED * (flown + 1).saturating_sub(last).min(4) as f32 + 0.06 * c.next())
}

impl Flights {
    /// `land`: that of `Which::Crest`. Returns the first flight as well.
    pub fn new(gpu: &Gpu, origin: Origin, land: &Land) -> (Self, Plan) {
        let work = &mut Work::default();
        let fine = land.levels.last().expect("a square");
        let to = land.wind[1].atan2(land.wind[0]).to_degrees();
        // the best crest within the finer squares
        let all = now(sites::find(What::Crest, land, work));
        let far = |s: &Site| {
            let [x, y] = [0, 1].map(|k| s.at[k] - fine.corner[k] - fine.side() / 2.);
            x.hypot(y) - 40. * s.worth
        };
        let some = all.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        let none = Site { what: What::Crest, at: PLACES[4].at, along: to + 90., flat: PLACES[7].at, worth: 0. };
        let site = sites::finer(some.unwrap_or(none), land);
        let relief = Rc::new(now(Relief::new(land, site.at, work)));
        let mut chance = Chance(origin.seed.wrapping_mul(7919).wrapping_add(17));
        let hour = PLACES[PLACE].hour;
        let first = [Sort::Over, Sort::Down, Sort::Ripples];
        let plan = first.iter().find_map(|sort| {
            let c = (chance.next() * 1e6) as u32;
            // the sun should be in the first picture
            let toward = [1., 0., 0.];
            now(Plan::new(land.bare(), relief.clone(), site, *sort, toward, (hour, [9., 20.]), c, (FEW, f32::MAX)))
        });
        let plan = plan.expect("one can always go down");
        // everybody should see grains soon
        const LONG_AGO: u32 = 2;
        let mut sorts = [LONG_AGO; track::KINDS];
        sorts[Sort::Down as usize] = 0;
        let mut flights = Self {
            origin,
            works: Rc::new(Works::new(gpu)),
            size: [1.; 2],
            chance,
            lucky: false,
            flown: LONG_AGO,
            here: 0,
            lands: 0,
            now: None,
            sorts,
            lights: [LONG_AGO; LIGHTS.len()],
            kind: Kind::Erg,
            site,
            relief,
            bases: [None, None],
            seen: vec![(Kind::Erg, site.at)],
            planning: None,
            planned: None,
            vain: 0,
            scout: None,
            next: None,
            empty: vec![],
        };
        flights.begin(&plan);
        (flights, plan)
    }

    pub fn site(&self) -> &Site {
        &self.site
    }

    /// This one begins now.
    fn begin(&mut self, plan: &Plan) {
        self.flown += 1;
        self.here += 1;
        self.now = plan.track.kind;
        if let Some(sort) = plan.track.kind {
            self.sorts[sort as usize] = self.flown;
        }
        self.lights[plan.lit.light] = self.flown;
    }

    /// Goes on with what comes next. `land` and `charts`: those we fly over. `terrain`: what is known of other lands, or
    /// nothing as long as no other should be made.
    pub fn go_on(
        &mut self,
        gpu: &Gpu,
        own: &wgpu::BindGroupLayout,
        (dt, hour): (f32, f32),
        (land, charts): (&Land, &[Arc<Chart>]),
        terrain: Option<&Terrain>,
    ) {
        if !std::mem::replace(&mut self.lucky, true) {
            self.chance.0 ^= hour.to_bits();
        }
        if self.planned.is_none() {
            if self.planning.is_none() {
                self.plan(land, hour);
            }
            self.go_on_planning(pieces(dt));
            return;
        }
        let Some(terrain) = terrain.filter(|_| self.next.is_none()) else { return };
        if self.scout.is_none() {
            let goals = (0..TOUR.len()).map(|k| TOUR[(self.lands as usize + k) % TOUR.len()]);
            let Some(goal) = goals.into_iter().find(|g| !self.empty.contains(g)) else { return };
            self.send(goal, hour, land, charts, terrain);
        }
        let report = self.scout.as_mut().map_or(Report::Busy, |s| s.go_on(gpu, own, dt));
        match report {
            Report::Busy => {}
            Report::Lost(goal) => {
                self.empty.push(goal);
                self.scout = None;
            }
            Report::Ready(stop) => {
                self.bases[stop.kind as usize] = Some(stop.base.clone());
                (self.next, self.scout) = (Some(stop), None);
            }
        }
    }

    /// Begins to think about another flight over the same land.
    fn plan(&mut self, land: &Land, hour: f32) {
        let mut sorts = self.sorts;
        let mut lights = self.lights;
        if let Some(next) = &self.next {
            // what comes there should not be here as well
            lights[next.plan.lit.light] = self.flown + 1;
            if let Some(sort) = next.plan.track.kind {
                sorts[sort as usize] = self.flown + 1;
            }
        }
        let c = &mut self.chance;
        let some = self::sorts(self.site.what);
        let sort = some[oldest(|k| after(self.now, sorts, some[k]), 0..some.len(), c)];
        let fresh = fresh(lights, self.flown, c);
        // if there is no way like this, another kind has its turn
        self.sorts[sort as usize] = self.flown;
        let c = (c.next() * 1e6) as u32;
        let most = if self.vain < 4 { MOST_BAD } else { f32::MAX };
        let (relief, now) = (self.relief.clone(), (hour, self.size));
        self.planning = Some(Bits::new(Plan::new(land.bare(), relief, self.site, sort, fresh, now, c, (TRIES, most))));
    }

    fn go_on_planning(&mut self, pieces: usize) {
        if let Some(plan) = self.planning.as_mut().and_then(|p| p.go_on(pieces)) {
            self.vain = if plan.is_some() { 0 } else { self.vain + 1 };
            (self.planned, self.planning) = (plan, None);
        }
    }

    /// Sends somebody ahead.
    fn send(&mut self, goal: Goal, hour: f32, land: &Land, charts: &[Arc<Chart>], terrain: &Terrain) {
        let (kind, what) = goal;
        let base = self.bases[kind as usize].clone().ok_or_else(|| {
            let which = if kind == Kind::Pan { Which::Pan } else { Which::Crest };
            let file = crate::scene::files(which)[0];
            match terrain.base(kind) {
                Some(base) => From::Land(base),
                None if self.origin.is_first() => From::File(file),
                None => From::Origin(self.origin, file),
            }
        });
        let known = (kind == self.kind).then(|| (land.levels[0].clone(), charts[0].clone()));
        // what has not been there for long, and not what comes before it either
        let (mut last, mut lights) = (self.sorts, self.lights);
        // the one that is planned comes before, if this is not the last one here
        let before = self.planned.as_ref().filter(|_| self.here < EACH).map_or(self.now, |p| p.track.kind);
        if let Some(plan) = &self.planned {
            lights[plan.lit.light] = self.flown + 1;
            if let Some(sort) = plan.track.kind {
                last[sort as usize] = self.flown + 1;
            }
        }
        let mut chance = Chance(self.chance.0 ^ 0x5bd1_e995);
        self.chance.next();
        let fresh = fresh(lights, self.flown, &mut chance);
        let mut sorts: Vec<(f32, Sort)> =
            sorts(what).iter().map(|s| (after(before, last, *s) + 1.8 * chance.next(), *s)).collect();
        sorts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sorts = sorts.into_iter().map(|s| s.1).collect();
        let seen = self.seen.iter().filter(|s| s.0 == kind).map(|s| s.1).collect();
        let task = Task { goal, base, known, seen, sorts, fresh, hour, size: self.size, chance };
        self.scout = Some(Scout::new(self.works.clone(), task));
    }

    /// The next flight, if it goes over the same land, as far as anybody knows so many seconds before this one is over.
    pub fn after(&self, left: f32) -> Option<&Plan> {
        self.planned.as_ref().filter(|_| self.here < EACH || self.next.is_none() && left < LAST)
    }

    /// Whether it is known already how the next flight goes.
    pub fn planned(&self) -> bool {
        self.planned.is_some()
    }

    /// Whether the next land is ready.
    pub fn ready(&self) -> bool {
        self.next.is_some()
    }

    /// The next flight begins.
    pub fn next(&mut self, land: &Land, hour: f32) -> Next {
        if self.here >= EACH {
            if let Some(stop) = self.next.take() {
                (self.here, self.kind, self.site, self.relief) = (0, stop.kind, stop.site, stop.relief.clone());
                self.lands += 1;
                // after a while one may come back
                if self.seen.len() > 24 {
                    self.seen.remove(0);
                }
                self.seen.push((stop.kind, stop.site.at));
                (self.planning, self.planned) = (None, None);
                self.begin(&stop.plan);
                return Next::There(stop);
            }
        }
        loop {
            if let Some(plan) = self.planned.take() {
                self.begin(&plan);
                return Next::Here(plan);
            }
            if self.planning.is_none() {
                self.plan(land, hour);
            }
            self.go_on_planning(usize::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever flies for long sees the sun from all sides, but more often from where it does most.
    #[test]
    fn light_varies() {
        let mut c = Chance(5);
        let (mut lights, mut flown) = ([2; LIGHTS.len()], 2);
        let (mut row, many) = (vec![], 600);
        for _ in 0..many {
            let fresh = fresh(lights, flown, &mut c);
            // what they are worth in an evening, more or less
            let good = [0.86, 0.76, 0.66].map(|worth| worth + 0.2 * (c.next() - 0.5));
            let best =
                (0..LIGHTS.len()).max_by(|a, b| (good[*a] + fresh[*a]).total_cmp(&(good[*b] + fresh[*b]))).unwrap();
            flown += 1;
            lights[best] = flown;
            row.push(best);
        }
        let share = [0, 1, 2].map(|k| row.iter().filter(|l| **l == k).count() as f32 / many as f32);
        let twice = row.windows(2).filter(|w| w[0] == w[1]).count();
        println!("toward, across, behind: {share:.2?}, the same twice in a row {twice} times");
        assert!(share[0] > share[1] && share[1] > share[2] && share[2] > 0.15 && twice < many / 10);
        assert!(row.windows(3).all(|w| w[0] != w[1] || w[1] != w[2]));
    }
}
