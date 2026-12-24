//! Who goes first at a junction, its traffic lights and its zebra crossings.

use super::junctions::along;
use super::*;

/// Finds the main road of a junction, and gives it traffic lights if an avenue meets another road there.
pub fn rank(net: &mut RoadNet, junction: usize) {
    let RoadNet { edges, arms, junctions, .. } = net;
    let j = &mut junctions[junction];
    let edge = |a: usize, arms: &[Arm]| &edges[arms[a].edge];
    let main = main_road(edges, arms, &j.arms);
    let rest: Vec<usize> = j.arms.iter().copied().filter(|a| !main.contains(a)).collect();
    for &a in &j.arms {
        arms[a].g = rest.contains(&a).into();
    }
    let widest = rest.iter().fold(0.0, |w: f64, a| w.max(arms[*a].w));
    let least = main.iter().fold(f64::INFINITY, |w, a| w.min(arms[*a].w));
    j.even = j.arms.len() > 3 && rest.len() > 1 && widest >= least - 0.3;

    let avenue = |list: &[usize]| list.iter().any(|&a| edge(a, arms).av);
    let brick = j.arms.iter().any(|&a| edge(a, arms).brick);
    let crossed = j.arms.iter().all(|&a| arms[a].zebra.is_some());
    if brick || j.r >= 1950.0 || !avenue(&j.arms) || (j.arms.len() < 3 && !crossed) {
        return;
    }
    j.sig = true;
    if avenue(&rest) && avenue(&main) {
        j.ga = 19.5;
        j.gb = 19.5;
    }
    // green waves run along the avenues, to and fro on every other one
    let o = arms[main[0]].o;
    let k = if o[0].abs() > o[1].abs() { sign(o[0]) } else { sign(o[1]) };
    let row = round((j.x * o[1] - j.z * o[0]) * k / 420.0);
    let s = (j.x * o[0] + j.z * o[1]) * k / 12.5 * if row % 2.0 != 0.0 { -1.0 } else { 1.0 };
    j.off = ((s % CYCLE) + CYCLE) % CYCLE;
}
/// The widest pair of arms that face each other, or the only arm.
fn main_road(edges: &[Edge], arms: &[Arm], list: &[usize]) -> Vec<usize> {
    let (mut best, mut main) = (-1e9, vec![list[0]]);
    let quay = |a: &Arm| if edges[a.edge].quay { 2.0 } else { 0.0 };
    for (i, &p) in list.iter().enumerate() {
        for &q in &list[i + 1..] {
            let (a, b) = (&arms[p], &arms[q]);
            let v = a.w + b.w + quay(a) + quay(b) - 14.0 * along(a, b);
            if v > best + 0.01 {
                best = v;
                main = vec![p, q];
            }
        }
    }
    main
}

/// Divides the zebra crossings of a junction into cells.
pub fn zebras(net: &mut RoadNet, junction: usize) {
    let RoadNet { edges, arms, junctions, zebras, cells, .. } = net;
    let j = &junctions[junction];
    for &arm in &j.arms {
        let a = &mut arms[arm];
        let Some([z0, z1]) = a.zebra else { continue };
        let e = &edges[a.edge];
        let ([x, y, z], o) = e.at_end(a.end, (z0 + z1) / 2.0);
        let half = a.w * hypot(1.0, a.k);
        let m = round(2.0 * half / 1.6).max(4.0);
        a.z = Some(zebras.len());
        zebras.push(Zebra {
            x,
            y,
            z,
            d: unit([0.0, 0.0], [-o[1] + o[0] * a.k, o[0] + o[1] * a.k]),
            o,
            half,
            deep: (z1 - z0) / 2.0,
            cell: *cells,
            m: m as usize,
            size: 2.0 * half / m,
            junction,
            sig: j.sig,
            g: a.g,
            arm,
            av: e.av,
            open: false,
        });
        *cells += m as usize;
    }
}
