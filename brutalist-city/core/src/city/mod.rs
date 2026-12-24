//! What stands along the avenue. A chunk of it depends on nothing but its number: district, ground, what stands on the
//! pavements, two building lots with more behind them, and perhaps a structure that spans the road.

mod building;
mod crossings;
pub(crate) mod facade;
mod ground;
mod lots;
pub(crate) mod planting;
pub(crate) mod shapes;
pub(crate) mod site;
mod skyline;
mod street;
pub(crate) mod style;
pub(crate) mod volume;

pub use skyline::{FAR, build_far};

use crate::builder::{Builder, Chunk};
use crate::hall;
use crate::math::{Rng, v2};
use crate::path::{L, crossing, district, path_x};
use site::{Site, heading};
use style::Style;

/// Chunk `i` of the avenue.
pub fn build_chunk(i: i32) -> Chunk {
    let mut b = Builder::new();
    let mut rng = Rng::new(i.wrapping_mul(7919).wrapping_add(13));
    let site = Site::new(i);
    ground::ground(&mut b, &mut rng, &site);
    if crate::path::hall(i) == 0 {
        street::street(&mut b, &mut rng, &site);
    } else {
        hall::hall(&mut b, &mut rng, &site);
    }
    lots::buildings(&mut b, i);
    span(&mut b, &site);
    b.done()
}

/// The structure over the avenue, if there is one.
fn span(b: &mut Builder, site: &Site) {
    let Some(kind) = crossing(site.i) else { return };
    let mut rng = Rng::new(site.i.wrapping_mul(31_337).wrapping_add(5));
    b.tone = rng.int(30, 220);
    let z = site.z0 + L / 2.;
    let at = v2(path_x(z), L / 2.);
    b.push(at.x, 0., at.y, heading(z));
    let style = Style::new(&mut rng, district(site.i));
    crossings::build(b, &mut rng, site.i, kind, &style);
    b.pop();
}
