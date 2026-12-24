//! The two sides of the avenue: a building at the front of each, two behind it, and two more in the distance.

use super::building::{Building, Lot};
use super::facade::Facade::{self, Blind, Fins, Hidden, Ribbon, Ribs, Slots};
use super::planting::{bed, plant};
use super::site::heading;
use super::skyline::Tower;
use super::style::Style;
use super::volume::{Soffit, Volume};
use crate::builder::Builder;
use crate::kinds::Plant;
use crate::math::{Rng, Vec2, v2};
use crate::path::{Crossing, District, HW, L, crossing, district, hall, path_x};

pub fn buildings(b: &mut Builder, i: i32) {
    let z = f64::from(i) * L + L / 2.;
    // to the left of the avenue, seen from the middle of the chunk
    let middle = v2(path_x(z), L / 2.);
    let left = Vec2::from_angle(-heading(z));
    for side in [-1., 1.] {
        let seed = i.wrapping_mul(104_729).wrapping_add(if side > 0. { 7 } else { 3 });
        Row { i, side, middle, out: left * side }.build(b, &mut Rng::new(seed));
    }
}

/// Everything on one side.
struct Row {
    i: i32,
    /// 1 on the left, -1 on the right.
    side: f64,
    middle: Vec2,
    /// Away from the avenue.
    out: Vec2,
}

impl Row {
    fn build(&self, b: &mut Builder, rng: &mut Rng) {
        let district = district(self.i);
        let style = Style::new(rng, district);
        let kind = self.kind(rng, district);
        let (w, d) = (rng.range(42., 57.), rng.range(17., 26.));
        let back = self.set_back(rng, district) + if kind == Building::Pods { 2.5 } else { 0. };
        b.tone = rng.int(20, 235);

        let front = self.middle + self.out * (HW + back);
        let y = if district == District::Water { 0.15 } else { 0.1 };
        let yaw = (-self.out.x).atan2(-self.out.y);
        b.push(front.x, y, front.y, yaw);
        b.push(rng.range(-2., 2.), 0., 0., 0.);
        // a hall fills the front lots itself
        if hall(self.i) == 0 {
            kind.build(b, rng, Lot { w, d, set_back: back > 6. }, &style);
            if kind.beds() {
                beds(b, rng, w, kind != Building::Ziggurat);
            }
        }
        b.pop();
        for x in [-16., 16.] {
            building_behind(b, rng, x, -d - 26., kind.tall(), district);
        }
        b.pop();

        for z in [-17., 17.] {
            let at = v2(self.middle.x + self.out.x * rng.range(118., 250.), self.middle.y + self.out.y * 150. + z);
            let size = [rng.range(16., 34.), rng.range(14., 26.), rng.range(40., 130.)];
            Tower { at, yaw, size }.build(b, rng);
        }
    }

    /// What is built here. Mostly not the same as in the chunk before.
    fn kind(&self, rng: &mut Rng, district: District) -> Building {
        let left = self.side > 0.;
        let kind = Building::at(self.i, left, district);
        if kind == Building::at(self.i - 1, left, district) && rng.chance(0.6) { kind.instead(district) } else { kind }
    }

    /// How far back from the avenue it stands. The structures that span the avenue need room.
    fn set_back(&self, rng: &mut Rng, district: District) -> f64 {
        let span = match crossing(self.i) {
            Some(Crossing::Portal) => 17.,
            Some(Crossing::Oculus) => 19.5,
            _ => 0.,
        };
        let [least, most] = match district {
            District::Garden => [0., 5.],
            District::Monolith => [1., 5.],
            District::Water => [1.4, 6.],
            District::Housing | District::Ministry => [0., 6.],
        };
        span + rng.range(least, most)
    }
}

/// Up to three beds along the foot of a building, perhaps with a cherry tree in each.
fn beds(b: &mut Builder, rng: &mut Rng, w: f64, trees: bool) {
    use Plant::{Bush, Fern, Flowers, Grass};
    const MIXES: [&[Plant]; 3] =
        [&[Bush, Fern, Bush, Grass], &[Flowers, Bush, Flowers, Grass], &[Grass, Grass, Flowers]];
    for x in [-w / 3., 0., w / 3.] {
        if !rng.chance(0.7) {
            continue;
        }
        let half = w * 0.13;
        let mix = rng.pick(&MIXES);
        bed(b, rng, [x - half, x + half], [0.06, 0.56], [0.7, 2.2], mix, 1.);
        if trees {
            let size = rng.range(0.55, 0.75);
            plant(b, rng, Plant::Cherry, [x, 0.5, 1.45], size);
        }
    }
}

/// A plainer and taller building behind the first, seen over the rooftops and through the gaps.
fn building_behind(b: &mut Builder, rng: &mut Rng, x: f64, z: f64, tall: bool, district: District) {
    const FACADES: [Facade; 5] = [Fins, Ribs, Ribbon, Slots, Ribs];
    let (w, d) = (rng.range(16., 30.), rng.range(12., 20.));
    let h = rng.range(34., 105.) * if tall { 1. } else { 0.8 };
    let x = x + rng.range(-4., 4.);
    let z = z - rng.range(0., 26.);
    b.tone = rng.int(20, 235);
    let facade = rng.pick(&FACADES);
    let style = Style { story: 4., bay: Some(3.4), ..Style::new(rng, district) };
    let [x0, x1] = [x - w / 2., x + w / 2.];
    let tower = Volume::new([x0, x1], [0., h], [z - d, z], [facade, Ribs, Hidden, Ribs]);
    Volume { roof: true, ..tower }.build(b, rng, &style);
    // a wider part juts out near the top
    if rng.chance(0.5) {
        let y = h * 0.7;
        let wide = Volume::new([x0 - 3., x1 + 3.], [y, y + 8.], [z - d, z + 3.], [Ribbon, Blind, Hidden, Blind]);
        Volume { soffit: Soffit::Front(3.), ..wide }.build(b, rng, &style);
    }
}
