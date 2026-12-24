//! The great halls: three stories of galleries round a space under a glass roof, and the avenue runs straight through.
//! Most of it is a cross-section drawn out along the avenue.

mod decks;
mod ends;
mod furniture;
mod light;
mod section;
mod shell;
mod walkers;
mod walls;

use crate::builder::{Builder, Face, M};
use crate::city::site::Site;
use crate::math::{Rng, Vec2, Vec3, v3};
use crate::path::{self, L};

/// How long a hall is.
const LENGTH: f64 = 2. * L;
/// The height of the floor.
const FLOOR: f64 = 0.17;
/// Of each of the three galleries: how far from the center line its edge is, and the height of its floor.
const EDGE: [f64; 3] = [6.8, 7.4, 8.];
const LEVEL: [f64; 3] = [4.4, 8.6, 12.8];
/// How thick those floors are, and how far their edges hang down below them and rise above them.
const SLAB: f64 = 0.55;
const DROP: f64 = 0.4;
const PARAPET: f64 = 1.1;
/// The whole height of such an edge, and how thick it is.
const RIM: f64 = PARAPET + SLAB + DROP;
const THICK: f64 = 0.3;
/// The back walls. A row of ceiling lamps runs a little way in front of them.
const WALL: f64 = 12.6;
const LAMPS_OUT: f64 = 1.2;
const LAMPS: f64 = WALL - LAMPS_OUT;
/// The other rows run this far behind the edges of the galleries.
const LAMPS_IN: f64 = 1.5;
/// The highest ceiling, half the width of the opening in it, and the height of the glass over that.
const TOP: f64 = 17.;
const OPENING: f64 = 8.4;
const GLASS: f64 = 18.4;
/// Two rows of strong lamps hang under the glass.
const ROOF_LAMPS: f64 = 4.2;

/// The height of the ceiling over each story, counted from the ground floor up.
fn ceiling(story: usize) -> f64 {
    LEVEL.get(story).map_or(TOP, |y| y - SLAB)
}

/// The half of a hall that a chunk covers. Everywhere in here `o` is meters to the left of the center line, `y` meters
/// up and `z` meters from the front door.
#[derive(Clone, Copy, Debug)]
struct Hall {
    site: Site,
    /// Where this half starts.
    z0: f64,
}

impl Hall {
    fn new(site: Site) -> Self {
        Self { site, z0: if path::hall(site.i) == 1 { 0. } else { L } }
    }

    fn is_first_half(&self) -> bool {
        self.z0 == 0.
    }

    /// Whether this half reaches there.
    fn holds(&self, z: f64) -> bool {
        (self.z0..self.z0 + L).contains(&z)
    }

    /// The same place counted along the whole avenue.
    fn along(&self, z: f64) -> f64 {
        self.site.z0 + z - self.z0
    }

    fn at(&self, o: f64, z: f64) -> Vec2 {
        self.site.at(o, self.along(z))
    }

    fn point(&self, o: f64, y: f64, z: f64) -> Vec3 {
        self.site.point(o, y, self.along(z))
    }

    /// Lets `b` work there from now on, turned like the avenue and by `turn` more, until its `pop`.
    fn stand(&self, b: &mut Builder, [o, y, z]: [f64; 3], turn: f64) {
        self.site.stand(b, [o, y, self.along(z)], turn);
    }
}

/// Half a hall, and what stands to the left and right of it.
pub fn hall(b: &mut Builder, rng: &mut Rng, site: &Site) {
    let hall = Hall::new(*site);
    b.tone = 128;
    b.bake = Some(light::bake(hall));
    shell::shell(b, &hall);
    walls::back_walls(b, rng, &hall);
    decks::decks(b, rng, &hall);
    furniture::furniture(b, rng, &hall);
    walkers::walkers(b, rng, &hall);
    ends::end_wall(b, rng, &hall);
    b.bake = None;
    ends::front(b, rng, &hall);
    ends::neighbors(b, rng, &hall);
}

/// The rail over a parapet, between two points on top of it.
fn handrail(b: &mut Builder, from: Vec3, to: Vec3) {
    let above = v3(0., 0.13, 0.);
    b.stick(from + above, to + above, 0.028, 0.028, M::Metal, 5);
}

/// The bright square of a lamp in a ceiling. `half` is half its width.
fn downlight(b: &mut Builder, [x, y, z]: [f64; 3], half: f64) {
    let corners = [[-half, -half], [half, -half], [half, half], [-half, half]].map(|[dx, dz]| v3(x + dx, y, z + dz));
    b.quad(corners, Face::new([0., 0., 1., 1.], [half * 2.; 2], M::Downlight, 0.5));
}
