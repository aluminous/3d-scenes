//! Street lamps, some with banners and some with a basket of flowers.

use super::Street;
use crate::builder::{BLOCK, Builder, Face, M};
use crate::city::shapes::on_side;
use crate::city::style::{COOL, Paint, SODIUM, bright};
use crate::kinds::Kind;
use crate::math::{Rng, v3};
use crate::path::{District, L, Place, bus_stop, cam_at};

/// The light a lamp gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bulb {
    Warm,
    Cool,
}

/// The height of the mast, and how far the arm reaches over the road.
const MAST: f64 = 9.5;
const ARM: f64 = 2.4;

/// A tapered concrete mast. Its arm reaches out along x.
pub fn lamp(b: &mut Builder, bulb: Bulb) {
    let (color, seed) = match bulb {
        Bulb::Warm => (SODIUM, 0.2),
        Bulb::Cool => (COOL, 0.8),
    };
    let top = v3(0., MAST, 0.);
    b.stick(v3(0., 0., 0.), top, 0.17, 0.1, M::Cast, 6);
    b.stick(top, v3(ARM, MAST + 0.7, 0.), 0.1, 0.07, M::Cast, 5);
    let [x0, x1] = [ARM - 0.75, ARM + 0.75];
    b.block([x0, MAST + 0.58, -0.2], [x1, MAST + 0.78, 0.2], M::Metal, 0.4, BLOCK);
    b.block([x0 + 0.13, MAST + 0.52, -0.14], [x1 - 0.13, MAST + 0.58, 0.14], M::Lamp, seed, BLOCK);
    b.light(ARM, MAST + 0.3, 0., bright(color, 260.), 30., 3);
}

/// Cloth on both sides of a mast, hung between two bars.
fn banners(b: &mut Builder, paint: Paint) {
    const WIDTH: f64 = 0.95;
    const FOOT: f64 = 4.75;
    const HEAD: f64 = 7.25;
    for side in [-1., 1.] {
        for (y, r) in [(HEAD + 0.05, 0.025), (FOOT - 0.05, 0.02)] {
            b.stick(v3(0., y, 0.), v3(0., y, side), r, r, M::Metal, 3);
        }
        let [near, far] = on_side(side, [0., WIDTH]);
        for (x, from, to) in [(0.012, far, near), (-0.012, near, far)] {
            let corners = [v3(x, FOOT, from), v3(x, FOOT, to), v3(x, HEAD, to), v3(x, HEAD, from)];
            b.quad(corners, Face::sized(WIDTH, HEAD - FOOT, M::Color, paint.seed()).e([0.8, 0., 0., 0.8]));
        }
    }
}

impl Street<'_> {
    pub fn lamps(&self, b: &mut Builder, rng: &mut Rng) {
        let i = self.site.i;
        for k in 0..3 {
            let mut z = self.site.z0 + (f64::from(k) + 0.4) * L / 3.;
            if self.on_zebra(z, 0.) {
                z = self.site.z0 + L / 2. + 4.8;
            }
            if !self.clear_of_legs(z, 1.) {
                continue;
            }
            let side = if (k + i) % 2 == 0 { -1. } else { 1. };
            let Some(side) = [side, -side].into_iter().find(|&side| !self.arm_in_the_way(side, z)) else {
                continue;
            };
            // it does not stand in a bus shelter
            if let Some(stop) = bus_stop(i, side).filter(|stop| (stop - z).abs() < 4.6) {
                z = stop + 5.2;
            }
            self.stand(b, side * self.edge(), z);
            self.lamp(b, rng, k);
            b.pop();
        }
    }

    /// How far from the center line the lamps stand.
    fn edge(&self) -> f64 {
        match self.place {
            Place::Canal => 12.02,
            Place::Garden => 13.2,
            Place::Street | Place::Hall => 9.2,
        }
    }

    /// Whether the camera would fly into the arm of a lamp.
    fn arm_in_the_way(&self, side: f64, z: f64) -> bool {
        let eye = cam_at(z);
        (eye.off - side * (self.edge() - ARM)).abs() < 3.6 && (eye.y - MAST - 0.8).abs() < 3.4
    }

    fn lamp(&self, b: &mut Builder, rng: &mut Rng, k: i32) {
        let i = self.site.i;
        lamp(b, if matches!(self.district, District::Ministry | District::Monolith) { Bulb::Cool } else { Bulb::Warm });
        if matches!(self.district, District::Ministry | District::Garden) {
            let paint = if (i * 2 + k) % 3 == 0 {
                Paint::Brick
            } else if (i + k) % 2 == 0 {
                Paint::Teal
            } else {
                Paint::Ochre
            };
            banners(b, paint);
        } else if rng.chance(0.6) {
            b.prop(Kind::Flowers, [0.1, 3.4, 0.], 0., 0.75, rng.unit(), 1.);
        }
    }
}
