//! The painted body of a car: sides, nose and tail in one smooth shell, and the lids on top of it.

use super::shape::Shape;
use super::{End, SIDES, on_side};
use crate::kit::{AS_LAID, Detail, Front, Grid, Kit, Sheet, Uv, grid, towards};
use crate::math::{Vec3, smooth, unit, v3};
use crate::props::finish::*;

/// Lays the shell strip by strip, from rib to rib.
pub fn shell(kit: &mut Kit, car: &Shape) {
    let body = car.body();
    for side in SIDES {
        for i in 0..car.ribs.len() - 1 {
            let (a, b) = (&car.ribs[i], &car.ribs[i + 1]);
            let (finish, uv) = match a.end.and(b.end) {
                Some(end) => (CAR_END.size(end.sign(), car.waist_of(end)), Uv::Xy),
                None => {
                    let [near, next] = nearest_gaps(car.plan.gaps, (a.z + b.z) / 2.);
                    (CAR_SIDE.size(near, next), Uv::Zy)
                }
            };
            let strip = grid(0..body.rows(), [i, i + 1], |level, rib| on_side(side, body.at(level, rib)));
            let normals = |level, j| on_side(side, slope(&body, level, i + j));
            kit.sheet(&strip, finish, Sheet { normals: Some(&normals), uv, ..AS_LAID });
        }
    }
}

/// The two gaps beside doors that are nearest to `z`. The shader draws them.
fn nearest_gaps(gaps: &[f64], z: f64) -> [f64; 2] {
    let mut gaps = gaps.to_vec();
    gaps.sort_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()));
    [gaps[0], gaps[1]]
}

/// Which way the left half of the body faces at a level and a rib, seen as one smooth surface with the right half.
fn slope(body: &Grid, level: usize, rib: usize) -> Vec3 {
    let (last_level, last_rib) = (body.rows() - 1, body.columns() - 1);
    // beyond the middle of the nose or the tail, the right half goes on
    let before = if rib == 0 { on_side(-1., body.at(level, 1)) } else { body.at(level, rib - 1) };
    let after = if rib == last_rib { on_side(-1., body.at(level, rib - 1)) } else { body.at(level, rib + 1) };

    // where levels meet at the edge of an arch, look further up
    let below = body.at(level.saturating_sub(1), rib);
    let mut above = (level + 1).min(last_level);
    while (body.at(above, rib) - below).length() < 1e-4 && above < last_level {
        above += 1;
    }
    let slope = (after - before).cross(body.at(above, rib) - below);
    let slope = if slope.length() < 1e-7 { Vec3::X } else { unit(slope) };

    let p = body.at(level, rib);
    let outward = v3(p.x, p.y - 0.5, p.z * 0.5);
    if slope.dot(outward) < 0. { -slope } else { slope }
}

/// The hood and the lid of the trunk, up to the feet of the windows.
pub fn lids(kit: &mut Kit, car: &Shape) {
    let lid = Lid::new(car);
    lid.lay(kit, End::Front);
    lid.lay(kit, End::Back);
    if car.detail == Detail::Coarse {
        // far away the cabin has no floor; this closes it
        let cabin = &car.plan.cabin;
        let l = car.half_length - 0.2;
        let ends = [cabin.windscreen.foot.min(l), cabin.back_window.foot.max(-l)];
        let floor = grid(ends, [0.9, -0.9], |z, u| v3(u * car.half_width_at(z), car.waist(z) - 0.02, z));
        kit.sheet(&floor, DARK, towards(Vec3::Y));
    }
}

/// What is needed to lay the lids: they run from side to side over the upper edge of the body.
struct Lid<'a> {
    car: &'a Shape,
    /// The upper edge of the left side, rib by rib.
    edge: Vec<Vec3>,
    /// Places across, 1 at the left side and -1 at the right.
    across: &'static [f64],
}

impl<'a> Lid<'a> {
    fn new(car: &'a Shape) -> Self {
        let body = car.body();
        let edge = (0..body.columns()).map(|rib| body.at(body.rows() - 1, rib)).collect();
        let across: &[f64] =
            if car.detail == Detail::Coarse { &[1., 0., -1.] } else { &[1., 0.84, 0.46, 0., -0.46, -0.84, -1.] };
        Self { car, edge, across }
    }

    fn lay(&self, kit: &mut Kit, end: End) {
        let (car, cabin) = (self.car, &self.car.plan.cabin);
        // where the window stands, and the gap in front of it
        let (foot, gap) = match end {
            End::Front => (cabin.windscreen.foot, cabin.windscreen.foot + 0.15),
            End::Back => (cabin.back_window.foot, cabin.back_window.foot - 0.06),
        };
        let ribs: Vec<_> = (0..self.edge.len()).filter(|&i| (car.ribs[i].z - foot) * end.sign() >= -0.001).collect();
        let finish = CAR_LID.size(gap, end.sign());
        let sheet = Sheet { front: Front::EachTowards(v3(0., 1., end.sign() * 0.5)), uv: Uv::Zx, ..AS_LAID };
        kit.sheet(&grid(&ribs, self.across, |&rib, &u| self.at(rib, u)), finish, sheet);

        // where the body curves in before the window ends, a ledge goes on to its foot
        let last = if end == End::Front { ribs[0] } else { ribs[ribs.len() - 1] };
        if (car.ribs[last].z - foot).abs() > 0.001 {
            let edge = |on_lid: bool, u: f64| if on_lid { self.at(last, u) } else { car.on_screen(end, u, 0., 0.) };
            let ledge = grid([true, false], self.across, |on_lid, &u| edge(on_lid, u));
            kit.sheet(&ledge, finish, sheet);
        }
    }

    /// The point at a rib, `u` across.
    fn at(&self, rib: usize, u: f64) -> Vec3 {
        let (edge, z) = (self.edge[rib], self.car.ribs[rib].z);
        v3(edge.x * u, edge.y + self.crown(z, u), edge.z + self.bow(z, u))
    }

    /// How much higher than at the sides the lid is. Close to the ends of the car it flattens out.
    fn crown(&self, z: f64, u: f64) -> f64 {
        let (foot, l) = (self.car.plan.cabin.windscreen.foot, self.car.half_length);
        let fade = smooth(0., 0.25, l - z.abs());
        let arched = 0.030 * (1. - u * u);
        if self.car.is_van() {
            return arched * fade * 0.2;
        }
        // the middle of the hood is raised a little more
        let raised = smooth(0.62, 0.46, u.abs()) * smooth(foot + 0.2, foot + 0.5, z) * smooth(l + 0.1, l - 0.3, z);
        (arched + 0.011 * raised) * fade
    }

    /// How much further ahead or back the middle is than the sides, close to a window: it follows the bow of the glass.
    fn bow(&self, z: f64, u: f64) -> f64 {
        let cabin = &self.car.plan.cabin;
        let (front, back) = (cabin.windscreen.foot, cabin.back_window.foot);
        let ahead = if z >= front - 0.01 { 0.055 * smooth(front + 0.5, front, z) } else { 0. };
        let aback = if z <= back + 0.01 { 0.035 * smooth(back - 0.4, back, z) } else { 0. };
        (ahead - aback) * (1. - u * u)
    }
}
