//! What the generator makes: geometry, trees, streets, paths, boats, views.

use std::cell::RefCell;
use std::rc::Rc;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::builder::Builder;
use crate::mat::*;
use crate::math::*;
use crate::nearby::LineTest;
use crate::path::Path;
use crate::plan::*;
use crate::random::Rng;

/// Sides of the squares that buildings and the ground are drawn by.
const BUILT: f64 = 640.0;
const GROUND: f64 = 1280.0;

/// Roofs that rise further than this above the ground carry warning lights, in metres.
const HIGH: f64 = 150.0;

/// The seed whose cities were tuned by hand.
pub const DEFAULT_SEED: f64 = 7.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum PlaceId {
    River,
    Harbour,
    Hills,
    Islands,
    Canals,
    Mountains,
}
impl PlaceId {
    pub const ALL: [PlaceId; 6] =
        [Self::River, Self::Harbour, Self::Hills, Self::Islands, Self::Canals, Self::Mountains];
    /// The word used in links.
    pub fn name(self) -> &'static str {
        ["river", "harbour", "hills", "islands", "canals", "mountains"][self as usize]
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// Surfaces that all of the ground shares.
#[derive(Clone, Copy, Debug)]
pub struct Mats {
    pub asph: Mat,
    pub walk: Mat,
    pub grass: Mat,
    pub quay: Mat,
}
impl Default for Mats {
    fn default() -> Self {
        Self {
            asph: mat(layer::ASPHALT, tint::ASPHALT).tone(205.0),
            walk: mat(layer::PAVERS, tint::WALK).tone(238.0),
            grass: mat(layer::GRASS, tint::GRASS).tone(226.0),
            quay: mat(layer::STONE, tint::QUAY).seed(3.0).tone(236.0),
        }
    }
}

pub const BROADLEAF: u8 = 0;
pub const CONIFER: u8 = 1;
pub const PALM: u8 = 2;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Tree {
    pub x: f64,
    pub z: f64,
    /// size
    pub s: f64,
    pub kind: u8,
    /// a random number of its own
    pub r: f64,
    /// height of its foot, if it does not stand on the flat
    pub y: Option<f64>,
    /// It was taken out. Trees keep their place in the list, for others know them by their number.
    #[serde(default)]
    pub gone: bool,
}
impl Tree {
    pub fn y(&self) -> f64 {
        self.y.unwrap_or(0.3)
    }
}

/// The top of something solid: outline, height, and where it begins if it stands above the flat.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Top {
    pub p: Vec<P2>,
    pub y: f64,
    pub base: Option<f64>,
}

/// Still water.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pool {
    pub p: Vec<P2>,
    pub y: Option<f64>,
}
impl Pool {
    pub fn y(&self) -> f64 {
        self.y.unwrap_or(0.62)
    }
}

/// What is painted at one end of a street, measured from that end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct End {
    /// kerb line of the crossing street
    pub t: f64,
    /// its skew
    pub k: f64,
    /// from where to where a zebra crossing runs
    pub zebra: Option<P2>,
}

/// A stretch of road that is drawn; the traffic network is made from these.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Street {
    /// centre line on the road surface
    pub p: Vec<P3>,
    /// half width
    pub w: f64,
    /// an avenue with several lanes each way
    pub av: bool,
    /// on a bridge
    pub deck: bool,
    pub a: Option<End>,
    pub b: Option<End>,
    /// how far along its grid line it starts
    pub u0: f64,
    /// one-way: 1 along the line, -1 against it, 0 both ways
    pub one: i8,
    /// how far the one-way lane runs beside the centre line
    pub off: f64,
    pub brick: bool,
    pub closed: bool,
    /// along the waterfront
    pub quay: bool,
    /// for lorries in the port
    pub trucks: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WalkKind {
    Quay,
    Link,
    Block,
    Lane,
    Park,
    Plaza,
    Deck,
}

/// A line that people walk along.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Walk {
    pub p: Vec<P3>,
    /// how far they spread to either side
    pub w: f64,
    pub kind: WalkKind,
    pub closed: bool,
    /// the side on which a canal lies, or 0
    pub bank: f64,
}

/// A place for the camera that the page offers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct View {
    pub label: String,
    pub target: P3,
    pub az: f64,
    pub el: f64,
    pub dist: f64,
    /// azimuth and elevation before it was turned for a clear view
    pub was: Option<P2>,
}

/// Kinds of vessels.
pub mod boat {
    pub const FERRY: u8 = 0;
    pub const FREIGHTER: u8 = 1;
    pub const LAUNCH: u8 = 2;
    pub const CONTAINER_SHIP: u8 = 3;
    pub const CRUISE_SHIP: u8 = 4;
    pub const SAILING_BOAT: u8 = 5;
    pub const CANAL_BOAT: u8 = 6;
    pub const TUG: u8 = 7;
    /// a sailing boat that lies still, with bare masts
    pub const YACHT: u8 = 8;
    pub const LAKE_STEAMER: u8 = 9;
}
/// The course of a boat that goes round and round.
#[derive(Clone, Debug)]
pub struct Cruise {
    pub kind: u8,
    pub path: Path,
    /// speed
    pub v: f64,
    /// where it starts
    pub s0: f64,
    pub scale: f64,
}
/// A boat that lies still.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Moored {
    pub kind: u8,
    pub x: f64,
    pub z: f64,
    pub angle: f64,
    pub scale: f64,
}
/// A parked car: where it stands, its direction, its colour.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ParkedCar {
    pub p: P3,
    pub u: P2,
    pub tint: Rgb,
}
/// The big wheel.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Wheel {
    pub c: P3,
    pub r: f64,
    pub u: P2,
    pub v: P2,
    /// number of cabins
    pub n: usize,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Turbine {
    /// hub
    pub p: P3,
    pub u: P2,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Mill {
    pub p: P3,
    pub u: P2,
    pub scale: f64,
    pub v: f64,
}
/// Cabins on a rope.
#[derive(Clone, Debug)]
pub struct Cable {
    pub path: Path,
    pub cabins: usize,
    pub speed: f64,
}
/// The two long lines: 0 the expressway, 1 the railway.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Way {
    Road,
    Track,
}
/// A stretch of a line inside a hill, from one of its points to another.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Bore {
    pub way: Way,
    pub i0: usize,
    pub i1: usize,
}
/// An expressway as the traffic sees it.
#[derive(Clone, Debug)]
pub struct Highway {
    pub path: Path,
    pub lanes: usize,
    pub w: f64,
    /// number of vehicles
    pub n: f64,
}

pub struct City {
    pub place: PlaceId,
    pub seed: f64,
    /// All draws for the build come from this one stream, trees included.
    pub rng: Rng,
    /// buildings
    pub b: Builder,
    /// ground surfaces
    pub g: Builder,
    pub mats: Mats,
    pub sea: f64,
    pub trees: Vec<Tree>,
    pub tops: Vec<Top>,
    pub ponds: Vec<Pool>,
    pub lakes: Vec<Pool>,
    pub streets: Vec<Street>,
    pub walks: Vec<Walk>,
    /// round places to turn: x, y, z, radius
    pub circles: Vec<[f64; 4]>,
    pub parked_cars: Vec<ParkedCar>,
    pub views: IndexMap<String, View>,
    pub highways: Vec<Highway>,
    /// distances along the railway
    pub stations: Vec<f64>,
    pub trains: usize,
    pub bores: Vec<Bore>,
    pub cruises: Vec<Cruise>,
    pub moored: Vec<Moored>,
    pub wheel: Option<Wheel>,
    pub turbines: Vec<Turbine>,
    pub mills: Vec<Mill>,
    pub cables: Vec<Cable>,
    pub airport: Option<crate::places::islands::Airport>,
    /// places of the red warning lights on masts and high roofs
    pub beacons: Vec<P3>,
    /// see `on_streets` and `on_walks`
    pub street_test: RefCell<Rc<LineTest>>,
    pub walk_test: RefCell<Rc<LineTest>>,
}

impl City {
    pub fn new(place: PlaceId, seed: f64, rng: Rng) -> Self {
        Self {
            place,
            seed,
            rng,
            b: Builder::new(BUILT),
            g: Builder::new(GROUND),
            mats: Mats::default(),
            sea: -5.0,
            trees: Vec::new(),
            tops: Vec::new(),
            ponds: Vec::new(),
            lakes: Vec::new(),
            streets: Vec::new(),
            walks: Vec::new(),
            circles: Vec::new(),
            parked_cars: Vec::new(),
            views: IndexMap::new(),
            highways: Vec::new(),
            stations: Vec::new(),
            trains: 6,
            bores: Vec::new(),
            cruises: Vec::new(),
            moored: Vec::new(),
            wheel: None,
            turbines: Vec::new(),
            mills: Vec::new(),
            cables: Vec::new(),
            airport: None,
            beacons: Vec::new(),
            street_test: RefCell::default(),
            walk_test: RefCell::default(),
        }
    }
    /// Goes to the square of the plan that holds this spot, for buildings and for the ground.
    pub fn at(&mut self, p: P2) {
        self.b.at(p[0], p[1]);
        self.g.at(p[0], p[1]);
    }
    /// A tree on the flat.
    pub fn tree(&mut self, x: f64, z: f64, s: f64, kind: u8) {
        self.plant(x, z, s, kind, None);
    }
    /// A tree whose foot is at height y.
    pub fn tree_at(&mut self, x: f64, z: f64, s: f64, kind: u8, y: f64) {
        self.plant(x, z, s, kind, Some(y));
    }
    fn plant(&mut self, x: f64, z: f64, s: f64, kind: u8, y: Option<f64>) {
        let r = self.rng.next();
        self.trees.push(Tree { x, z, s, kind, r, y, gone: false });
    }
    pub fn top(&mut self, p: Vec<P2>, y: f64) {
        self.tops.push(Top { p, y, base: None });
    }
    /// Red lights for aircraft on two corners of a flat roof, if it is high enough.
    pub fn roof_lights(&mut self, p: &[P2], y: f64) {
        if y > HIGH && p.len() > 2 {
            self.beacons.extend([p[0], p[p.len() / 2]].map(|q| up(q, y + 1.6)));
        }
    }
    /// The same on the tip of a mast.
    pub fn mast_light(&mut self, tip: P3) {
        if tip[1] > HIGH {
            self.beacons.push(tip);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn view(&mut self, name: &str, label: &str, target: P3, az: f64, el: f64, dist: f64) {
        self.views.insert(name.into(), View { label: label.into(), target, az, el, dist, was: None });
    }
    /// Lists a stretch of road: `Street { av: true, ..Default::default() }` for the rest.
    pub fn street(&mut self, p: Vec<P3>, w: f64, rest: Street) {
        self.streets.push(Street { p, w, ..rest });
    }
    pub fn walk(&mut self, p: Vec<P3>, w: f64, kind: WalkKind, closed: bool) {
        self.walks.push(Walk { p, w, kind, closed, bank: 0.0 });
    }
    pub fn moor(&mut self, kind: u8, x: f64, z: f64, angle: f64, scale: f64) {
        self.moored.push(Moored { kind, x, z, angle, scale });
    }
    /// A line to walk along round a block, `off` metres inside its outline (2.65 as a rule, with w 0.5).
    pub fn footway(&mut self, poly: &[P2], y: impl Fn(f64, f64) -> f64, off: f64, w: f64) {
        let p = grow(&tidy(poly, 1.5), -off);
        if p.len() > 2 && poly_area(&p) > 80.0 {
            let kind = if off < 0.0 { WalkKind::Lane } else { WalkKind::Block };
            self.walk(p.iter().map(|q| [q[0], y(q[0], q[1]), q[1]]).collect(), w, kind, true);
        }
    }
    /// A round place to turn at the end of a road; the network leads traffic round it.
    pub fn turn_circle(&mut self, x: f64, y: f64, z: f64, r: f64, m: &Mat) {
        let rim = self.mats.walk.layer(layer::STONE).tone(250.0);
        let g = self.g.at(x, z);
        g.cap(&ngon([x, z], r + 0.6, r + 0.6, 40), y - 0.03, &rim);
        g.cap(&ngon([x, z], r, r, 40), y + 0.012, m);
        self.circles.push([x, y, z, r]);
    }
}

/// How much of everything there is in a city, to tell later what is new.
struct Mark {
    trees: usize,
    tops: usize,
    ponds: usize,
    lakes: usize,
    walks: usize,
    parked_cars: usize,
    streets: usize,
    moored: usize,
    beacons: usize,
    views: usize,
    wheel: bool,
}
impl Mark {
    fn of(city: &City) -> Self {
        Self {
            trees: city.trees.len(),
            tops: city.tops.len(),
            ponds: city.ponds.len(),
            lakes: city.lakes.len(),
            walks: city.walks.len(),
            parked_cars: city.parked_cars.len(),
            streets: city.streets.len(),
            moored: city.moored.len(),
            beacons: city.beacons.len(),
            views: city.views.len(),
            wheel: city.wheel.is_some(),
        }
    }
}
/// Runs a piece of the generator without keeping anything it makes: the random numbers move on as before, so all that
/// follows stays where it was.
pub fn unseen(city: &mut City, f: impl FnOnce(&mut City)) {
    let had = Mark::of(city);
    let b = std::mem::replace(&mut city.b, Builder::new(BUILT));
    let g = std::mem::replace(&mut city.g, Builder::new(GROUND));
    f(city);
    city.b = b;
    city.g = g;
    city.trees.truncate(had.trees);
    city.tops.truncate(had.tops);
    city.ponds.truncate(had.ponds);
    city.lakes.truncate(had.lakes);
    city.walks.truncate(had.walks);
    city.parked_cars.truncate(had.parked_cars);
    city.streets.truncate(had.streets);
    city.moored.truncate(had.moored);
    city.beacons.truncate(had.beacons);
}
/// Runs a piece of the generator that knows only level ground, and lifts all it makes to height h.
pub fn at_level(city: &mut City, h: f64, f: impl FnOnce(&mut City)) {
    let had = Mark::of(city);
    city.b.level(h);
    city.g.level(h);
    f(city);
    city.b.level(0.0);
    city.g.level(0.0);
    if h == 0.0 {
        return;
    }
    for t in &mut city.trees[had.trees..] {
        t.y = Some(t.y() + h);
    }
    for p in &mut city.tops[had.tops..] {
        p.y += h;
        p.base = Some(h);
    }
    for p in &mut city.ponds[had.ponds..] {
        p.y = Some(p.y() + h);
    }
    for light in &mut city.beacons[had.beacons..] {
        light[1] += h;
    }
    for v in city.views.values_mut().skip(had.views) {
        v.target[1] += h;
    }
    if let (false, Some(w)) = (had.wheel, &mut city.wheel) {
        w.c[1] += h;
    }
}
