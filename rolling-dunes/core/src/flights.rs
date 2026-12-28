//! The endless flight: one flight follows the other, each along a way of its own (`track.rs`) and in another light, and after
//! some of them over other land. While somebody flies, the next flight is planned, and the wind goes over the land for the one
//! after that, in small pieces, so that no picture has to wait. Where that takes too long, the next flight goes over the same
//! land once more.

use crate::charts::{Atlas, Chart, Filling, Pictures};
use crate::gpu::Gpu;
use crate::land::{self, Land, Level, N};
use crate::lens::V3;
use crate::make::{Floor, Ground, Grown, Kind, Making, Origin, Recipe};
use crate::outcrops::Broken;
use crate::places::{Place, Which, PLACES};
use crate::plume::Chance;
use crate::sites::{self, Site};
use crate::sky;
use crate::terrain::{self, Pace, Terrain};
use crate::track::{self, Kind as Sort, Track};
use crate::wind::Works;
use crate::work::{now, Bits, Work};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Its number in the list of places.
pub const PLACE: usize = 9;
/// So many flights go over one land, if the next one is there by then.
const EACH: u32 = 2;
/// So many ways are tried for each flight, and for the very first one, for which everybody waits.
const TRIES: usize = 160;
const FEW: usize = 40;
/// A way that is worse than that (`track.rs`) is only taken if there is nothing else at all.
const MOST_BAD: f32 = 0.45;
/// How many pieces of about 0.2 ms the processor works out for each second that passes, and how many with one picture. And how
/// long the graphics card may take at once, in seconds.
const PIECES: f32 = 600.;
const AT_ONCE: [f32; 2] = [5., 20.];
const MOST: f32 = 0.005;
/// So many bytes go to the graphics card with each picture.
const BYTES: usize = 1 << 19;
/// Where the light comes from, against the way one looks, in degrees to one side: from ahead, across, and from behind.
const LIGHTS: [f32; 3] = [14., 90., 155.];

/// How many pieces of work belong to a picture that comes so many seconds after the last one.
fn pieces(dt: f32) -> usize {
    (dt * PIECES).clamp(AT_ONCE[0], AT_ONCE[1]) as usize
}

/// What one can see on a land of a kind.
fn sorts(kind: Kind) -> &'static [Sort] {
    match kind {
        Kind::Erg => &[Sort::Over, Sort::Down, Sort::Far, Sort::Crest, Sort::Ripples, Sort::Up],
        Kind::Pan => &[Sort::Rocks, Sort::High, Sort::Round],
    }
}

/// The finer squares round a site: how large their cells are.
fn cells(kind: Kind) -> &'static [f32] {
    match kind {
        Kind::Erg => &[2., 0.5, 0.25],
        Kind::Pan => &[0.5],
    }
}

/// A flight as it has been thought out.
pub struct Plan {
    pub track: Track,
    /// Which of `LIGHTS`, and where the light has to come from for that, in degrees from x toward y.
    light: usize,
    from: f32,
}

/// Where the sun or the moon is at this hour, if the sun is at 0 degrees at noon.
fn lamp(hour: f32) -> V3 {
    sky::lamp(&sky::lamps(hour, 0.))
}

fn turned(v: V3, by: f32) -> V3 {
    let (s, c) = by.to_radians().sin_cos();
    [v[0] * c - v[1] * s, v[1] * c + v[0] * s, v[2]]
}

impl Plan {
    /// Tries out so many ways of a kind near a site. Nothing: all of them go more badly than `most` (`track.rs`).
    pub async fn new(
        land: Land,
        site: Site,
        sort: Sort,
        light: usize,
        hour: f32,
        c: u32,
        (tries, most): (usize, f32),
    ) -> Option<Self> {
        let work = &mut Work::default();
        let rocks = land.outcrops.clone();
        let chart = track::Chart { land: &land, rocks: &rocks };
        let mut best: Option<(f32, Self)> = None;
        for (bad, track) in track::best(sort, &chart, &site, c, tries, work).await {
            if bad > most {
                break;
            }
            let (from, shine) = track::light(&track, &chart, LIGHTS[light], lamp(hour), work).await;
            let bad = bad - 0.3 * shine;
            if best.as_ref().is_none_or(|b| bad < b.0) {
                best = Some((bad, Self { track, light, from }));
            }
        }
        best.map(|b| b.1)
    }

    /// Where the sun has to be at noon for this light at this hour.
    pub fn noon(&self, hour: f32) -> f32 {
        let l = lamp(hour);
        (self.from - l[1].atan2(l[0]).to_degrees()).rem_euclid(360.)
    }

    /// The place where all of this flight is seen from.
    pub fn place(&self, site: &Site, hour: f32) -> Place {
        let view = self.track.at(0.).view;
        Place { at: site.flat, view, noon: self.noon(hour), ..PLACES[PLACE] }
    }
}

/// All of a land, and where a flight over it is worth it.
struct Base {
    recipe: Rc<Recipe>,
    ground: Ground,
    level: Arc<Level>,
    chart: Arc<Chart>,
    sites: Vec<Site>,
}

/// What a base is made from.
enum From {
    /// As the program holds it, or made for something else already.
    File(&'static [u8]),
    Land(Rc<terrain::Base>),
    /// Has to be made. The land from the beginning is, if it has less sand now.
    Origin(Origin, &'static [u8]),
}

/// What only the graphics card can do, for work that goes on bit by bit elsewhere.
enum Order {
    All(Box<Making>),
    /// The wind is to go over a finer square; then it does.
    Begin(Rc<Base>, Option<Ground>),
    Blow,
}

struct Desk {
    works: Rc<Works>,
    order: Option<Order>,
    done: Option<Ground>,
    grown: Option<Grown>,
}

type Shared = Rc<RefCell<Desk>>;

/// Has something done by the graphics card.
async fn done(desk: &Shared, order: Order) -> Ground {
    desk.borrow_mut().order = Some(order);
    let mut work = Work::default();
    loop {
        work.stop().await;
        if let Some(ground) = desk.borrow_mut().done.take() {
            return ground;
        }
    }
}

impl Desk {
    /// Goes on with what is asked for, for so many steps of wind.
    fn go_on(&mut self, gpu: &Gpu, steps: usize, pieces: usize) {
        let ground = match &mut self.order {
            None => return,
            Some(Order::All(making)) => making.go_on(gpu, steps, pieces),
            Some(Order::Begin(base, square)) => {
                match &mut self.grown {
                    // one after the other: each takes a moment
                    None => {
                        self.grown =
                            Some(Grown::new(gpu, self.works.clone(), base.recipe.clone(), base.ground.clone()));
                    }
                    Some(grown) => {
                        grown.begin(gpu, square.take().expect("a square"));
                        self.order = Some(Order::Blow);
                    }
                }
                None
            }
            Some(Order::Blow) => {
                let grown = self.grown.as_mut().expect("begun");
                grown.go_on(gpu, steps).then(|| grown.grounds().last().expect("a square").clone())
            }
        };
        if ground.is_some() {
            (self.order, self.done) = (None, ground);
        }
    }
}

impl Base {
    /// `known`: its widest square, if it has been drawn already.
    async fn new(desk: &Shared, kind: Kind, from: From, known: Option<(Arc<Level>, Arc<Chart>)>) -> Self {
        let work = &mut Work::default();
        let (recipe, ground, known_sands) = match from {
            From::File(file) => {
                let recipe = Rc::new(Recipe::first(kind));
                let Level { cell, corner, heights, skin } = land::raw(file, work).await;
                let mut ground = recipe.lays([N; 2], cell, corner, true, &heights, Floor::DEEP, work).await;
                ground.red = skin.reds(work).await;
                (recipe, ground, Some((heights, skin)))
            }
            From::Land(base) => (base.recipe.clone(), base.ground.clone(), None),
            From::Origin(origin, file) => {
                let works = desk.borrow().works.clone();
                let making = Making::of(works, kind, origin, file);
                let recipe = making.recipe.clone();
                (recipe, done(desk, Order::All(making.into())).await, None)
            }
        };
        let (level, chart) = match known {
            Some(known) => known,
            None => {
                let (sands, skin) = match known_sands {
                    Some(known) => known,
                    None => (ground.all_sands(work).await, ground.skin(None, work).await),
                };
                let level: Arc<Level> = land::leveled(ground.cell, ground.corner, sands, skin, work).await.into();
                let land = Land::new(vec![level.clone()], [].into(), wind(&recipe));
                (level, Chart::new(&land, 0, None, work).await.into())
            }
        };
        let sites = sites::find(kind, &level, recipe.today(), &recipe.rocks, work).await;
        Self { recipe, ground, level, chart, sites }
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
    pub land: Land,
    pub atlas: Atlas,
    pub pictures: Pictures,
    pub rocks: Broken,
    pub plan: Plan,
}

/// What a scout has to look for.
struct Task {
    kind: Kind,
    base: Result<Rc<Base>, From>,
    known: Option<(Arc<Level>, Arc<Chart>)>,
    /// Where flights went over this land before.
    seen: Vec<[f32; 2]>,
    /// What one could do there, what one would like most first.
    sorts: Vec<Sort>,
    light: usize,
    hour: f32,
    chance: Chance,
}

/// Finds a site for the next flights, makes the land finer there, and plans the first of them.
async fn search(desk: Shared, mut task: Task) -> Option<Found> {
    let work = &mut Work::default();
    let base = match task.base {
        Ok(base) => base,
        Err(from) => Rc::new(Base::new(&desk, task.kind, from, task.known).await),
    };
    // one of the best where nobody has been yet
    let new = |s: &&Site| task.seen.iter().all(|p| (p[0] - s.at[0]).hypot(p[1] - s.at[1]) > 100.);
    let mut good: Vec<&Site> = base.sites.iter().filter(new).take(10).collect();
    if good.is_empty() {
        good = base.sites.iter().take(10).collect();
    }
    let mut site = **good.get((task.chance.next() * good.len() as f32) as usize)?;

    let outcrops = base.recipe.rocks.clone();
    let mut land = Land::new(vec![base.level.clone()], outcrops.clone(), wind(&base.recipe));
    let mut last: Option<Ground> = None;
    for cell in cells(task.kind) {
        let middle = if *cell < 0.4 { [0, 1].map(|k| (site.at[k] + site.flat[k]) / 2.) } else { site.at };
        let from = last.as_ref().unwrap_or(&base.ground);
        let begun = base.recipe.window(from, *cell, middle, work).await;
        let ground = done(&desk, Order::Begin(base.clone(), Some(begun))).await;
        let sands = ground.all_sands(work).await;
        let skin = ground.skin(land.levels.last().map(|l| &**l), work).await;
        let level = land::leveled(ground.cell, ground.corner, sands, skin, work).await;
        land.levels.push(level.into());
        land = Land::new(land.levels, outcrops.clone(), land.wind);
        if task.kind == Kind::Erg {
            site = sites::finer(site, &land);
        }
        last = Some(ground);
    }
    land.red = base.recipe.red;
    drop(last);
    // all of that takes much memory
    desk.borrow_mut().grown = None;

    let mut plan = None;
    for (sort, most) in task.sorts.iter().map(|s| (*s, MOST_BAD)).chain(task.sorts.iter().map(|s| (*s, f32::MAX))) {
        let c = (task.chance.next() * 1e6) as u32;
        plan = Plan::new(land.bare(), site, sort, task.light, task.hour, c, (TRIES, most)).await;
        if plan.is_some() {
            break;
        }
    }
    let plan = plan?;
    let lamp = turned(lamp(task.hour), plan.noon(task.hour));
    let atlas = Atlas::new(land.bare(), vec![base.chart.clone()], site.flat, Some(lamp)).await;
    let rocks = Broken::new(&land, site.flat, work).await;
    Some(Found { base, land, site, atlas, rocks, plan })
}

/// Goes ahead and gets the next land ready.
struct Scout {
    kind: Kind,
    desk: Shared,
    pace: Pace,
    search: Bits<Option<Found>>,
    found: Option<(Found, Pictures, Filling)>,
}

enum Report {
    Busy,
    /// There is nothing to be found on a land of this kind.
    Lost(Kind),
    Ready(Box<Stop>),
}

impl Scout {
    fn new(works: Rc<Works>, task: Task) -> Self {
        let desk = Rc::new(RefCell::new(Desk { works, order: None, done: None, grown: None }));
        let (kind, search) = (task.kind, Bits::new(search(desk.clone(), task)));
        Self { kind, desk, pace: Pace::default(), search, found: None }
    }

    fn go_on(&mut self, gpu: &Gpu, own: &wgpu::BindGroupLayout, dt: f32) -> Report {
        if let Some((found, pictures, filling)) = &mut self.found {
            if !filling.go_on(gpu, pictures, &found.land, &found.atlas, BYTES) || !found.rocks.go_on(gpu, own) {
                return Report::Busy;
            }
            let Some((Found { base, land, site, atlas, rocks, plan }, pictures, _)) = self.found.take() else {
                return Report::Busy;
            };
            return Report::Ready(Stop { kind: self.kind, site, base, land, atlas, pictures, rocks, plan }.into());
        }
        let steps = self.pace.next(gpu, dt, MOST);
        let waits = self.desk.borrow().order.is_some();
        if waits {
            if let Some(steps) = steps {
                self.desk.borrow_mut().go_on(gpu, steps, pieces(dt));
                self.pace.begun(gpu);
            }
            return Report::Busy;
        }
        match self.search.go_on(pieces(dt)) {
            None => Report::Busy,
            Some(None) => Report::Lost(self.kind),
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
    /// On a land of this kind there is nothing to be found.
    empty: [bool; 2],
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

impl Flights {
    /// `land`: that of `Which::Crest`. Returns the first flight as well.
    pub fn new(gpu: &Gpu, origin: Origin, land: &Land) -> (Self, Plan) {
        let work = &mut Work::default();
        let fine = land.levels.last().expect("a square");
        let to = land.wind[1].atan2(land.wind[0]).to_degrees();
        // the best crest within the finer squares
        let all = now(sites::find(Kind::Erg, &land.levels[0], to, &land.outcrops, work));
        let far = |s: &Site| {
            let [x, y] = [0, 1].map(|k| s.at[k] - fine.corner[k] - fine.side() / 2.);
            x.hypot(y) - 40. * s.worth
        };
        let some = all.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        let site = sites::finer(
            some.unwrap_or(Site { at: PLACES[4].at, along: to + 90., flat: PLACES[7].at, worth: 0. }),
            land,
        );
        let mut chance = Chance(origin.seed.wrapping_mul(7919).wrapping_add(17));
        let hour = PLACES[PLACE].hour;
        let first = [Sort::Over, Sort::Down, Sort::Ripples];
        let plan = first.iter().find_map(|sort| {
            let c = (chance.next() * 1e6) as u32;
            now(Plan::new(land.bare(), site, *sort, 0, hour, c, (FEW, f32::MAX)))
        });
        let plan = plan.expect("one can always go down");
        // everybody should see grains soon
        const LONG_AGO: u32 = 2;
        let mut sorts = [LONG_AGO; track::KINDS];
        sorts[Sort::Down as usize] = 0;
        let mut flights = Self {
            origin,
            works: Rc::new(Works::new(gpu)),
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
            bases: [None, None],
            seen: vec![(Kind::Erg, site.at)],
            planning: None,
            planned: None,
            vain: 0,
            scout: None,
            next: None,
            empty: [false; 2],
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
        self.lights[plan.light] = self.flown;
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
        let Some(terrain) = terrain.filter(|_| self.next.is_none() && !self.empty[Kind::Erg as usize]) else { return };
        if self.scout.is_none() {
            self.send(hour, land, charts, terrain);
        }
        let report = self.scout.as_mut().map_or(Report::Busy, |s| s.go_on(gpu, own, dt));
        match report {
            Report::Busy => {}
            Report::Lost(kind) => {
                self.empty[kind as usize] = true;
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
            lights[next.plan.light] = self.flown + 1;
            if let Some(sort) = next.plan.track.kind {
                sorts[sort as usize] = self.flown + 1;
            }
        }
        let c = &mut self.chance;
        let some = self::sorts(self.kind);
        let sort = some[oldest(|k| after(self.now, sorts, some[k]), 0..some.len(), c)];
        let light = oldest(|k| lights[k] as f32, 0..LIGHTS.len(), c);
        // if there is no way like this, another kind has its turn
        self.sorts[sort as usize] = self.flown;
        let c = (c.next() * 1e6) as u32;
        let most = if self.vain < 4 { MOST_BAD } else { f32::MAX };
        self.planning = Some(Bits::new(Plan::new(land.bare(), self.site, sort, light, hour, c, (TRIES, most))));
    }

    fn go_on_planning(&mut self, pieces: usize) {
        if let Some(plan) = self.planning.as_mut().and_then(|p| p.go_on(pieces)) {
            self.vain = if plan.is_some() { 0 } else { self.vain + 1 };
            (self.planned, self.planning) = (plan, None);
        }
    }

    /// Sends somebody ahead.
    fn send(&mut self, hour: f32, land: &Land, charts: &[Arc<Chart>], terrain: &Terrain) {
        // rocks now and then
        let kind = if self.lands.is_multiple_of(3) && !self.empty[Kind::Pan as usize] { Kind::Pan } else { Kind::Erg };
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
            lights[plan.light] = self.flown + 1;
            if let Some(sort) = plan.track.kind {
                last[sort as usize] = self.flown + 1;
            }
        }
        let mut chance = Chance(self.chance.0 ^ 0x5bd1_e995);
        self.chance.next();
        let light = oldest(|k| lights[k] as f32, 0..LIGHTS.len(), &mut chance);
        let mut sorts: Vec<(f32, Sort)> =
            sorts(kind).iter().map(|s| (after(before, last, *s) + 1.8 * chance.next(), *s)).collect();
        sorts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sorts = sorts.into_iter().map(|s| s.1).collect();
        let seen = self.seen.iter().filter(|s| s.0 == kind).map(|s| s.1).collect();
        let task = Task { kind, base, known, seen, sorts, light, hour, chance };
        self.scout = Some(Scout::new(self.works.clone(), task));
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
                (self.here, self.kind, self.site) = (0, stop.kind, stop.site);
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
