//! What is painted and built on the road: crossings, stop lines, arrows and green medians.

use super::*;

const ASPHALT: Mat = mat(layer::ASPHALT, tint::ASPHALT).tone(222.0);
const PAINT: Mat = ASPHALT.kind(kind::CROSS);
const KERB: Mat = mat(layer::STONE, [204.0, 200.0, 190.0]).tone(250.0);

/// Paints and builds what stands on the road.
pub fn road_marks(city: &mut City, net: &RoadNet) {
    step!("roadMarks");
    for j in net.junctions.iter().filter(|j| j.r <= 1700.0) {
        for &arm in &j.arms {
            let a = &net.arms[arm];
            let (q, _) = net.at(a.edge, a.end, a.t);
            let mut brush = Brush { g: city.g.at(q[0], q[2]), net, a, e: &net.edges[a.edge], j };
            brush.crossing();
            if !net.lanes_in(arm).is_empty() && (j.arms.len() > 2 || (j.arms.len() == 2 && j.sig)) {
                brush.stop_line();
                brush.arrows(net.lanes_in(arm));
            }
        }
    }
    for e in 0..net.edges.len() {
        median(city, net, e);
    }
}

/// Paints one arm of a junction.
struct Brush<'a> {
    g: &'a mut Builder,
    net: &'a RoadNet,
    a: &'a Arm,
    e: &'a Edge,
    j: &'a Junction,
}
impl Brush<'_> {
    /// A flat piece on the road. Its corners are measured from the junction outwards, and to the right of the centre line.
    /// Without stripes it is all white.
    fn flat(&mut self, corners: &[P2], dy: f64, m: &Mat, striped: bool) {
        let (net, a) = (self.net, self.a);
        let (buf, p) = (
            self.g.buf(),
            corners
                .iter()
                .map(|&[d, s]| {
                    let (q, o) = net.at(a.edge, a.end, d);
                    let y = if a.end == 1 { net.level(a.edge, self.e.len - d, -s) } else { net.level(a.edge, d, s) };
                    [q[0] - o[1] * s, y + dy, q[2] + o[0] * s]
                })
                .collect::<Vec<P3>>(),
        );
        let first = buf.n();
        for (p, &[d, s]) in p.iter().zip(corners) {
            buf.v(*p, [0.0, 1.0, 0.0], if striped { [s, d] } else { [0.0; 2] }, m);
        }
        for i in 1..p.len() - 1 {
            let ([u, v, w], k) = ([p[0], p[i], p[i + 1]], first + i as u32);
            if (v[2] - u[2]) * (w[0] - u[0]) - (v[0] - u[0]) * (w[2] - u[2]) > 0.0 {
                buf.t(first, k, k + 1);
            } else {
                buf.t(first, k + 1, k);
            }
        }
    }
    /// A zebra crossing; one that was not planned with the street hides what is painted below it.
    fn crossing(&mut self) {
        let Arm { w, k, ds, zebra: Some([z0, z1]), fresh, plain: false, .. } = *self.a else { return };
        if fresh {
            let (d0, d1, s) = (z0 - 0.7, ds + 0.3, w - 0.05);
            self.flat(&[[d0, -w + 0.05], [d0, s], [d1, s], [d1, -w + 0.05]], 0.018, &ASPHALT.kind(kind::GROUND), true);
        }
        let h = w - 0.75;
        self.flat(&[[z0 - k * h, -h], [z0 + k * h, h], [z1 + k * h, h], [z1 - k * h, -h]], 0.04, &PAINT, true);
    }
    /// A solid line where vehicles stop at traffic lights, a broken one where they give way. Traffic towards the junction
    /// keeps to the other side of the centre line.
    fn stop_line(&mut self) {
        let (a, e, j, w) = (self.a, self.e, self.j, self.a.w);
        let give = !j.sig && (a.g > 0 || j.even);
        if !(j.sig || give) || e.brick || j.r >= 1500.0 {
            return;
        }
        let (s0, s1) = if e.one != 0 {
            (-w + 0.5, w - 0.5)
        } else {
            (-w + 0.6, if e.av && w > 12.0 && !e.deck { -1.25 } else { -0.3 })
        };
        let (d0, d1) = (a.ds - 0.72, a.ds - if give { 0.36 } else { 0.22 });
        self.flat(
            &[[d0 + a.k * s0, s0], [d0 + a.k * s1, s1], [d1 + a.k * s1, s1], [d1 + a.k * s0, s0]],
            0.035,
            &PAINT,
            give,
        );
    }
    /// Arrows on the lanes of an avenue, before traffic lights.
    fn arrows(&mut self, lanes: &[i32]) {
        let (net, a, e) = (self.net, self.a, self.e);
        let offsets = lanes_for(e.one != 0, e.av, e.w);
        if !e.av || !self.j.sig || self.j.r > 1350.0 || offsets.len() < 2 || e.len < 48.0 {
            return;
        }
        for (&t, off) in lanes.iter().zip(offsets) {
            let (o, n) = (net.out0[t as usize] as usize, net.out_n[t as usize] as usize);
            let leads = |turn: i32| net.outs[o..o + n].iter().any(|&t| net.turn[t as usize] == turn);
            // corners as the driver sees them: ahead, and to the right
            let mut shape = |p: &[P2]| {
                let corners: Vec<P2> = p.iter().map(|[u, v]| [a.ds + 7.5 - u, -off - v]).collect();
                self.flat(&corners, 0.034, &PAINT, false);
            };
            let tip = if leads(0) { 1.1 } else { 0.5 };
            shape(&[[-2.6, -0.09], [-2.6, 0.09], [tip, 0.09], [tip, -0.09]]);
            if leads(0) {
                shape(&[[1.0, -0.42], [2.5, 0.0], [1.0, 0.42]]);
            }
            for side in [-1, 1].into_iter().filter(|s| leads(*s)) {
                let v = side as f64;
                shape(&[[-0.5, 0.0], [-0.1, 0.0], [0.75, v * 0.62], [0.5, v * 0.78]]);
                shape(&[[0.18, v * 0.92], [1.22, v * 0.5], [1.15, v * 1.32]]);
            }
        }
    }
}

/// A kerb with grass in it along the middle of an avenue, with rounded noses in the middle of the town.
fn median(city: &mut City, net: &RoadNet, edge: usize) {
    const HIGH: f64 = 0.2;
    let Some([s0, s1]) = net.median(edge) else { return };
    let e = &net.edges[edge];
    let inside = e.p.iter().zip(&e.c).filter(|(_, c)| **c > s0 + 0.3 && **c < s1 - 0.3).map(|(p, _)| *p);
    let path = Path::new([e.spot(s0)].into_iter().chain(inside).chain([e.spot(s1)]).collect());
    let g = city.g.at(e.mid[0], e.mid[2]);
    g.sweep(&path, &[[-1.0, -0.05], [1.0, -0.05], [1.0, HIGH], [-1.0, HIGH]], &KERB);
    g.ribbon(&path, 1.6, HIGH + 0.03, &city.mats.grass);
    if radius(e.mid[0], e.mid[2]) >= 1500.0 {
        return;
    }
    for (s, k) in [(s0, -1.0), (s1, 1.0)] {
        let (p, t) = (e.spot(s), e.heading(s));
        let nose = [[0.0, -1.0], [0.75, -0.72], [1.0, 0.0], [0.75, 0.72], [0.0, 1.0]]
            .map(|[u, v]: P2| [p[0] + t[0] * u * k - t[1] * v, p[2] + t[1] * u * k + t[0] * v]);
        g.prism(&orient(nose.to_vec()), p[1] - 0.05, p[1] + HIGH, &KERB);
    }
}
