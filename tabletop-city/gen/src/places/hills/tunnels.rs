//! Tunnels for the expressway and the railway.

use crate::prelude::*;

/// Tunnels wherever the ground rises above the expressway or the railway, for a line w metres wide and h high:
/// a front at each end, and notes in `city.bores`. Returns the points of the line at which the fronts stand.
pub fn tunnels(city: &mut City, cx: &Ctx, way: Way, w: f64, h: f64) -> Vec<usize> {
    step!("tunnels", Vec::new());
    let line = match way {
        Way::Road => &cx.road,
        Way::Track => &cx.track,
    };
    let Some(path) = line else { return Vec::new() };
    let cover = cover(cx, path, w);
    let last = cover.len() - 1;
    let mut mouths = Vec::new();
    for (from, to) in buried(&cover) {
        let (a, b) = (from - 1, (to + 1).min(last));
        city.bores.push(Bore { way, i0: a, i1: b });
        // the line stays covered until the hill is high enough to hide it
        let hidden = |i: &usize| cover[*i] >= h + 2.4;
        let reach = to - from + 2;
        let (far, near) = ((a + reach).min(last), b.saturating_sub(reach).max(1));
        let entry = Mouth { at: a, ahead: true, from: a, to: (a..=far).find(hidden).unwrap_or(far) };
        let exit = Mouth { at: b, ahead: false, from: (near..=b).rev().find(hidden).unwrap_or(near), to: b };
        for m in [entry, exit] {
            let p = path.p[m.at];
            if hypot(p[0], p[2]) <= 3300.0 {
                m.build(city, path, w, h);
                mouths.push(m.at);
            }
        }
    }
    mouths
}

/// How far the ground rises above each point of a line, looked at across most of its width.
fn cover(cx: &Ctx, path: &Path, w: f64) -> Vec<f64> {
    let over = |(i, p): (usize, &P3)| {
        let u = heading(path, i);
        let (x, z) = (u[1] * w * 0.4, u[0] * w * 0.4);
        let sides = cx.ground(p[0] - x, p[2] + z).max(cx.ground(p[0] + x, p[2] - z));
        cx.ground(p[0], p[2]).max(sides) - p[1]
    };
    path.p.iter().enumerate().map(over).collect()
}
/// First and last point of each stretch that lies below ground, five metres deep at least somewhere.
fn buried(cover: &[f64]) -> Vec<(usize, usize)> {
    let mut list = Vec::new();
    let mut i = 1;
    while i < cover.len() {
        let n = cover[i..].iter().take_while(|v| **v > 0.0).count();
        if cover[i..i + n].iter().any(|v| *v >= 5.0) {
            list.push((i, i + n - 1));
        }
        i += n + 1;
    }
    list
}
/// Direction of a line at one of its points.
fn heading(path: &Path, i: usize) -> P2 {
    let (a, b) = (path.p[i.saturating_sub(1)], path.p[(i + 1).min(path.p.len() - 1)]);
    unit([a[0], a[2]], [b[0], b[2]])
}

/// One end of a tunnel.
struct Mouth {
    /// the point of the line at which its front stands
    at: usize,
    /// whether the line enters the hill here
    ahead: bool,
    /// the covered way behind the front, from one point of the line to another
    from: usize,
    to: usize,
}
impl Mouth {
    /// A stone front with a dark arch, and a grassed-over way behind it.
    fn build(&self, city: &mut City, path: &Path, w: f64, h: f64) {
        let stone = mat(layer::STONE, pal::STONE[1]).seed(6.0).tone(244.0);
        let light = stone.tone(252.0);
        let dark = plain([16.0, 18.0, 22.0]).tone(62.0);
        let (p, u) = (path.p[self.at], heading(path, self.at));
        let u = if self.ahead { [-u[0], -u[1]] } else { u };
        let (f, y, side) = (Axes::new([p[0], p[2]], u), p[1], w / 2.0 + 2.6);
        let grass = city.mats.grass;
        let b = city.b.at(p[0], p[2]);

        let hull = [[-side, -9.0], [side, -9.0], [side, h + 1.4], [-side, h + 1.4]];
        b.sweep_part(path, &hull, &stone, self.from, self.to);
        b.ribbon_part(path, 2.0 * side, h + 1.5, &grass, 0.0, self.from, self.to);
        b.cuboid(f.at(0.4, 0.0), u, 2.0, 2.0 * side + 3.0, y - 9.0, y + h + 2.2, &stone);
        b.cuboid(f.at(0.7, 0.0), u, 2.8, 2.0 * side + 4.4, y + h + 2.2, y + h + 3.4, &light);

        let mut arch = vec![[-w / 2.0, 0.0]];
        arch.extend((0..=12).map(|q| {
            let a = PI * (1.0 - q as f64 / 12.0);
            [cos(a) * w / 2.0, h * 0.52 + sin(a) * h * 0.48]
        }));
        arch.push([w / 2.0, 0.0]);
        let last = arch.len() - 1;
        for q in arch[1..].windows(2) {
            let [r, s, t] = [arch[0], q[0], q[1]].map(|v| f.up(1.48, v[0], y + 0.05 + v[1]));
            let n = [u[0], 0.0, u[1]];
            b.quad_n([r, s, t, t], &dark, UNIT_UV, n);
            b.quad_n([t, s, r, r], &dark, UNIT_UV, n);
        }
        for q in arch[1..last].windows(2) {
            let [r, s] = [q[0], q[1]].map(|v| f.up(1.6, v[0] * 1.04, y + v[1] * 1.03));
            b.beam2(r, s, 0.9, 1.1, &light);
        }
        b.cuboid(f.at(1.6, 0.0), u, 1.2, 1.6, y + h * 0.96, y + h + 1.8, &stone.tone(253.0));
    }
}
