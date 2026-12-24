//! Everything on wheels: cars, a van, a lorry, a bus on two decks, a bicycle.
//!
//! x runs to the left of the driver, y up, z ahead; the wheels stand at y = 0. How much room each vehicle needs and where its
//! driver sits is in fleet.rs.
//!
//! The cars and the van are all made by the same steps from a plan, of which there is one for each in plans.rs. The body is an
//! outline seen from above that is stacked in levels (shape.rs); all other parts are laid on its surface.

use crate::fleet::FLEET;
use crate::kinds::Kind;
use crate::kit::{Detail, Kit};
use crate::math::{Vec3, v3};

pub mod bicycle;
mod body;
pub mod bus;
mod cabin;
mod ends;
mod inside;
mod lamp;
pub mod lorry;
mod plans;
mod shape;
mod trim;
mod wheel;

/// The two ends of a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Front,
    Back,
}

impl End {
    const BOTH: [End; 2] = [End::Front, End::Back];

    /// Which way it looks along z: 1 ahead, -1 back.
    fn sign(self) -> f64 {
        match self {
            End::Front => 1.,
            End::Back => -1.,
        }
    }

    fn way(self) -> Vec3 {
        Vec3::Z * self.sign()
    }
}

/// The left and the right side of a vehicle: the sign of x there.
const SIDES: [f64; 2] = [1., -1.];

/// Moves a point of the left side to the given side.
fn on_side(side: f64, p: Vec3) -> Vec3 {
    v3(p.x * side, p.y, p.z)
}

/// The same for a stretch along x. The smaller end comes first.
fn span(side: f64, [a, b]: [f64; 2]) -> [f64; 2] {
    if side > 0. { [a, b] } else { [-b, -a] }
}

/// A car or a van, from its plan.
pub fn car(kit: &mut Kit, kind: Kind, detail: Detail) {
    let vehicle = FLEET.iter().find(|v| v.kind == kind).expect("a vehicle of the fleet");
    let car = &shape::Shape::new(vehicle, plans::plan(kind), detail);
    body::shell(kit, car);
    body::lids(kit, car);
    ends::ends(kit, car);
    trim::bumpers(kit, car);
    for side in SIDES {
        cabin::side(kit, car, side);
        trim::side(kit, car, side);
    }
    cabin::screens(kit, car);
    cabin::roof(kit, car);
    inside::inside(kit, car);
    trim::wheels(kit, car);
}
