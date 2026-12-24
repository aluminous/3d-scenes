//! Between the pavement and the road: planted verges and bollards, and parked cars. Along the quay, boats.

use super::{BAYS, Street};
use crate::builder::{Builder, M};
use crate::city::planting::bed;
use crate::city::shapes::{STANDING, only};
use crate::city::site::heading;
use crate::fleet::PARKED;
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng};
use crate::path::{District, bus_stop, hall, road_y};
use std::f64::consts::FRAC_PI_2;

impl Street<'_> {
    /// Hedges, flowers and grasses, here and there two bollards instead.
    pub fn verge(&self, b: &mut Builder, rng: &mut Rng, side: f64) {
        let stop = self.bus_bay(side).map(|(bay, _)| bay);
        for k in 0..BAYS {
            let z = self.bay(k);
            if self.on_zebra(z, 0.) || stop == Some(k) {
                continue;
            }
            if rng.chance(0.7) {
                self.stand(b, side * 9.1, z);
                self.verge_bed(b, rng);
                b.pop();
            } else {
                for along in [-2., 0.6] {
                    self.stand(b, side * 8.8, z + along);
                    b.block([-0.2, 0., -0.2], [0.2, 0.8, 0.2], M::Cast, rng.unit(), only(STANDING));
                    b.pop();
                }
            }
        }
    }

    fn verge_bed(&self, b: &mut Builder, rng: &mut Rng) {
        use Plant::{Bush, Fern, Flowers, Grass};
        let mut fill = |rng: &mut Rng, mix: &[Plant], density: f64| {
            bed(b, rng, [-0.55, 0.55], [0., 0.3], [-3., 3.], mix, density);
        };
        let hedge = self.district == District::Ministry;
        match if hedge { 0 } else { rng.int(0, 2) } {
            0 => {
                fill(rng, &[Flowers], 0.01);
                for z in [-2., 0., 2.] {
                    b.prop(Kind::Hedge, [0., 0.2, z], FRAC_PI_2, 0.9, rng.unit(), 1.);
                }
            }
            1 => fill(rng, &[Grass, Flowers, Grass, Bush], 1.35),
            _ => fill(rng, &[Flowers, Bush, Flowers, Fern], 1.35),
        }
    }

    /// One car to a place, in some of the places.
    pub fn parked_cars(&self, b: &mut Builder, rng: &mut Rng, side: f64) {
        const PLACE: f64 = 6.;
        let taken = match self.district {
            District::Housing => 0.72,
            District::Ministry => 0.4,
            _ => 0.55,
        };
        let stops = [-1, 0, 1].map(|k| bus_stop(self.site.i + k, side));
        // where a bus swings in and out again
        let bus = |z: f64| stops.iter().flatten().any(|stop| (-23.2..16.2).contains(&(side * (stop - z))));
        let ramp = |z: f64| road_y(z - PLACE / 2.) < -0.01 || road_y(z + PLACE / 2.) < -0.01;
        let first = (self.site.z0 / PLACE - 0.5).ceil();
        let places = (0..).map(|k| (first + f64::from(k) + 0.5) * PLACE).take_while(|&z| z < self.site.z1());
        for z in places {
            if self.on_zebra(z, 2.) || bus(z) || ramp(z) || !rng.chance(taken) {
                continue;
            }
            let o = side * (6.78 + rng.range(-0.1, 0.1));
            let at = self.site.point(o, 0., z + rng.range(-0.3, 0.3));
            let kind = rng.pick(&PARKED);
            let yaw = heading(z) + if side > 0. { PI } else { 0. } + rng.range(-0.02, 0.02);
            b.prop(kind, at.into(), yaw, 1., rng.unit(), 1.);
        }
    }

    pub fn boats(&self, b: &mut Builder, rng: &mut Rng, side: f64) {
        let i = self.site.i;
        for k in 0..4 {
            // in front of a hall the water ends
            let ends = (k == 0 && hall(i - 1) != 0) || (k == 3 && hall(i + 1) != 0);
            if !rng.chance(0.55) || ends {
                continue;
            }
            let z = self.site.z0 + (f64::from(k) + 0.5) * 16.;
            let at = self.site.point(side * 9.75, -1.66, z);
            let yaw = heading(z) + if rng.chance(0.5) { PI } else { 0. } + rng.range(-0.015, 0.015);
            b.prop(Kind::Boat, at.into(), yaw, 1., rng.unit(), 1.);
        }
    }
}
