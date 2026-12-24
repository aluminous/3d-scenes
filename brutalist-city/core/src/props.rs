//! Everything that stands about in numbers, people aside: trees, plants, vehicles, furniture. Each kind is modeled once, at
//! up to three levels of detail, and drawn many times.
//!
//! x runs to the left, y up and z ahead; feet and wheels stand at y = 0. Meters.

use crate::builder::Chunk;
use crate::cars;
use crate::kinds::Kind;
use crate::kit::{Detail, Kit};
use crate::math::{Rng, v3};

mod boat;
pub mod finish;
mod furniture;
mod leaves;
mod plants;
mod street;
mod trees;

/// One level of detail of a thing.
pub struct Model {
    pub mesh: Chunk,
    /// How many corners come before the panes of clear glass, which are drawn last.
    pub clear: u32,
    /// How far from its place it reaches in any direction.
    pub radius: f64,
}

/// How a kind of thing is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Info {
    /// How far away each level of detail is good enough, in meters. Beyond the last nothing is drawn.
    pub reach: &'static [f64],
    /// How many of the shadow maps it is drawn into, from the finest on.
    pub shade: u8,
}

pub fn info(kind: Kind) -> Info {
    use Kind::*;
    let (reach, shade): (&[f64], u8) = match kind {
        Plane0 | Plane1 | Plane2 | Birch0 | Birch1 | Pine0 | Pine1 | Cherry0 | Cherry1 | Column0 | Column1 => {
            (&[52., 170., 1100.], 3)
        }
        Ficus | Ball => (&[30., 90., 210.], 3),
        Bush0 | Bush1 | Trail => (&[26., 210.], 1),
        Hedge | Fern | Grass | Flowers | Palm => (&[26., 130.], 1),
        Saloon | Estate | Hatch | Coupe | Van | Taxi => (&[15., 52., 420.], 2),
        Lorry => (&[16., 56., 460.], 2),
        Bus => (&[22., 70., 540.], 2),
        Bike => (&[14., 110.], 2),
        Boat => (&[60., 330.], 2),
        Shell => (&[20., 100.], 1),
        Bench | Chair | Round | Parasol | Table | SlabTable | Sofa | Pot | Box | Bin | Board | Beacon | BusFlag => {
            (&[130.], 1)
        }
    };
    Info { reach, shade }
}

/// All levels of detail of every kind, in the order of `Kind::ALL`.
pub fn build() -> Vec<Vec<Model>> {
    let levels = |kind: Kind| Detail::ALL.into_iter().take(info(kind).reach.len());
    Kind::ALL.iter().map(|&kind| levels(kind).map(|detail| model(kind, detail)).collect()).collect()
}

fn model(kind: Kind, detail: Detail) -> Model {
    let mut kit = Kit::new();
    make(&mut kit, kind, detail);
    let (mesh, clear) = kit.done();
    let [x, y, z] = [0, 1, 2].map(|a| f64::from(mesh.min[a].abs().max(mesh.max[a].abs())));
    Model { mesh, clear, radius: v3(x, y, z).length() }
}

/// Models a thing. The numbers for trees and plants are seeds: each gives another one of the same sort.
fn make(kit: &mut Kit, kind: Kind, detail: Detail) {
    use trees::*;
    match kind {
        Kind::Plane0 => tree(kit, &PLANE, 255, detail),
        Kind::Plane1 => tree(kit, &PLANE, 272, detail),
        Kind::Plane2 => tree(kit, &PLANE, 289, detail),
        Kind::Birch0 => tree(kit, &BIRCH, 255, detail),
        Kind::Birch1 => tree(kit, &BIRCH, 272, detail),
        Kind::Pine0 => tree(kit, &PINE, 224, detail),
        Kind::Pine1 => tree(kit, &PINE, 241, detail),
        Kind::Cherry0 => tree(kit, &CHERRY, 286, detail),
        Kind::Cherry1 => tree(kit, &CHERRY, 303, detail),
        Kind::Column0 => tree(kit, &COLUMN, 286, detail),
        Kind::Column1 => tree(kit, &COLUMN, 303, detail),
        Kind::Ficus => tree(kit, &FICUS, 255, detail),
        Kind::Ball => tree(kit, &BALL, 224, detail),

        Kind::Bush0 => plants::bush(kit, &mut Rng::new(704), detail),
        Kind::Bush1 => plants::bush(kit, &mut Rng::new(713), detail),
        Kind::Hedge => plants::hedge(kit, &mut Rng::new(705), detail),
        Kind::Fern => plants::fern(kit, &mut Rng::new(704), detail),
        Kind::Grass => plants::grass(kit, &mut Rng::new(705), detail),
        Kind::Flowers => plants::flowers(kit, &mut Rng::new(707), detail),
        Kind::Trail => plants::creeper(kit, &mut Rng::new(705), detail),
        Kind::Palm => plants::palm(kit, &mut Rng::new(704), detail),

        Kind::Saloon | Kind::Estate | Kind::Hatch | Kind::Coupe | Kind::Van | Kind::Taxi => {
            cars::car(kit, kind, detail)
        }
        Kind::Lorry => cars::lorry::lorry(kit, detail),
        Kind::Bus => cars::bus::bus(kit, detail),
        Kind::Bike => cars::bicycle::bicycle(kit, detail),

        Kind::Bench => furniture::bench(kit),
        Kind::Chair => furniture::chair(kit),
        Kind::Round => furniture::round_table(kit),
        Kind::Parasol => furniture::parasol(kit),
        Kind::Shell => furniture::shell(kit, detail),
        Kind::Table => furniture::table(kit),
        Kind::SlabTable => furniture::slab_table(kit),
        Kind::Sofa => furniture::sofa(kit),
        Kind::Pot => furniture::pot(kit),
        Kind::Box => furniture::planter(kit),

        Kind::Bin => street::bin(kit),
        Kind::Board => street::board(kit),
        Kind::Beacon => street::beacon(kit),
        Kind::BusFlag => street::bus_stop(kit),
        Kind::Boat => boat::boat(kit),
    }
}
