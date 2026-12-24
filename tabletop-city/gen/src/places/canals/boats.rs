//! Boats on the ring canals, on the moat and in the harbour.

use super::station::ISLE;
use super::town::*;
use crate::places::cruise;
use crate::prelude::*;

/// The rounds of ships and ferries in the harbour: kind, speed, how far along the round they start, size, course.
/// The container ship is small enough for the bridge of the expressway, and passes it in the middle of the water.
#[rustfmt::skip]
const ROUNDS: [(u8, f64, f64, f64, &[P2]); 5] = [
    (boat::FERRY, 7.0, 0.0, 1.0, &[
        [-120.0, 520.0], [-60.0, 760.0], [60.0, 950.0], [200.0, 950.0], [180.0, 760.0], [60.0, 540.0],
    ]),
    (boat::FERRY, 7.0, 200.0, 1.0, &[
        [260.0, 520.0], [420.0, 700.0], [520.0, 930.0], [380.0, 950.0], [240.0, 760.0],
    ]),
    (boat::FREIGHTER, 5.0, 900.0, 1.0, &[
        [-1900.0, 960.0], [-900.0, 800.0], [100.0, 830.0], [900.0, 760.0], [1800.0, 860.0], [2600.0, 1060.0],
        [1700.0, 960.0], [800.0, 900.0], [-200.0, 900.0], [-1200.0, 930.0],
    ]),
    (boat::FREIGHTER, 5.5, 3100.0, 1.0, &[
        [-1700.0, 1010.0], [-600.0, 900.0], [600.0, 860.0], [1500.0, 800.0], [2400.0, 1000.0], [1500.0, 880.0],
        [500.0, 790.0], [-700.0, 780.0], [-1500.0, 830.0],
    ]),
    (boat::CONTAINER_SHIP, 4.5, 900.0, 0.78, &[
        [3400.0, 1500.0], [2300.0, 1090.0], [1500.0, 930.0], [1080.0, 850.0], [700.0, 890.0], [-500.0, 980.0],
        [-1300.0, 1010.0], [-600.0, 940.0], [800.0, 830.0], [1600.0, 870.0], [2500.0, 1010.0], [3800.0, 1330.0],
    ]),
];

/// The columns of the railway in the harbour stand 27 m apart. This is the x of the gap between two of them that is
/// nearest to x, but outside the yachts beside the station.
fn between_columns(x: f64) -> f64 {
    243.0 + 27.0 * round((x - 243.0) / 27.0).max(1.0)
}

impl Town {
    /// Tour boats: along every canal, and back across the harbour.
    pub fn canal_boats(&self, city: &mut City) {
        for (t, bank) in self.banks[..self.banks.len() - 1].iter().enumerate() {
            let r = bank + CANAL / 2.0;
            let mut course: Vec<P2> = (0..=24).map(|i| on_arc(r, PI * (1.0 - i as f64 / 24.0))).collect();
            // from the eastern mouth to the middle; on to the western one it is the same the other way round
            let way = if r < ISLE.x1 {
                // straight through the middle arches of the bridges to the station's island
                let z = FRONT + 14.0;
                vec![[r - 3.0, z - 8.0], [r - 20.0, z], [r - 50.0, z], [0.0, z]]
            } else {
                // round the island
                vec![[between_columns(r), ISLE.z0 + 50.0], [r * 0.86, ISLE.z1 + 60.0], [0.0, ISLE.z1 + 95.0]]
            };
            course.extend(&way);
            course.extend(way.iter().rev().skip(1).map(|p| [-p[0], p[1]]));
            let (len, n) = (PI * r + 2.4 * r, 4 + t);
            for i in 0..n {
                cruise(city, boat::CANAL_BOAT, &course, 4.2, i as f64 * len / n as f64, 0.95);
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
        // through the middle of the mouths of the moat
        let (x, z) = (between_columns(self.wall + 26.0), ISLE.z0 + 70.0);
        course.extend([fort.at(0.0, 26.0), [x, z], [self.wall * 0.6, 640.0]]);
        course.extend([[-self.wall * 0.6, 640.0], [-x, z], fort.at(PI, 26.0)]);
        for s0 in [0.0, 1700.0] {
            cruise(city, boat::LAUNCH, &course, 6.0, s0, 0.8);
        }
    }
}

/// Ferries, two freighters and a container ship in the harbour, and a cruise ship at the far bank.
pub fn harbour_boats(city: &mut City, cx: &Ctx) {
    for (kind, v, s0, scale, course) in ROUNDS {
        cruise(city, kind, course, v, s0, scale);
    }
    if let Some(l) = near_shore(cx, 700.0, 1040.0) {
        let shore = &cx.shores[l.s];
        let (n, p) = (shore.normal(l.i), shore.at(l.i, -23.0));
        city.moor(boat::CRUISE_SHIP, p[0], p[1], atan2(-n[0], n[1]), 1.0);
        city.view("liner", "Cruise ship", [p[0], 14.0, p[1]], 2.7, 0.3, 360.0);
    }
}
