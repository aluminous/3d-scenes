//! The arch dam.

use super::*;

/// How a dam sits in its gorge.
pub struct DamPlan<'a> {
    /// both ends of its crest
    pub a: P2,
    pub b: P2,
    pub top: f64,
    pub foot: f64,
    /// shore of the lake that it holds back
    pub basin: &'a [P2],
}
/// How far the middle of the crest bows towards the lake.
const BOW: f64 = 74.0;

/// The wall, seen from the middle of its crest: t runs from -1 to 1 along it, k from 0 at the crest to 1 at the foot.
struct Wall {
    f: Axes,
    /// half its length
    half: f64,
    top: f64,
    h: f64,
}
impl Wall {
    /// How far its two faces stand from the line between its ends: towards the lake, and down the valley.
    fn wet(&self, t: f64, k: f64) -> f64 {
        -(BOW + 15.0 * sin(PI * k * 0.8)) * (1.0 - t * t)
    }
    fn dry(&self, t: f64, k: f64) -> f64 {
        self.wet(t, k) + 7.0 + 22.0 * k
    }
    /// A spot o metres from that line.
    fn at(&self, t: f64, o: f64) -> P2 {
        self.f.at(t * self.half, o)
    }
    fn point(&self, t: f64, k: f64, o: f64) -> P3 {
        up(self.at(t, o), self.top - k * self.h)
    }
}
fn concrete() -> Mat {
    mat(layer::STONE, pal::CONCRETE[0]).tone(250.0)
}
fn glass(tint: Rgb, tone: f64) -> Mat {
    plain(tint).kind(kind::GLASSPANE).flag(flag::WARM).tone(tone).seed(1.0)
}

/// A thin concrete arch across a gorge, bowed towards the lake that it holds back.
pub fn arch_dam(city: &mut City, cx: &Ctx, plan: &DamPlan) {
    step!("archDam");
    let DamPlan { a, b, top, foot, basin } = *plan;
    let c = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let wall = Wall { f: Axes::new(c, unit(a, b)), half: dist2(b, a) / 2.0, top, h: top - foot };
    let to = city.b.at(c[0], c[1]);
    faces(to, &wall);
    crest(to, &wall);
    for t in [-0.36, 0.36] {
        intake(to, &wall, t);
    }
    for i in 0..5 {
        spillway(to, &mut city.rng, &wall, foot, i);
    }
    works(city, cx, &wall, foot);

    // the lake, and the top of the wall as an obstacle
    let face: Vec<P2> = (0..25).map(|i| -1.0 + i as f64 / 12.0).map(|t| wall.at(t, wall.wet(t, 0.0) + 1.0)).collect();
    city.ponds.push(Pool { p: orient([&face, basin].concat()), y: Some(top - 9.0) });
    for i in 0..24 {
        let back = |i: usize| {
            let t = -1.0 + i as f64 / 12.0;
            wall.at(t, wall.wet(t, 0.0) + 8.0)
        };
        city.top(orient(vec![face[i], face[i + 1], back(i + 1), back(i)]), top);
    }
    let v = wall.f.v;
    city.view("dam", "Arch dam", up(c, (top + foot) / 2.0 + 4.0), atan2(v[0], v[1]) + 0.42, 0.24, 640.0);
}
/// Both faces of the wall, in panels.
fn faces(b: &mut Builder, wall: &Wall) {
    const N: usize = 60;
    const ROWS: usize = 12;
    let (half, h, v) = (wall.half, wall.h, wall.f.v);
    for i in 0..N {
        let t0 = -1.0 + 2.0 * i as f64 / N as f64;
        let t1 = t0 + 2.0 / N as f64;
        let tone = 243.0 + (i * 7 % 4) as f64 * 3.0;
        for j in 0..ROWS {
            let (k0, k1) = (j as f64 / ROWS as f64, (j + 1) as f64 / ROWS as f64);
            let u = |i: usize| i as f64 * half / N as f64 / 2.0;
            let uv = [u(i), k0 * h / 4.0, u(i + 1), k1 * h / 4.0];
            let panel = |o: &dyn Fn(f64, f64) -> f64| {
                [(t0, k1), (t1, k1), (t1, k0), (t0, k0)].map(|(t, k)| wall.point(t, k, o(t, k)))
            };
            let shade = if j % 3 == 1 { 3.0 } else { 0.0 };
            let dry = panel(&|t, k| wall.dry(t, k));
            b.face_uv(&dry, [v[0], 0.12, v[1]], &concrete().tone(tone - shade), uv);
            // of the wet face only what may rise above the water
            if j < 3 {
                let wet = panel(&|t, k| wall.wet(t, k));
                b.face_uv(&wet, [-v[0], -0.12, -v[1]], &concrete(), uv);
            }
        }
    }
}
/// The roadway along the crest, carried a little outside both faces, with parapets and lamps.
fn crest(b: &mut Builder, wall: &Wall) {
    const N: usize = 60;
    let point = |i: usize| {
        let t = -1.0 + 2.0 * i as f64 / N as f64;
        up(wall.at(t, wall.wet(t, 0.0) + 3.5), wall.top + 0.4)
    };
    let line = Path::new((0..=N).map(point).collect());
    b.sweep(&line, &[[-5.2, -1.6], [5.2, -1.6], [5.2, 0.0], [-5.2, 0.0]], &concrete().tone(252.0));
    let road = mat(layer::ASPHALT, tint::ASPHALT).seed(4.0).kind(kind::STREET).tone(226.0);
    b.ribbon(&line, 7.4, 0.06, &road);
    for s in [-4.9, 4.9] {
        let side = [[s - 0.25, 0.0], [s + 0.25, 0.0], [s + 0.25, 1.3], [s - 0.25, 1.3]];
        b.sweep(&line, &side, &concrete().tone(253.0));
    }
    for d in every(14.0, line.len - 8.0, 24.0) {
        let [x, y, z] = line.at(d);
        b.beam([x, y, z], [x, y + 6.4, z], 0.26, &steel_w());
        b.cuboid([x, z], wall.f.u, 1.5, 0.6, y + 6.2, y + 6.6, &steel_w().flag(flag::HEAD));
    }
}
/// A round intake tower on the lake side, with a gangway to the crest.
fn intake(b: &mut Builder, wall: &Wall, t: f64) {
    let (top, edge) = (wall.top, wall.wet(t, 0.0));
    let c = wall.at(t, edge - 9.0);
    b.prism(&ngon(c, 6.4, 6.4, 20), top - 60.0, top + 9.0, &concrete().round(1.0));
    let cabin = [[7.4, 8.0], [7.6, 9.0], [7.6, 13.4], [8.4, 13.8], [8.0, 14.6], [0.1, 17.0]].map(|[r, y]| [r, top + y]);
    b.lathe(c, &cabin, 24, &concrete().tone(254.0));
    b.lathe(c, &[[7.66, top + 9.6], [7.66, top + 12.8]], 24, &glass([104.0, 140.0, 158.0], 216.0));
    b.cuboid(wall.at(t, edge - 2.5), wall.f.u, 5.0, 9.0, top - 0.4, top + 0.4, &concrete());
}
/// One of five gates high in the wall that throw their water clear of it.
fn spillway(b: &mut Builder, rng: &mut Rng, wall: &Wall, foot: f64, number: usize) {
    const W: f64 = 4.2;
    const N: usize = 16;
    let fall = [plain([238.0, 247.0, 252.0]).tone(255.0), plain([172.0, 218.0, 244.0]).flag(flag::BLUE).tone(246.0)];
    let (f, y) = (&wall.f, wall.top - 15.0);
    let t = (number as f64 - 2.0) * 0.075;
    let (a, o) = (t * wall.half, wall.dry(t, 15.0 / wall.h));
    b.cuboid(f.at(a, o + 0.6), f.u, W * 2.0 + 3.0, 2.6, y - 1.4, y + 7.4, &concrete().tone(252.0));
    b.cuboid(f.at(a, o + 1.7), f.u, W * 2.0, 1.0, y, y + 5.6, &plain([22.0, 30.0, 40.0]).tone(70.0));
    // how far out and how high the water is, and half its width
    let jet = |k: usize| {
        let g = k as f64 / N as f64;
        (o + 1.5 + g * 66.0, y + 2.6 - (y + 2.0 - foot) * g * g * 1.02)
    };
    let width = |k: usize| W * (0.8 + 0.7 * k as f64 / N as f64);
    let v = f.v;
    for k in 0..N {
        let ((x0, h0), (x1, h1), (g0, g1)) = (jet(k), jet(k + 1), (width(k), width(k + 1)));
        for s in 0..6 {
            let e0 = -1.0 + s as f64 / 3.0;
            let e1 = e0 + 1.0 / 3.0;
            let r = 1.3 * sin(PI * (s as f64 + 0.5) / 6.0) * (1.0 + k as f64 * 0.08);
            let paint = &fall[usize::from((s + k + number + 18) % 4 == 1)];
            let top = [
                f.up(a + e0 * g0, x0, h0 + r),
                f.up(a + e1 * g0, x0, h0 + r),
                f.up(a + e1 * g1, x1, h1 + r),
                f.up(a + e0 * g1, x1, h1 + r),
            ];
            b.face(&top, [v[0], 0.8, v[1]], paint);
            b.face(&top.map(|p| [p[0], p[1] - r * 1.4, p[2]]), [-v[0], -0.8, -v[1]], paint);
        }
    }
    for _ in 0..9 {
        let c = f.at(a + rng.range(-7.0, 7.0), jet(N).0 + rng.range(-9.0, 9.0));
        let s = rng.range(2.0, 5.4);
        let spray = [[s, foot - 1.0], [s * 0.86, foot + s * 0.7], [s * 0.5, foot + s * 1.2], [0.1, foot + s * 1.4]];
        b.lathe(c, &spray, 9, &fall[0]);
    }
}
/// Stilling basin and turbine hall at the foot.
fn works(city: &mut City, cx: &Ctx, wall: &Wall, foot: f64) {
    let (f, o) = (&wall.f, wall.dry(0.0, 1.0) + 58.0);
    let p: Vec<P2> = ngon([0.0; 2], 58.0, 40.0, 30).iter().map(|q| f.at(q[0], o + q[1])).collect();
    let (b, rim) = (&mut city.b, grow(&p, 3.0));
    b.walls(&rim, foot - 6.0, foot + 1.6, &concrete());
    b.ring(&rim, &p, foot + 1.6, &concrete().tone(253.0));
    city.ponds.push(Pool { p: orient(p), y: Some(foot + 0.7) });
    let c = f.at(-66.0, o + 14.0);
    let (r, y) = (rect_poly(c, f.v, 62.0, 20.0), cx.ground(c[0], c[1]));
    b.walls(&r, y - 8.0, y + 15.0, &mat(layer::ARCH, [234.0, 226.0, 208.0]).seed(21.0).tone(250.0));
    let gravel = mat(layer::GRAVEL, pal::ROOF[0]).tone(246.0);
    b.prism_top(&grow(&r, 0.8), y + 15.0, y + 16.0, &concrete().tone(254.0), &gravel);
    for i in 0..5 {
        let a = i as f64 - 2.0;
        let c = [c[0] + f.v[0] * a * 11.0, c[1] + f.v[1] * a * 11.0];
        b.cuboid(c, f.v, 5.0, 8.0, y + 16.0, y + 18.4, &glass([112.0, 150.0, 168.0], 220.0));
    }
    city.top(r, y + 16.0);
}
