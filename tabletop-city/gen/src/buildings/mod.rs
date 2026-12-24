//! Houses and towers: what is built on a lot, by its height, its shape and its neighbourhood.

mod kinds;
mod lots;
mod roofs;

use kinds::*;
pub use lots::*;
use roofs::*;

use crate::prelude::*;

/// Texture layers and palettes; a surface takes one of each.
type Facade = (&'static [u8], &'static [&'static [Rgb]]);

/// Facades for a house of any height, with the weight of each.
const MIDDLE: &[(Facade, f64)] = &[
    ((&[layer::RIBBON], &[pal::WHITE, pal::CONCRETE, pal::STONE]), 2.0),
    ((&[layer::PIERS], &[pal::STONE, pal::BRICK, pal::WHITE]), 2.0),
    ((&[layer::BRICK], &[pal::BRICK]), 2.2),
    ((&[layer::GRID], &[pal::CONCRETE, pal::WHITE, pal::STONE]), 2.0),
    ((&[layer::MASONRY], &[pal::STONE, pal::STUCCO]), 2.4),
    ((&[layer::PANEL], &[pal::CONCRETE, pal::WHITE, pal::STUCCO]), 1.3),
    ((&[layer::GLASS], &[pal::GLASS]), 1.1),
    ((&[layer::ARCH], &[pal::STONE]), 1.0),
];
/// Facades for towers.
const TALL: &[(Facade, f64)] = &[
    ((&[layer::GLASS], &[pal::GLASS]), 3.0),
    ((&[layer::GLASSDARK], &[pal::BRONZE, pal::GLASS]), 2.2),
    ((&[layer::PIERS], &[pal::STONE, pal::WHITE, pal::CONCRETE]), 2.0),
    ((&[layer::GRID], &[pal::WHITE, pal::CONCRETE, pal::STONE]), 1.6),
    ((&[layer::RIBBON], &[pal::WHITE, pal::CONCRETE]), 1.4),
];

/// What all surfaces of a house have in common: a seed, and how light they are in the paper look.
#[derive(Clone, Copy)]
struct Look {
    seed: f64,
    tone: f64,
}
impl Look {
    fn new(rng: &mut Rng) -> Self {
        let seed = rng.int(0, 255) as f64;
        // a few houses are made of brown card
        let tone = if rng.chance(0.045) { rng.int(120, 150) } else { rng.int(226, 250) } as f64;
        Self { seed, tone }
    }
    /// A surface with one of these textures, in a shade of a colour from one of these palettes.
    fn mat(&self, rng: &mut Rng, layers: &[u8], palettes: &[&[Rgb]]) -> Mat {
        let layer = one_of(rng, layers);
        let palette = one_of(rng, palettes);
        let colour = rng.pick(palette);
        mat(layer, jitter(rng, colour, 14.0)).seed(self.seed).tone(self.tone)
    }
    fn facade(&self, rng: &mut Rng, choice: &[(Facade, f64)]) -> Mat {
        let (layers, palettes) = rng.weighted(choice);
        self.mat(rng, layers, palettes)
    }
    /// A pitched roof: tiles or metal, and the colour of either; `tiles` is the share of tiles in both choices.
    fn pitched(&self, rng: &mut Rng, tiles: f64) -> Mat {
        let layer = if rng.chance(tiles) { layer::TILES } else { layer::SEAM };
        let palette = if rng.chance(tiles) { pal::TILES } else { pal::COPPER };
        self.mat(rng, &[layer], &[palette])
    }
}
/// One of the entries; a single one is taken without a random number.
fn one_of<T: Copy>(rng: &mut Rng, list: &[T]) -> T {
    match list {
        [only] => *only,
        _ => rng.pick(list),
    }
}

/// A house before it is built.
#[derive(Clone, Copy)]
struct House<'a> {
    lot: &'a [P2],
    /// size of the lot
    area: f64,
    /// a large rectangle inside the lot, and how much of the lot it covers
    r: Rect,
    fill: f64,
    /// the shorter side of the rectangle
    thin: f64,
    h: f64,
    /// density of the neighbourhood
    dens: f64,
    look: Look,
    roof: Mat,
}
impl<'a> House<'a> {
    fn new(rng: &mut Rng, lot: &'a [P2], h: f64, dens: f64) -> Self {
        let (area, r, look) = (poly_area(lot), fit_rect(lot), Look::new(rng));
        let roof = look.mat(rng, &[layer::GRAVEL], &[pal::ROOF]).tone((look.tone + 4.0).min(250.0));
        Self { lot, area, r, fill: r.w * r.d / area, thin: r.w.min(r.d), h, dens, look, roof }
    }
    /// A rectangle in the middle of the lot.
    fn rect(&self, w: f64, d: f64) -> Vec<P2> {
        rect_poly(self.r.c, self.r.u, w, d)
    }
    /// Axes along that rectangle, from its middle.
    fn axes(&self) -> Axes {
        Axes::new(self.r.c, self.r.u)
    }
}

/// How much of a house is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// one of many kinds, with all its parts
    Full,
    /// further out: one or two volumes
    Plain,
    /// far away: a few blocks
    Rough,
}
impl Detail {
    /// By the distance from the middle of the map.
    pub fn at(d: f64) -> Self {
        match d {
            ..1750.0 => Self::Full,
            ..2800.0 => Self::Plain,
            _ => Self::Rough,
        }
    }
}

/// Builds on a lot: wished height, density of the neighbourhood.
pub fn building(city: &mut City, lot: &[P2], h: f64, dens: f64, detail: Detail) {
    step!("building");
    let o = House::new(&mut city.rng, lot, h, dens);
    let roof = match detail {
        Detail::Full => {
            let build = choose(&mut city.rng, &o);
            if lot.len() > 2 {
                build(city, &o)
            } else {
                None
            }
        }
        Detail::Plain => plain_volumes(city, &o),
        Detail::Rough => rough_blocks(city, &o),
    };
    if let Some(y) = roof {
        city.top(lot.to_vec(), y);
    }
}

/// Builds a house and gives the height of its roof, which need not be what was wished for; `None` if the lot is too
/// small to build on.
type Kind = fn(&mut City, &House) -> Option<f64>;

/// The kind of house that suits the height and the lot.
fn choose(rng: &mut Rng, o: &House) -> Kind {
    let when = |suits: bool, weight: f64| if suits { weight } else { 0.0 };
    let square = o.fill > 0.72;
    if o.h > 95.0 {
        rng.weighted::<Kind>(&[
            (setback, 3.0),
            (glass, 3.0),
            (podium, 3.0),
            (cylinder, when(o.thin > 26.0, 1.3)),
            (taper, 1.4),
            (notch, 1.6),
        ])
    } else if o.h > 42.0 {
        rng.weighted::<Kind>(&[
            (slab, 3.0),
            (podium, 2.2),
            (setback, 2.0),
            (balcony, if o.fill > 0.7 { 2.4 } else { 0.3 }),
            (terrace, 1.2),
            (cylinder, when(o.thin > 22.0 && o.fill > 0.7, 0.7)),
            (notch, 1.5),
            (unfinished, 0.22),
        ])
    } else if o.h > 21.0 {
        rng.weighted::<Kind>(&[
            (slab, 3.2),
            (court, when(o.thin > 30.0 && square, 5.0)),
            (balcony, 1.6),
            (terrace, 1.0),
            (notch, 1.2),
            (mansard, when(square, 2.0)),
        ])
    } else {
        rng.weighted::<Kind>(&[
            (row, when(o.fill > 0.68, 4.0)),
            (mansard, when(square, 2.4)),
            (slab, 1.6),
            (court, when(o.thin > 28.0 && square, 2.0)),
            (shed, when(square && o.dens < 0.15, 0.9)),
        ])
    }
}

/// One or two volumes and a plant room.
fn plain_volumes(city: &mut City, o: &House) -> Option<f64> {
    let (b, rng) = (&mut city.b, &mut city.rng);
    let m = if o.dens > 0.4 {
        let layers = &[layer::GLASS, layer::GLASSDARK, layer::RIBBON, layer::PIERS, layer::GRID];
        o.look.mat(rng, layers, &[pal::GLASS, pal::STONE, pal::CONCRETE])
    } else {
        let layers = &[layer::RIBBON, layer::BRICK, layer::MASONRY, layer::PANEL, layer::STUCCO];
        o.look.mat(rng, layers, &[pal::STUCCO, pal::BRICK, pal::STONE, pal::CONCRETE])
    };
    let mut p = inset(o.lot, rng.range(1.0, 3.0));
    if p.len() < 3 {
        return None;
    }
    let mut y = 0.0;
    if o.h > 60.0 && rng.chance(0.6) {
        let top = o.h * rng.range(0.25, 0.6);
        b.prism_top(&p, y, top, &m, &o.roof);
        p = scale_poly(&p, 0.7);
        y = top;
    }
    b.prism_top(&p, y, o.h, &m, &o.roof);
    plant_room(b, rng, &p, o.h, &m, &o.roof);
    city.roof_lights(&p, o.h);
    Some(o.h)
}
fn rough_blocks(city: &mut City, o: &House) -> Option<f64> {
    let (b, rng) = (&mut city.b, &mut city.rng);
    let layers = &[layer::GLASS, layer::RIBBON, layer::PIERS, layer::BRICK, layer::MASONRY, layer::PANEL];
    let m = o.look.mat(rng, layers, &[pal::STONE, pal::CONCRETE, pal::GLASS, pal::STUCCO]);
    for p in subdivide(o.lot, o.area / 2.2, rng) {
        let q = inset(&p, 2.0);
        if q.len() > 2 {
            b.prism_top(&q, 0.0, o.h * rng.range(0.6, 1.2), &m, &o.roof);
        }
    }
    Some(o.h)
}
