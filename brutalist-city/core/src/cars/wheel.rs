//! Wheels, which the shader turns and steers.

use super::on_side;
use crate::kit::{Detail, Joint, Kit, Motion, Sheet, Uv, away_from, grid, towards};
use crate::math::{TAU, Vec3, round, v3};
use crate::props::finish::*;

#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// 1 on the left, -1 on the right.
    pub side: f64,
    /// Its middle: how far out, how far ahead.
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    /// Width of the tire.
    pub width: f64,
    pub steers: bool,
    /// Of a lorry or a bus, with a hub that stands out.
    pub heavy: bool,
}

pub fn wheel(kit: &mut Kit, detail: Detail, wheel: Wheel) {
    let Wheel { side, z, radius, steers, heavy, .. } = wheel;
    let (fine, half) = (detail == Detail::Fine, wheel.width / 2.);
    let sides = detail.of([if heavy { 26 } else { 20 }, 10, 7]);

    // the shader knows the place of the hub to a centimeter only
    let hub = v3(round(side * wheel.x * 100.) / 100., radius, z);
    let joint = Joint { motion: if steers { Motion::Steers } else { Motion::Rolls }, hub };
    let rings = |rings: &[[f64; 2]]| {
        grid(rings, 0..sides, |&[r, out], i| {
            let (sin, cos) = (f64::from(i) / f64::from(sides) * TAU).sin_cos();
            hub + v3(side * out, cos * r, sin * r)
        })
    };
    let uv = |p: Vec3, _, _| [(p.y - radius) / radius, (p.z - z) / radius];
    let around = Sheet { closed: true, uv: Uv::By(&uv), ..away_from(hub - on_side(side, Vec3::X * 0.4)) };
    let outside = Sheet { closed: true, uv: Uv::By(&uv), ..towards(Vec3::X * side) };
    let (tire, rim) = (TIRE.joint(joint), RIM.joint(joint));

    // the tread, then the side of the tire down to the rim. Each ring: radius, how far out
    let edge = radius * if heavy { 0.64 } else { 0.66 };
    let shoulder = [radius * 0.93, half];
    let (tread, wall): (&[_], &[_]) = if fine {
        (
            &[[radius, -half], [radius, half - 0.035], [radius * 0.985, half - 0.012], shoulder],
            &[shoulder, [radius * 0.80, half + 0.005], [edge, half - 0.006]],
        )
    } else {
        (&[[radius, -half], [radius, half - 0.035], shoulder], &[shoulder, [edge, half - 0.006]])
    };
    kit.sheet(&rings(tread), tire, around);
    kit.sheet(&rings(wall), tire, outside);

    if detail == Detail::Coarse {
        return kit.sheet(&rings(&[[edge, half - 0.008], [0.001, half - 0.01]]), rim, outside);
    }
    let dish = [[1., -0.004], [0.97, 0.002], [0.93, -0.014], [0.80, -0.046], [0.52, -0.034]];
    kit.sheet(&rings(&dish.map(|[r, out]| [edge * r, half + out])), rim, outside);
    let (cap, finish) = if heavy {
        ([[0.52, -0.034], [0.46, 0.030], [0.30, 0.045], [0.001, 0.048]], rim)
    } else {
        ([[0.52, -0.034], [0.49, -0.014], [0.34, 0.004], [0.001, 0.010]], HUBCAP.joint(joint))
    };
    kit.sheet(&rings(&cap.map(|[r, out]| [edge * r + 0.0005, half + out])), finish, outside);
}
