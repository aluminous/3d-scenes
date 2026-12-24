//! Boats on the ring canals, on the moat and in the harbour.

use super::station::ISLE;
use super::town::*;
use crate::places::cruise;
use crate::prelude::*;

impl Town {
    /// Tour boats: along every canal, and back across the harbour.
    pub fn canal_boats(&self, city: &mut City) {
        for (t, bank) in self.banks[..self.banks.len() - 1].iter().enumerate() {
            let r = bank + CANAL / 2.0;
            let mut course: Vec<P2> = (0..=24).map(|i| on_arc(r, PI * (1.0 - i as f64 / 24.0))).collect();
            if r < ISLE.x1 {
                course.extend([r, 0.0, -r].map(|x| [x, FRONT + 14.0]));
            } else {
                // round the station's island
                let (near, far, x) = (FRONT + 50.0, ISLE.z1 + 60.0, r * 0.86);
                course.extend([[r, near], [x, far], [0.0, ISLE.z1 + 95.0], [-x, far], [-r, near]]);
            }
            let (len, n) = (PI * r + 2.4 * r, 4 + t);
            for i in 0..n {
                cruise(city, 6, &course, 4.2, i as f64 * len / n as f64, 0.95);
            }
        }
    }
    /// Two small boats that go round the bastions and islands of the moat, and back through the harbour.
    pub fn moat_boats(&self, city: &mut City) {
        let (fort, a) = (&self.fort, self.angle);
        let mut course = Vec::new();
        for k in (0..self.sectors).rev() {
            let mid = (k as f64 + 0.5) * a;
            let side = 0.56 * a / 2.0;
            course.extend([fort.at(mid + side, 74.0), fort.at(mid, 128.0), fort.at(mid - side, 74.0)]);
            if k > 0 {
                course.push(fort.at(mid - a / 2.0, 143.0));
            }
        }
        let (x, z) = (self.wall + 26.0, FRONT + 60.0);
        course.extend([[x, z], [self.wall * 0.6, 640.0], [-self.wall * 0.6, 640.0], [-x, z]]);
        for s0 in [0.0, 1700.0] {
            cruise(city, 2, &course, 6.0, s0, 0.8);
        }
    }
}

/// Ferries, two coasters and a container ship in the harbour, and a cruise ship at the far bank.
pub fn harbour_boats(city: &mut City, cx: &Ctx) {
    const FERRY: [P2; 6] =
        [[-120.0, 520.0], [-60.0, 760.0], [60.0, 1000.0], [200.0, 1000.0], [180.0, 760.0], [60.0, 540.0]];
    const FERRY_EAST: [P2; 5] = [[260.0, 520.0], [420.0, 700.0], [520.0, 980.0], [380.0, 1000.0], [240.0, 760.0]];
    const COASTER: [P2; 10] = [
        [-1900.0, 960.0],
        [-900.0, 800.0],
        [100.0, 830.0],
        [900.0, 760.0],
        [1800.0, 860.0],
        [2600.0, 1060.0],
        [1700.0, 960.0],
        [800.0, 900.0],
        [-200.0, 900.0],
        [-1200.0, 930.0],
    ];
    const COASTER_WEST: [P2; 9] = [
        [-1700.0, 1010.0],
        [-600.0, 900.0],
        [600.0, 860.0],
        [1500.0, 800.0],
        [2400.0, 1000.0],
        [1500.0, 880.0],
        [500.0, 790.0],
        [-700.0, 780.0],
        [-1500.0, 830.0],
    ];
    const CONTAINERS: [P2; 11] = [
        [3400.0, 1500.0],
        [2300.0, 1090.0],
        [1500.0, 960.0],
        [700.0, 960.0],
        [-500.0, 980.0],
        [-1300.0, 1010.0],
        [-600.0, 940.0],
        [800.0, 830.0],
        [1600.0, 870.0],
        [2500.0, 1010.0],
        [3800.0, 1330.0],
    ];
    cruise(city, 0, &FERRY, 7.0, 0.0, 1.0);
    cruise(city, 0, &FERRY_EAST, 7.0, 200.0, 1.0);
    cruise(city, 1, &COASTER, 5.0, 900.0, 1.0);
    cruise(city, 1, &COASTER_WEST, 5.5, 3100.0, 1.0);
    cruise(city, 3, &CONTAINERS, 4.5, 900.0, 1.0);
    if let Some(l) = near_shore(cx, 700.0, 1040.0) {
        let shore = &cx.shores[l.s];
        let (n, p) = (shore.normal(l.i), shore.at(l.i, -23.0));
        city.moor(4, p[0], p[1], atan2(-n[0], n[1]), 1.0);
        city.view("liner", "Cruise ship", [p[0], 14.0, p[1]], 2.7, 0.3, 360.0);
    }
}
