//! What a place is, and the context in which the builders work.

use std::cell::RefCell;
use std::rc::Rc;

use crate::city::*;
use crate::field::*;
use crate::grid::*;
use crate::math::*;
use crate::path::Line;
use crate::plan::*;
use crate::shore::*;

/// Facts about a place that do not change from spot to spot.
#[derive(Clone, Debug)]
pub struct Facts {
    /// height of the water
    pub sea: f64,
    /// how far the ground is lowered below streets
    pub sink: f64,
    /// blocks steeper than this stay open ground
    pub steep: f64,
    /// share of the trees that become palms
    pub palms: f64,
    /// distance between trees in the wild, their sizes, and how many there may be
    pub tree_step: f64,
    pub tree_size: P2,
    pub max_trees: usize,
    /// how many of the usual street trees there are
    pub street_trees: f64,
    pub wood_tone: f64,
    pub pine_tone: f64,
    /// thickness of a sheet of card in the paper look, and how much thicker they are further out
    pub card: f64,
    pub card_far: f64,
    /// snow lies above this height
    pub snow: f64,
    pub crags: f64,
    /// the railway runs on stone arches
    pub arches: bool,
    /// it has its own kind of houses on quiet blocks
    pub homes: bool,
    /// direction of the sun by day and in the evening, where it differs from the usual one
    pub suns: Option<[P3; 2]>,
    /// how far from the centre the camera may go
    pub reach: Option<f64>,
    /// x, y, z, size
    pub balloons: Vec<[f64; 4]>,
    /// the camera at the start
    pub view: View,
    /// where the haze begins and ends
    pub air: P2,
}
impl Default for Facts {
    fn default() -> Self {
        Self {
            sea: -5.0,
            sink: 2.6,
            steep: 0.27,
            palms: 0.0,
            tree_step: 11.0,
            tree_size: [0.8, 1.5],
            max_trees: 26000,
            street_trees: 1.0,
            wood_tone: 1.0,
            pine_tone: 0.0,
            card: 5.0,
            card_far: 2.0,
            snow: 1e5,
            crags: 0.0,
            arches: false,
            homes: false,
            suns: None,
            reach: None,
            balloons: Vec::new(),
            view: View { label: String::new(), target: [0.0; 3], az: 0.0, el: 0.4, dist: 1700.0, was: None },
            air: [1700.0, 6200.0],
        }
    }
}

/// A block of a street grid: the number of the grid and of the block.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub g: usize,
    pub i: i32,
    pub j: i32,
}
/// Height of the ground of a sloping block.
pub type Slope<'a> = &'a dyn Fn(f64, f64) -> f64;

/// A place: its shores, its relief, its street grids, and what is built there.
///
/// `make` of each place draws random numbers for its layout and returns the finished description. The methods run in
/// the order in which they stand here; they may keep notes in cells (`OnceCell`, `RefCell`).
#[allow(unused_variables, clippy::too_many_arguments)]
pub trait Place {
    fn facts(&self) -> &Facts;
    /// Outlines of land and water, taken once.
    fn loops(&self) -> Vec<Loop> {
        Vec::new()
    }
    /// Street grids, taken once.
    fn grids(&self) -> Vec<GridPlan> {
        Vec::new()
    }
    /// Height of the open country; d is the distance to the shore.
    fn hill(&self, x: f64, z: f64, d: f64) -> f64 {
        0.0
    }
    /// How dense and tall the town is, from 0 to 1.
    fn dens(&self, x: f64, z: f64) -> f64;
    /// How tall houses may be here, compared with elsewhere.
    fn front(&self, x: f64, z: f64) -> f64 {
        1.0
    }
    /// The courses of the expressway and the railway.
    fn lines(&self, city: &mut City, cx: &mut Ctx) {}
    /// Blocks for landmarks and parks.
    fn reserve(&self, city: &mut City, cx: &mut Ctx) {}
    /// Shores that get a quay even without a block behind them.
    fn quay(&self, x: f64, z: f64) -> bool {
        false
    }
    /// Quays without grass and trees.
    fn plain_quay(&self, x: f64, z: f64) -> bool {
        false
    }
    fn bridges(&self, city: &mut City, cx: &Ctx) {}
    /// No street of half width w may run here.
    fn no_street(&self, x: f64, z: f64, w: f64) -> bool {
        false
    }
    fn no_tree(&self, x: f64, z: f64) -> bool {
        false
    }
    fn no_block(&self, p: &[P2]) -> bool {
        false
    }
    /// What fills a level block; p is its outline, c its centre, d its distance from the middle of the map.
    fn block(&self, city: &mut City, cx: &Ctx, p: &[P2], c: P2, d: f64, cell: Cell) {
        crate::buildings::fill_block(city, cx, p, c, d);
    }
    /// What fills a sloping block, if this place has something of its own; `inner` is the outline inside the pavement.
    fn slope(&self, city: &mut City, cx: &Ctx, p: &[P2], inner: &[P2], gf: Slope, c: P2, d: f64) -> bool {
        false
    }
    fn build(&self, city: &mut City, cx: &Ctx) {}
    /// Chance of a tree in open country: height h, slope sl, distance to the shore d.
    fn wood(&self, x: f64, z: f64, h: f64, sl: f64, d: f64) -> f64 {
        0.0
    }
    /// Share of conifers.
    fn pine(&self, x: f64, z: f64, h: f64) -> f64 {
        0.2
    }
    /// Farmland.
    fn field(&self, x: f64, z: f64, h: f64, sl: f64, d: f64) -> f64 {
        0.0
    }
    /// Where bare ground beside streets is filled in.
    fn mend(&self, x: f64, z: f64) -> bool {
        true
    }
    /// 0 where the relief may not be raised or lowered to meet the streets.
    fn firm(&self, x: f64, z: f64) -> f64 {
        1.0
    }
}

/// How far away the expressway or the railway is.
#[derive(Clone, Default)]
pub enum Near {
    /// there is none
    #[default]
    None,
    Path(Line),
    /// a raster, for lines that are asked about very often
    Field(Rc<Field>),
}
impl Near {
    pub fn dist(&self, x: f64, z: f64) -> f64 {
        match self {
            Self::None => 1e9,
            Self::Path(p) => p.dist(x, z),
            Self::Field(f) => {
                if f.holds(x, z, f.cell / 2.0) {
                    f.at(x, z)
                } else {
                    1e9
                }
            }
        }
    }
}

/// A level spot in the relief, r metres around x and z. Beyond that it blends into the slopes.
#[derive(Clone, Copy, Debug)]
pub struct Flat {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub h: f64,
}
impl Flat {
    /// So many times r from its middle the slopes are as they were.
    const END: f64 = 1.8;
    /// How many times r a spot is away from its middle.
    fn off(&self, x: f64, z: f64) -> f64 {
        hypot(x - self.x, z - self.z) / self.r
    }
}
/// A circle where nothing else may be put.
#[derive(Clone, Copy, Debug)]
pub struct Keep {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    /// around the inn at the end of the mountain road
    pub inn: bool,
}

/// The ground as streets and relief together make it: a raster of 337 by 337 heights, 16 m apart.
#[derive(Clone, Debug, Default)]
pub struct Land {
    pub ground: Field,
    /// at each point: 0 open country, 1 street or square, 2 water beside a quay
    pub drop: Vec<u8>,
    /// at each square of 336 by 336: 1 where the ground is drawn although a street should have covered it
    pub mend: Vec<u8>,
    /// heights lowered below roads, for the realistic and the paper look
    pub bed: Option<[Vec<f32>; 2]>,
}

/// All that the builders need to know about the place while they work.
pub struct Ctx {
    pub place: Rc<dyn Place>,
    pub facts: Facts,
    /// distance to the shore, positive on land
    pub d: Field,
    /// kind of the nearest shore, see `coast`
    pub t: Field,
    pub shores: Vec<Rc<Shore>>,
    pub flats: Vec<Flat>,
    /// the expressway and the railway
    pub road: Option<Line>,
    pub track: Option<Line>,
    pub hway: Near,
    pub rail: Near,
    pub grids: Vec<Rc<Grid>>,
    /// areas that are paved without being a block
    pub paved: Vec<Vec<P2>>,
    /// 1 where a block or street lies, 2 just beside
    pub built: Field,
    /// distance to the nearest quay
    pub quay: Field,
    pub land: Option<Land>,
    /// whole streets, so that bridges can join their ends
    pub runs: Vec<Run>,
    /// stretches of waterfront road
    pub quays: Vec<Quay>,
    /// the lines that streets must not run into, see `clash`
    pub low: Vec<crate::lines::Low>,
    /// number of blocks so far that were merged from several cells or kept for something
    pub regions: i32,
    pub keep: RefCell<Vec<Keep>>,
    /// x, z, radius: gaps in the rows of trees along a quay
    pub gates: RefCell<Vec<P3>>,
    /// the grid of the river city
    pub river: Option<Rc<crate::river::RiverGrid>>,
}

/// Distance from the middle of the map, a little below the origin.
pub fn radius(x: f64, z: f64) -> f64 {
    hypot(x, (z + 250.0) * 0.92)
}

impl Ctx {
    pub fn new(place: Rc<dyn Place>) -> Self {
        let facts = place.facts().clone();
        Self {
            place,
            facts,
            d: Field::default(),
            t: Field::default(),
            shores: Vec::new(),
            flats: Vec::new(),
            road: None,
            track: None,
            hway: Near::None,
            rail: Near::None,
            grids: Vec::new(),
            paved: Vec::new(),
            built: Field::default(),
            quay: Field::default(),
            land: None,
            runs: Vec::new(),
            quays: Vec::new(),
            low: Vec::new(),
            regions: 0,
            keep: RefCell::default(),
            gates: RefCell::default(),
            river: None,
        }
    }
    /// What the nearest shore is like.
    pub fn coast(&self, x: f64, z: f64) -> Coast {
        Coast::from_number(self.t.near(x, z))
    }
    /// The relief of the open country, with beaches, cliffs and levelled spots.
    pub fn relief(&self, x: f64, z: f64) -> f64 {
        if self.river.is_some() {
            return 0.0;
        }
        let (d, sea) = (self.d.at(x, z), self.facts.sea);
        let mut h = if d <= 0.0 { sea - 1.0 + (d * 0.3).max(-11.0) } else { self.place.hill(x, z, d) };
        if d > 0.0 && d < 90.0 {
            // beaches and cliffs come down to the water
            let below = match self.coast(x, z) {
                Coast::Low => 0.0,
                Coast::Beach => smooth(0.0, 58.0, d) - 1.0,
                Coast::Cliff => smooth(0.0, 26.0, d) - 1.0,
            };
            h = h * smooth(0.0, 90.0, d) + below * -(sea + 0.4);
        }
        for f in &self.flats {
            let q = hypot(x - f.x, z - f.z);
            if q < f.r * Flat::END {
                h = lerp(f.h, h, smooth(f.r, f.r * Flat::END, q));
            }
        }
        h
    }
    /// Whether a level spot blends into the slopes here.
    pub fn blends(&self, x: f64, z: f64) -> bool {
        let off = self.flats.iter().map(|f| f.off(x, z)).fold(f64::INFINITY, f64::min);
        off > 1.0 && off < Flat::END
    }
    /// Height of the ground, streets included once they are laid.
    pub fn ground(&self, x: f64, z: f64) -> f64 {
        if let Some(Land { ground: g, .. }) = &self.land {
            if g.holds(x, z, 0.0) {
                return g.at(x, z);
            }
        }
        self.relief(x, z)
    }
    pub fn dens(&self, x: f64, z: f64) -> f64 {
        self.place.dens(x, z)
    }
    pub fn front(&self, x: f64, z: f64) -> f64 {
        self.place.front(x, z)
    }
    /// Whether a spot lies in the water, or within m metres of the shore.
    pub fn over_water(&self, x: f64, z: f64, m: f64) -> bool {
        match &self.river {
            Some(r) => r.over_water(x, z, m),
            None => self.d.at(x, z) < m,
        }
    }
    /// Whether the expressway or the railway passes within m metres of a polygon.
    pub fn blocked(&self, p: &[P2], m: f64) -> bool {
        if let Some(r) = &self.river {
            return r.blocked(p, m);
        }
        let near = |x: f64, z: f64| self.hway.dist(x, z) < 17.0 + m || self.rail.dist(x, z) < 10.0 + m;
        let (n, c) = (p.len(), centroid(p));
        for i in 0..n {
            for t in [0.0, 0.33, 0.66] {
                let q = mix2(p[i], p[(i + 1) % n], t);
                if near(q[0], q[1]) {
                    return true;
                }
            }
        }
        near(c[0], c[1])
    }
    pub fn paved(&self, x: f64, z: f64) -> bool {
        self.paved.iter().any(|p| inside_poly(p, x, z))
    }
    pub fn in_built(&self, x: f64, z: f64) -> bool {
        self.built.holds(x, z, 0.0) && self.built.near(x, z) > 0.0
    }
    /// Whether a spot lies on a quay that is m metres deep (46 as a rule).
    pub fn on_quay(&self, x: f64, z: f64, m: f64) -> bool {
        let d = self.d.at(x, z);
        d < m && d > -40.0 && self.quay.at(x, z) < d.abs() + 5.0
    }
    pub fn keep(&self, x: f64, z: f64, r: f64) {
        self.keep.borrow_mut().push(Keep { x, z, r, inn: false });
    }
    pub fn gate(&self, x: f64, z: f64, r: f64) {
        self.gates.borrow_mut().push([x, z, r]);
    }
}
