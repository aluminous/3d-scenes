//! A grid of sun-breakers on a colonnade.

use super::Lot;
use super::details::colonnade;
use crate::builder::{Builder, M};
use crate::city::facade::Facade::{Blind, Coffer, Hidden, Punched, Ribbon, Ribs, Shops};
use crate::city::style::Style;
use crate::city::volume::{Soffit, Volume};
use crate::math::Rng;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let (x0, x1) = (-lot.w / 2., lot.w / 2.);
    let base = rng.range(5., 9.);
    let top = base + f64::from(rng.int(7, 17)) * style.story;
    let facade = rng.pick(&[Coffer, Coffer, Punched]);

    let front = if rng.chance(0.7) { Shops } else { Ribbon };
    let ground = Volume::new([x0 + 3., x1 - 3.], [0., base], [-lot.d + 2., -5.], [front, Blind, Hidden, Blind]);
    Volume { parapet: 0., ..ground }.build(b, rng, &Style { story: base, porch: 5., ..*style });
    colonnade(b, rng, [x0 + 0.6, x1 - 0.6], base, -1.);
    let body = Volume::new([x0, x1], [base, top], [-lot.d, 0.], [facade, facade, Hidden, facade]);
    Volume { soffit: Soffit::Front(6.), roof: true, parapet: 2.4, ..body }.build(b, rng, style);

    if rng.chance(0.6) {
        let w = rng.range(6., 11.);
        let x = rng.range(x0 + 4., x1 - w - 4.);
        let height = top + rng.range(6., 14.);
        let tower = Volume::new([x, x + w], [0., height], [-lot.d * 0.8, 1.6], [Ribs, Blind, Blind, Blind]);
        tower.build(b, rng, &Style { mat: M::Board, ..*style });
        b.clear([x - 1.5, x + w + 1.5], [-5., 2.]);
    }
}
