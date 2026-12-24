//! The plan of the avenue.

use super::Out;
use brutalist_city::math::{Rng, hash};
use brutalist_city::path::*;

pub fn numbers(out: &mut Out, args: &str) {
    let (from, to) = args.split_once("..").map_or((-30, 400), |(a, b)| (a.parse().unwrap(), b.parse().unwrap()));
    let (mut chunks, mut sides, mut points, mut chance) = (vec![], vec![], vec![], vec![]);
    for i in from..to {
        chunks.extend([
            district(i) as i32 as f64,
            place(i) as i32 as f64,
            f64::from(hall(i)),
            crossing(i).map_or(-1., |c| c as i32 as f64),
            walkway(i),
            f64::from(u8::from(level(i))),
            f64::from(u8::from(bridged(i))),
            cross_at(i).unwrap_or(-1.),
        ]);
        sides.extend([-1., 1.].map(|s| bus_stop(i, s).unwrap_or(-1.)));
        for k in 0..40 {
            let z = (f64::from(i) + f64::from(k) / 40.) * L;
            let e = cam_at(z);
            points.extend([path_x(z), path_dx(z), road_y(z), garden_path(z)]);
            points.extend([e.x, e.y, e.z, e.off, e.pitch, e.yaw, e.heading]);
            for s in [-1., 0., 1.] {
                let w = walk_band(z, s);
                points.extend([w.near, w.far, w.y]);
            }
        }
    }
    let mut rng = Rng::new(12345);
    for i in 0..300 {
        chance.extend([rng.unit(), rng.range(-3., 5.), f64::from(rng.int(2, 9)), f64::from(u8::from(rng.chance(0.3)))]);
        chance.extend([rng.pick(&[1., 2., 3., 4., 5.]), hash(i, i * 7 - 90), hash(-i * 77, 3)]);
    }
    out.floats("chance", chance);
    out.floats("chunks", chunks);
    out.floats("sides", sides);
    out.floats("points", points);
}
