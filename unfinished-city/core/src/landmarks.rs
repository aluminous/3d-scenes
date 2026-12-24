//! The places you would fly across the city to see.
use crate::{builder::*, city::*, math::*, plan::*};
use Skin::*;

impl Site {
    pub fn landmarks(&mut self) {
        let all: [fn(&mut Site); 10] = [
            Self::spar,
            Self::gate,
            Self::ramp,
            Self::terminus,
            Self::helix,
            Self::falls,
            Self::hanging,
            Self::giants,
            Self::outlines,
            Self::unfinished,
        ];
        for (i, build) in all.into_iter().enumerate() {
            self.part(40 + i as u32);
            build(self);
        }
    }

    /// The Gate: a ring you fly through.
    fn gate(&mut self) {
        let z = 1480.0;
        let ro = gw(z) * 1.1;
        let ri = ro - 30.0;
        let f = &Frame::new([gx(z), 306.0, z], dgx(z).atan2(1.0));
        self.b.at(gx(z), z);
        // a point at this angle (0 is the top), so far from the middle and from the plane of the ring
        let on = |a: f64, r: f64, z: f64| f.at(a.sin() * r, a.cos() * r, z);
        let sweep = |sec: &[P2], [a0, a1]: P2, m: usize| -> Vec<V3> {
            (0..=m).flat_map(|i| sec.iter().map(move |s| on(lerp(a0, a1, i as f64 / m as f64), s[0], s[1]))).collect()
        };
        let inner = [[ri - 0.0, 11.0], [ri + 7.0, 17.0], [ro - 7.0, 17.0], [ro, 11.0]];
        let mut sec = vec![[ri, -11.0]];
        sec.extend(inner);
        sec.extend([[ro, -11.0], [ro - 7.0, -17.0], [ri + 7.0, -17.0], [ri, -11.0]]);
        let lines = |k: usize| if k < 8 { ink(if k < 2 { 0.95 } else { 0.8 }, 200.0) } else { None };
        let types = &[Under, Plain, Panels, Hull, Hull, Hull, Panels, Plain];
        let look = Look { closed_i: true, size: 260.0, types, tone: 124.0, line_k: Some(&lines), ..USUAL };
        self.b.grid(&sweep(&sec, [0.0, TAU], 96), 97, 9, look);
        for i in 0..24 {
            // clamps round the rim, every third one a machine
            let (a, machine) = ((i as f64 + 0.5) / 24.0 * TAU, i % 3 == 0);
            let (w, e) = if machine { (0.055, 5.0) } else { (0.03, 2.0) };
            if a.sin().abs() * ro > gw(z) * 1.02 && !machine {
                continue;
            }
            let half = [[ri - e * 0.6, 13.0 + e], [ri + 6.0, 19.0 + e], [ro - 6.0, 19.0 + e], [ro + e, 13.0 + e]];
            let mut sec = vec![[half[0][0], -half[0][1]]];
            sec.extend(half);
            sec.extend(half.iter().rev().map(|p| [p[0], -p[1]]));
            let edges = |k: usize| if k < 8 { ink(0.6, 26.0) } else { None };
            let ends = |q: usize| if q != 1 { Some((0.75, 50.0, line::CORNER)) } else { None };
            let (skin, tone) = if machine { (Louvre, 146.0) } else { (White, 126.0) };
            let look = Look { size: 40.0, skin, tone, line_k: Some(&edges), line_i: Some(&ends), ..USUAL };
            self.b.grid(&sweep(&sec, [a - w, a + w], 2), 3, 9, look);
            for s in [-1.0, 1.0] {
                let p: Vec<V3> = sec.iter().map(|p| on(a + s * w, p[0], p[1])).collect();
                self.b.open(&Look { skin: Panels, tone: 134.0, ..USUAL }, 30.0);
                let n = norm(cross(sub(p[1], p[0]), sub(p[3], p[0])));
                let st: Vec<u32> = p.iter().zip(&sec).map(|(p, o)| self.b.vx(*p, o[0], o[1], n)).collect();
                for q in 1..7 {
                    self.b.tri(st[0], st[q], st[q + 1]);
                }
                self.b.shut();
            }
        }
        for i in 0..180 {
            if i % 8 > 0 {
                let (a, r) = (i as f64 / 180.0 * TAU, ri + 15.0);
                for q in [-17.4, 17.4] {
                    self.b.line(on(a, r, q), on(a, r + 3.0, q), 0.75, 7.0, line::POLY);
                }
            }
        }
        // the threshold: a square slung across the lower inside of the ring
        let y = -ri * 0.8;
        let hx = (ri * ri - y * y).sqrt() + 6.0;
        let look = Look { skin: White, cap: Some(Paving), base: Some(Under), tone: 124.0, lw: 0.9, ls: 160.0, ..USUAL };
        self.b.block(f, [-hx, hx], [y - 3.4, y], [-21.0, 21.0], look);
        for s in [-1.0, 1.0] {
            let e = [f.at(-hx + 9.0, y, s * 20.4), f.at(hx - 9.0, y, s * 20.4)];
            self.b.rail(&e, 1.3, 2.3, 0.55);
            self.line_up(&e, 1.0, s * -1.2);
            self.line_up(&e, 0.7, s * -3.4);
        }
        self.scatter(f, [-hx + 14.0, hx - 14.0], [-17.0, 17.0], y, 70);
        for i in -3..=3 {
            let size = self.r.range(8.0, 12.0);
            self.tree(f.at(i as f64 * hx * 0.24, y, 0.0), size);
        }
        for _ in 0..12 {
            let p = f.at(self.r.range(-hx, hx) * 0.8, y - 3.0, self.r.range(-18.0, 18.0));
            self.dangle(p, self.r.range(5.0, 40.0));
        }
        for _ in 0..3 {
            let x = self.r.range(-0.6, 0.6) * hx;
            self.plant(f, x, y - 3.0, 0.0, self.r.range(9.0, 14.0));
        }
    }

    /// The Approach: a long ramp down to the Gate, and the people already on it.
    fn ramp(&mut self) {
        let (z0, z1, hw) = (1128.0, 1462.0, 9.5);
        let ri = gw(1480.0) * 1.1 - 30.0;
        let a = [gx(z0) + 0.7 * gw(z0), 262.0, z0];
        let c = [gx(z1) + 0.12 * gw(z1), 306.0 - ri * 0.8, z1];
        self.b.at(gx(1300.0), 1300.0);
        let d = |s: f64| 4.4 + 3.0 * (PI * s).sin();
        let deck = Deck::new(a, c).bow(|s| 24.0 * (PI * 2.0 * s).sin() * (1.0 - s * 0.4)).arc(|s| 9.0 * (PI * s).sin());
        let deck = self.sweep(deck, 60, &road(hw, &d, 0.5), paved(160.0));
        self.furnish(&deck, hw, Life { crowd: 0.8, depth: &d, junk: 0.5, ..LIVELY });
        self.seal(&deck, 0.0, hw, d(0.0));
        for i in 1..7 {
            let s = i as f64 / 7.0;
            let (p, q) = (deck.at(s, 0.0, -d(s)), deck.across(s));
            let f = Frame::new([p[0], 0.0, p[2]], q[0].atan2(q[2]));
            let y = [ground(p[0], p[2]) - 8.0, p[1] - 12.0];
            self.b.block(&f, [-2.6, 2.6], y, [-4.4, 4.4], Look { skin: Ribs, tone: 124.0, lw: 0.75, ls: 90.0, ..USUAL });
            let foot = |x: f64| [[-x, -4.4], [x, -4.4], [x, 4.4], [-x, 4.4]];
            let look = Look { top: Some(&foot(7.0)), lw: 0.65, cap: None, ..USUAL };
            self.b.prism(&f, &foot(2.6), p[1] - 12.0, p[1] + 1.0, look);
        }
        for _ in 0..110 {
            let s = 0.12 + 0.86 * self.r.next().powf(0.8);
            let (dir, room) = deck.stroll(s);
            for _ in 0..self.r.int(1, 4) {
                let p = deck.at(s, self.r.range(-0.8, 0.8) * hw, 0.0);
                let p = [p[0] + self.r.range(-1.0, 1.0), p[1], p[2] + self.r.range(-1.0, 1.0)];
                self.someone_in(p, dir, 0.7, room);
            }
        }
        // pylons with long banners, marching down the wall side
        for i in 0..9 {
            let s = 0.085 + i as f64 * 0.104;
            let q = deck.across(s);
            // the frame looks back up the ramp; the banner reaches out over it
            let f = Frame::new(deck.at(s, hw + 2.1, 0.0), q[2].atan2(-q[0]) + PI);
            let (h, w) = (41.0, 5.2);
            let look = Look { tone: 126.0, lw: 0.7, ls: 60.0, ..USUAL };
            self.b.block(&f, [-1.9, 1.9], [-9.0, 2.2], [-1.9, 1.9], look);
            let foot = |x: f64| [[-x, -x], [x, -x], [x, x], [-x, x]];
            let look = Look { top: Some(&foot(0.8)), skin: White, lw: 0.8, ls: 120.0, ..USUAL };
            self.b.prism(&f, &foot(1.25), 2.2, h, look);
            let out = if dot([f.c, 0.0, -f.s], q) > 0.0 { -1.0 } else { 1.0 };
            let look = Look { tone: 134.0, lw: 0.65, ls: 40.0, ..USUAL };
            self.b.beam(f.at(out * -1.6, h - 2.0, 0.0), f.at(out * (w + 2.6), h - 2.0, 0.0), 0.7, 0.8, look);
            let look = Look { tone: 140.0, lw: 0.5, ..USUAL };
            self.b.beam(f.at(0.0, h - 9.0, 0.0), f.at(out * (w * 0.8), h - 2.4, 0.0), 0.4, 0.4, look);
            let (m, n, mut pts) = (9, 8, vec![]);
            for j in 0..=m {
                for k in 0..=n {
                    let (t, u) = (j as f64 / m as f64, k as f64 / n as f64);
                    let y = lerp(11.0 + (1.0 - (2.0 * u - 1.0).abs()) * 3.4, h - 2.5, t);
                    let sway = (u * 7.0 + i as f64 * 1.7).sin() * 0.34 * (1.0 - t * 0.6);
                    let z = sway + (t * 5.0 + i as f64).sin() * 0.5 * (1.0 - t);
                    pts.push(f.at(out * (1.7 + w * u), y, z));
                }
            }
            let long = |k: usize| if k == 0 || k == n { ink(0.8, 60.0) } else { None };
            let short = |j: usize| if j == 0 || j == m { ink(0.8, 40.0) } else { None };
            let look = Look {
                skin: Cloth,
                seed: Some(60 + i % 3),
                size: 60.0,
                smooth_k: Some(ALL),
                swap: true,
                line_k: Some(&long),
                line_i: Some(&short),
                ..USUAL
            };
            self.b.grid(&pts, m + 1, n + 1, look);
            self.lamp(deck.at(s, hw - 1.3, 0.0), 4.0);
        }
        // leave the near end clear for whoever is looking, apart from five who have stopped to look
        let e = deck.at(0.03, 0.0, 0.0);
        let (sx, sz) = (self.b.sx, self.b.sz);
        let plot = &mut self.b.plots[self.b.k];
        plot.people.retain(|q| hypot([q.p[0] - sx - e[0], q.p[2] - sz - e[2]]) > 9.5 || (q.p[1] - e[1]).abs() > 4.0);
        for (s, a, kind) in [(0.0535, 4.3, 9), (0.0560, 2.9, 8), (0.0690, -1.7, 10), (0.0715, -2.8, 11), (0.0725, -3.9, 8)] {
            self.b.person(deck.at(s, a, 0.0), kind, 0.0, 0.0, ROOMY);
        }
        self.approach = deck;
    }

    /// The Falls: a two-tier aqueduct that has sprung a river.
    fn falls(&mut self) {
        let (z, y, hw, h) = (2830.0, 566.0, 13.0, 50.0);
        self.b.at(gx(z), z);
        let [a, b] = self.ends(z, y, 0.0);
        let deck = self.sweep(Deck::new(a, b), 20, &road(hw, &|_| 5.0, 0.8), paved(120.0));
        self.furnish(&deck, hw, Life { crowd: 0.7, green: 0.5, depth: &|_| 5.0, junk: 0.2, ..LIVELY });
        let below = Deck::new([a[0], y - h, a[2]], [b[0], y - h, b[2]]);
        let below = self.sweep(below, 20, &road(hw * 0.86, &|_| 4.0, 0.8), paved(120.0));
        self.furnish(&below, hw * 0.86, Life { crowd: 0.6, lamps: false, junk: 0.8, ..LIVELY });
        // the arcade between the tiers
        let n = round(deck.len / 27.0);
        for i in 0..n as i32 {
            for s in [-1.0, 1.0] {
                let (m, mut front, mut soffit) = (12, vec![], vec![]);
                let (s0, w, pier) = (i as f64 / n, 1.0 / n, 0.14);
                for q in 0..=m {
                    let t = q as f64 / m as f64;
                    let (x, arc) = (lerp(pier, 1.0 - pier, t), (PI * t).sin().powf(0.62) * (h - 17.0));
                    let on = |a: f64, y: f64| deck.at(s0 + x * w, s * hw * a, y);
                    front.extend([on(0.82, -4.8), on(0.82, -h + 0.1 + (h - 16.0 - (h - 17.0)) + arc)]);
                    soffit.extend([on(0.82, -h + 1.1 + arc), on(0.5, -h + 1.1 + arc)]);
                }
                let edge = |k: usize| if k > 0 { ink(0.8, 40.0) } else { None };
                let look = Look { skin: Shards, tone: 118.0, smooth_i: false, size: 40.0, line_k: Some(&edge), ..USUAL };
                self.b.grid(&front, m + 1, 2, look);
                let edge = |k: usize| if k > 0 { ink(0.5, 16.0) } else { None };
                self.b.grid(&soffit, m + 1, 2, Look { tone: 136.0, size: 30.0, line_k: Some(&edge), ..USUAL });
                for e in [0.0, 1.0 - pier] {
                    let on = |e: f64| deck.at(s0 + e * w, s * hw * 0.66, 0.0);
                    let (mid, q) = (mix(on(e), on(e + pier), 0.5), deck.across(s0));
                    let g = Frame::new([mid[0], y, mid[2]], q[0].atan2(q[2]));
                    let x = pier * w * deck.len / 2.0;
                    let look = Look { skin: Shards, tone: 118.0, ls: 40.0, ..USUAL };
                    self.b.block(&g, [-x, x], [-h, -4.6], [-hw * 0.17, hw * 0.17], look);
                }
            }
        }
        // water: many strands side by side, some thrown further than others, and threads that find the arches below
        let m = 0.31 * deck.len;
        let wide =
            [[-34.0, 15.0, 0.8, 1.3], [-22.0, 20.0, 2.6, 4.1], [-5.0, 25.0, 0.4, 2.2], [13.0, 19.0, 3.0, 5.6], [27.0, 14.0, 0.9, 0.4]];
        for [c, w, out, ph] in wide.into_iter().chain([[38.5, 5.0, 0.2, 3.3], [-46.0, 4.0, 0.2, 2.9]]) {
            self.strand(&deck, y, Strand { c: m + c, w, out: hw + 0.5 + out, ph, top: y, long: 1.0, tone: 104.0 });
        }
        for [c, w, ph, long] in [[62.0, 6.0, 1.1, 1.0], [89.0, 3.4, 2.4, 0.62], [97.0, 1.8, 3.9, 0.45], [116.0, 4.6, 5.2, 0.8]] {
            self.strand(&deck, y, Strand { c: m + c, w, out: hw + 0.5 - 1.6, ph, top: y - h + 3.4, long, tone: 108.0 });
        }
        let (p, q) = (deck.at(0.31, -(hw + 16.0), 0.0), deck.across(0.31));
        for ([dx, dy, dz], r, a) in [
            ([0.0, 8.0, 0.0], 50.0, 1.0),
            ([-34.0, 16.0, 12.0], 40.0, 0.85),
            ([36.0, 14.0, 14.0], 42.0, 0.85),
            ([0.0, 30.0, 30.0], 46.0, 0.6),
            ([-6.0, 72.0, 6.0], 48.0, 0.42),
            ([8.0, 130.0, 4.0], 46.0, 0.22),
        ] {
            let p = [p[0] - q[2] * dx - q[0] * dz, dy, p[2] + q[0] * dx - q[2] * dz];
            self.vents.push(Vent { p, r, a, ph: 0.0, still: true });
        }
    }
    /// A strand of falling water with its spray.
    fn strand(&mut self, deck: &Deck, y: f64, s: Strand) {
        let Strand { c, w, out, ph, top, long, tone } = s;
        const ROWS: usize = 30;
        let cols = round(w / 3.4).max(2.0) as usize;
        let (mut pts, drop) = (vec![], (top + 4.0) * long);
        for i in 0..=cols {
            for k in 0..=ROWS {
                let (t, e) = (k as f64 / ROWS as f64, i as f64 / cols as f64 - 0.5);
                let wide = w * (1.0 - 0.24 * smooth(0.0, 0.1, t) + 0.5 * t * long + 0.07 * (t * 23.0 + ph).sin());
                let wide = wide * if long < 1.0 { 1.0 - 0.8 * smooth(0.55, 1.0, t) } else { 1.0 };
                let along = c + e * wide + ((t * 7.0 + ph).sin() - ph.sin()) * 1.7 * t;
                let thrown = out + 13.0 * (1.0 - (-t * long * 8.0).exp());
                let thrown = thrown + (e * PI).cos() * w * 0.05 + (i as f64 * 1.9 + ph).sin() * 1.1 * t;
                pts.push(deck.at(along / deck.len, -thrown, top - y + 0.7 - t.powf(1.3) * drop));
            }
        }
        let seed = Some(round(ph * 10.0) as u8);
        let look = Look { skin: Fall, tone, smooth_k: Some(ALL), size: 200.0, cast: false, seed, ..USUAL };
        self.b.grid(&pts, cols + 1, ROWS + 1, look);
        let at = |i: usize, k: usize| pts[i * (ROWS + 1) + k];
        for i in [0, cols] {
            for k in 1..ROWS {
                if self.r.chance(0.62) {
                    self.b.line(at(i, k), at(i, k + 1), self.r.range(0.35, 0.8), 60.0, line::POLY);
                }
            }
        }
        for _ in 0..(w * 1.6 * long).ceil() as i32 {
            let r = &self.r;
            let left = r.chance(0.5);
            let t = r.next().powf(0.7);
            let a = at(if left { 0 } else { cols }, ((t * ROWS as f64) as usize).min(ROWS - 1));
            let o = if left { -1.0 } else { 1.0 } * (0.6 + 6.0 * r.next() * t);
            let (q, h) = (deck.across(0.3), r.range(2.0, 9.0) * (0.6 + t));
            let (x, z) = (a[0] - q[2] * o, a[2] + q[0] * o);
            self.b.line([x, a[1], z], [x, a[1] - h, z], r.range(0.3, 0.55), 12.0, line::PLAIN);
        }
    }

    /// The Hanging Quarter: houses that were built downwards.
    fn hanging(&mut self) {
        let (z, y, hw, h) = (3180.0, 640.0, 25.0, 34.0);
        self.b.at(gx(z), z);
        let [a, b] = self.ends(z, y, 24.0);
        let d = |s: f64| h + 40.0 * (2.0 * s - 1.0).abs().powi(3);
        let lines = |k: usize| match k {
            2 | 11 => ink(0.95, 260.0),
            3 | 10 => ink(0.75, 100.0),
            5 | 8 => ink(0.75, 120.0),
            6 | 7 => ink(0.65, 80.0),
            _ => None,
        };
        let sec = |s: f64| inhabited(hw, h - 7.0, d(s), [1.6, -3.4, -4.0], 0.72);
        let look = Look { types: &INHABITED, size: 200.0, line_k: Some(&lines), ..USUAL };
        let deck = self.sweep(Deck::new(a, b), 28, &sec, look);
        self.furnish(&deck, hw, Life { crowd: 0.6, green: 1.0, depth: &d, junk: 0.2, ..LIVELY });
        for _ in 0..9 {
            let r = &self.r;
            let s = r.range(0.1, 0.9);
            let f = deck.frame(s, r.range(-0.45, 0.45) * hw, 0.0);
            let w = r.range(9.0, 22.0) / 2.0;
            let y = [0.0, r.range(8.0, 40.0)];
            let look = Look { skin: r.pick(&[Windows, Floors, Glass]), lw: 0.65, ..USUAL };
            self.b.block(&f, [-w, w], y, [-6.0, 6.0], look);
        }
        for _ in 0..9 {
            let p = deck.at(self.r.range(0.05, 0.95), self.r.range(-0.7, 0.7) * hw, 0.0);
            self.tree(p, self.r.range(7.0, 13.0));
        }
        const SPOTS: [V3; 6] =
            [[0.16, 150.0, 15.0], [0.29, 222.0, 21.0], [0.43, 168.0, 17.0], [0.565, 248.0, 23.0], [0.7, 178.0, 18.0], [0.83, 206.0, 20.0]];
        for (i, [s, len, w]) in SPOTS.into_iter().enumerate() {
            let side = if i % 2 > 0 { 1.0 } else { -1.0 };
            self.stalactite(&deck, s, len, w, i, [side * 5.0, -h + 1.0]);
            if i > 0 {
                // a walkway from the one before
                let y = -h - i as f64 * 9.0;
                let from = deck.at(SPOTS[i - 1][0], -side * 5.0, y - 70.0);
                let to = deck.at(s, side * 5.0, y - 66.0);
                let walk = self.sweep(Deck::new(from, to), 6, &road(2.6, &|_| 1.7, 0.7), paved(26.0));
                self.furnish(&walk, 2.6, Life { crowd: 0.7, lamps: false, junk: 0.0, ..LIVELY });
            }
        }
    }
    /// A tower that hangs from a deck, in stages that get smaller, each with a gallery.
    fn stalactite(&mut self, deck: &Deck, s: f64, len: f64, w: f64, i: usize, [across, up]: P2) {
        let (f, stage) = (deck.frame(s, across, up), (i % 3) as f64);
        let f = &Frame::new(f.o, f.yaw + stage * 0.2);
        let (is_round, n) = (i % 3 == 1, 5 + i % 3);
        let (mut y, mut q) = (0.0, w);
        for k in 0..n {
            let t = len * (0.3 - 0.035 * k as f64) * self.r.range(0.7, 1.1);
            let next = q * self.r.range(0.7, 0.86);
            if is_round {
                let look = Look { skin: self.r.pick(&[Windows, Ribs, Floors]), lw: 0.7, ls: 60.0, ..USUAL };
                self.b.lathe(f, &[[q, y], [q * 0.97, y - t + 6.0], [next, y - t]], [0.0, TAU], 22, look);
            } else {
                let (skin, side) = (self.r.pick(&[Windows, Panels, Floors, Windows]), Some(self.r.pick(&[Windows, Panels])));
                let look = Look { skin, side, base: Some(Under), tone: 126.0, lw: 0.75, ls: 90.0, ..USUAL };
                self.b.block(f, [-q, q], [y - t, y], [-q * 0.9, q * 0.9], look);
                if self.r.chance(0.6) {
                    let look = Look { skin: Panels, tone: 132.0, ..USUAL };
                    self.b.block(f, [q, q + 5.0], [y - t * 0.8, y - t * 0.3], [-q * 0.5, q * 0.4], look);
                }
            }
            let (o, deep) = (q + self.r.range(3.5, 7.0), if is_round { 1.0 } else { 0.92 });
            let yb = y - t + self.r.range(4.0, 12.0);
            let outline: [P2; 21] = std::array::from_fn(|j| {
                let a = j as f64 / 20.0 * TAU;
                let (c, s) = (a.cos(), a.sin());
                let g = if is_round { 1.0 } else { (1.0 / c.abs().max(s.abs())).min(1.414) };
                [c * o * g, s * o * g * deep]
            });
            let ring = [[0.6, 0.0], [1.0, 0.0], [1.0, 1.2], [1.03, 1.2], [1.03, -1.4], [0.7, -4.5]];
            let pts: Vec<V3> = outline.iter().flat_map(|p| ring.map(|r| f.at(p[0] * r[0], yb + r[1], p[1] * r[0]))).collect();
            let lines = |k: usize| match k {
                3 => ink(0.8, 44.0),
                4 => ink(0.6, 20.0),
                _ => None,
            };
            let types = &[Paving, White, White, White, Hull];
            let look = Look { closed_i: true, smooth_i: is_round, types, tone: 124.0, size: 26.0, line_k: Some(&lines), ..USUAL };
            self.b.grid(&pts, 21, 6, look);
            let e = outline.map(|p| f.at(p[0] * 0.97, yb, p[1] * 0.97));
            self.rail(&e);
            self.line_up(&e, 0.7, 1.0);
            y -= t;
            if k < n - 1 {
                q = next;
            }
        }
        let tip = [[q, y], [q * 0.6, y - 9.0], [q * 0.2, y - 14.0], [0.5, y - 15.0]];
        self.b.lathe(f, &tip, [0.0, TAU], 14, Look { skin: Hull, tone: 134.0, ..USUAL });
        let tip = f.at(0.0, y - 15.0, 0.0);
        self.b.line(tip, [tip[0], tip[1] - self.r.range(16.0, 44.0), tip[2]], 0.75, 30.0, line::POLY);
        for _ in 0..4 {
            let p = f.at(self.r.range(-1.0, 1.0) * w, -len * 0.5, self.r.range(-1.0, 1.0) * w);
            self.dangle(p, self.r.range(20.0, 70.0));
        }
    }

    /// The Terminus: a glazed vault over the slow line.
    fn terminus(&mut self) {
        const N: usize = 20;
        let (z0, z1) = (1960.0, 2160.0);
        let (rx, ry) = (self.rails[0].x, self.rails[0].y);
        self.b.at(rx(2060.0), 2060.0);
        // along the line, across it and above the rails
        let at = |z: f64, a: f64, y: f64| {
            let g = (rx(z + 1.0) - rx(z - 1.0)) / 2.0;
            let q = hypot([1.0, g]);
            [rx(z) + a / q, ry(z) + y, z - a * g / q]
        };
        let zs = |i: usize| lerp(z0, z1, i as f64 / N as f64);
        for s in [-1.0, 1.0] {
            let sec = [[8.7, 1.5], [24.0, 1.5], [24.0, 2.6], [24.8, 2.6], [24.8, -1.2], [17.0, -7.5], [8.7, -4.2], [8.7, 1.5]];
            let pts: Vec<V3> = (0..=N).flat_map(|i| sec.map(|p| at(zs(i), s * p[0], p[1]))).collect();
            let long = |k: usize| ink(if k == 3 || k == 4 { 0.85 } else { 0.6 }, if k == 2 || k == 1 { 4.0 } else { 60.0 });
            let ends = |i: usize| if i == 0 || i == N { Some((0.8, 30.0, line::CORNER)) } else { None };
            let types = &[Paving, White, White, White, Hull, Hull, White];
            let look = Look { types, tone: 124.0, size: 100.0, line_k: Some(&long), line_i: Some(&ends), ..USUAL };
            self.b.grid(&pts, N + 1, 8, look);
            let along = |a: f64, y: f64| (0..=N).map(|i| at(zs(i), s * a, y)).collect::<Vec<_>>();
            let (e, g) = (along(23.6, 1.5), along(10.0, 1.5));
            let top: Vec<V3> = e.iter().map(|p| [p[0], p[1] + 0.9, p[2]]).collect();
            self.b.rail(&top, 0.7, 2.4, 0.55);
            self.line_up(&e, 0.6, s * 1.2);
            self.line_up(&g, 1.25, -s * 0.8);
            self.line_up(&g, 0.9, -s * 2.4);
            for _ in 0..190 {
                let z = self.r.range(z0 + 4.0, z1 - 4.0);
                let p = at(z, s * self.r.range(10.5, 22.0), 1.5);
                let dir = if self.r.chance(0.5) { 0.0 } else { PI } + (rx(z + 1.0) - rx(z - 1.0)).atan2(2.0);
                self.someone_in(p, dir, 0.55, Room { reach: (z - z0).min(z1 - z), ..ROOMY });
            }
            for i in (1..N).step_by(3) {
                let f = Frame::new(at(zs(i), s * 16.0, 1.5), 0.0);
                self.b.block(&f, [-2.4, 2.4], [0.0, 3.2], [-4.0, 4.0], Look { skin: Glass, cap: Some(White), ..USUAL });
                self.lamp(at(zs(i) + 9.0, s * 13.0, 1.5), 5.5);
            }
            for i in (0..=N).step_by(5) {
                let p = at(zs(i), s * 14.0, -6.0);
                let foot = [p[0], ground(p[0], p[2]) - 6.0, p[2]];
                self.b.beam(foot, p, 4.0, 5.0, Look { tone: 126.0, lw: 0.7, ..USUAL });
            }
        }
        let arc = |a: f64| [a.cos() * 24.4, 1.5 + 23.0 * a.sin().max(0.0).powf(0.86)];
        const M: usize = 18;
        let mut glass = vec![];
        for i in 0..=N {
            for k in 0..=M {
                let p = arc(lerp(0.36, PI - 0.36, k as f64 / M as f64));
                glass.push(at(zs(i), p[0], p[1]));
            }
        }
        let bars = |k: usize| if k.is_multiple_of(6) { ink(0.55, 24.0) } else { None };
        let look = Look { skin: Glass, tone: 108.0, size: 100.0, cast: false, edge: true, ..USUAL };
        self.b.grid(&glass, N + 1, M + 1, Look { smooth_k: Some(ALL), line_k: Some(&bars), ..look });
        for i in 0..=N * 2 {
            let (big, z, mut pts) = (i % 4 == 0, lerp(z0, z1, i as f64 / (N * 2) as f64), vec![]);
            let (high, wide) = if big { (2.0, 0.9) } else { (1.1, 0.4) };
            for k in 0..=26 {
                let p = arc(PI * k as f64 / 26.0);
                for [q, w] in [[0.0, -1.0], [0.0, 1.0], [1.0, 1.0], [1.0, -1.0], [0.0, -1.0]] {
                    let (o, l) = (high * q, hypot(p));
                    pts.push(at(z + w * wide, p[0] * (1.0 + o / l), p[1] + (p[1] - 1.5) / l * o));
                }
            }
            let (lw, ls, size) = if big { (0.75, 30.0, 34.0) } else { (0.55, 9.0, 14.0) };
            let lines = |k: usize| if k < 4 { ink(lw, ls) } else { None };
            self.b.grid(&pts, 27, 5, Look { skin: White, tone: 122.0, size, closed_k: true, line_k: Some(&lines), ..USUAL });
        }
        // a clock at either end
        for (z, yaw) in [(z0 - 1.4, PI), (z1 + 1.4, 0.0)] {
            let f = Frame::new(at(z, 0.0, 19.4), yaw);
            let mut pts = vec![];
            for i in 0..=26 {
                let a = i as f64 / 26.0 * TAU;
                pts.extend([0.02, 3.0, 3.3].map(|q| f.at(a.cos() * q, a.sin() * q, 0.6)));
            }
            // (two chances nobody needs: without them everybody built after this would look different from the first version)
            self.b.r.next();
            self.b.r.next();
            let lines = |k: usize| if k > 0 { ink(0.85, 14.0) } else { None };
            self.b.grid(&pts, 27, 3, Look { skin: White, size: 9.0, line_k: Some(&lines), ..USUAL });
            for hand in [[0.9, 1.9], [-2.2, 0.8]] {
                self.b.line(f.at(0.0, 0.0, 0.7), f.at(hand[0], hand[1], 0.7), 0.95, 6.0, line::POLY);
            }
        }
    }

    /// The Spar: a street in the air, moored to the first island.
    fn spar(&mut self) {
        const N: usize = 44;
        let [z1, k1] = ISLANDS[0];
        let a = [gx(120.0) - gw(120.0) * 1.02, 604.0, 120.0];
        let c = [gx(z1) + k1 * gw(z1) - 8.0, 704.0, z1 - 20.0];
        let dir = norm(sub(c, a));
        let (q, len) = (norm([dir[2], 0.0, -dir[0]]), dist(a, c));
        self.b.at(gx(500.0), 500.0);
        let width = |s: f64| 21.0 + 5.0 * (s * 9.0).sin() * smooth(0.0, 0.2, s) + if s > 0.44 && s < 0.6 { 7.0 } else { 0.0 };
        let at = |s: f64, a1: f64, y: f64| {
            let p = mix(a, c, s);
            [p[0] + q[0] * a1, p[1] + y + 34.0 * 4.0 * s * (1.0 - s) * 0.6, p[2] + q[2] * a1]
        };
        let mut pts = vec![];
        for i in 0..=N {
            let s = i as f64 / N as f64;
            let w = width(s);
            let left = [[-w, 5.0], [-w + 5.0, 12.0], [w - 5.0, 12.0], [w, 5.0], [w * 0.94, -7.0], [w * 0.52, -20.0]];
            pts.extend(left.into_iter().chain([[-w * 0.52, -20.0], [-w * 0.94, -7.0], [-w, 5.0]]).map(|p| at(s, p[0], p[1])));
        }
        let long = |k: usize| if k < 8 { ink(if k == 0 || k == 3 { 0.95 } else { 0.8 }, 300.0) } else { None };
        let round = |i: usize| if i.is_multiple_of(4) { ink(0.6, 50.0) } else { None };
        let types = &[White, Paving, White, Windows, Hull, Under, Hull, Windows];
        let look = Look { size: 420.0, types, tone: 126.0, line_k: Some(&long), line_i: Some(&round), ..USUAL };
        self.b.grid(&pts, N + 1, 9, look);
        let yaw = dir[0].atan2(dir[2]);
        for i in 0..26 {
            let s = (i as f64 + 0.5) / 26.0;
            let (w, f) = (width(s), &Frame::new(at(s, 0.0, 0.0), yaw));
            let l = len / 26.0 * self.r.range(0.4, 0.8) / 2.0;
            if i % 2 > 0 {
                let y = -25.0 - (i % 5) as f64;
                let look = Look { skin: Louvre, tone: 150.0, slope: Louvre, lw: 0.75, ls: 60.0, ..USUAL };
                self.b.extrude(f, &[[-l, -20.0], [l, -20.0], [l - 3.0, y], [-l + 3.0, y]], -w * 0.4, w * 0.4, look);
            } else {
                let x = self.r.range(-0.3, 0.3) * w;
                self.plant(f, x, -20.0, 0.0, self.r.range(9.0, 16.0));
            }
            for x in [[-w * 0.9 - 4.0, -w * 0.9], [w * 0.9, w * 0.9 + 4.0]] {
                if self.r.chance(0.5) {
                    let look = Look { skin: self.r.pick(&[Panels, Louvre, Windows]), tone: 134.0, lw: 0.65, ..USUAL };
                    self.b.block(f, x, [-9.0, 2.0], [-l, l], look);
                }
            }
            if self.r.chance(0.6) {
                let p = at(s, self.r.range(-0.6, 0.6) * w, -20.0);
                self.dangle(p, self.r.range(10.0, 90.0));
            }
        }
        for k in [-1.0, 1.0] {
            let e: Vec<V3> = (0..30).map(|i| i as f64 / 29.0).map(|s| at(s, k * (width(s) - 6.0), 12.0)).collect();
            self.rail(&e);
            self.line_up(&e, 0.6, k * 1.2);
        }
        for _ in 0..5 {
            let r = &self.r;
            let f = &Frame::new(at(r.range(0.08, 0.92), r.range(-6.0, 6.0), 12.0), yaw);
            let y = [0.0, r.range(10.0, 30.0)];
            let look = Look { skin: r.pick(&[Windows, Glass, Floors]), lw: 0.65, ..USUAL };
            self.b.block(f, [-6.0, 6.0], y, [-9.0, 9.0], look);
            if self.r.chance(0.5) {
                self.mast(f, [0.0, 20.0, 0.0], 40.0);
            }
        }
        for (s, k) in [(0.27, -1.0), (0.34, 1.0), (0.7, -1.0)] {
            let p = at(s, k * width(s) * 0.7, -10.0);
            let foot = wall(p[2] + 30.0, k, 6.0).o;
            let look = Look { skin: Panels, lw: 0.8, ..USUAL };
            self.b.beam(p, [foot[0], p[1] - 90.0, foot[2]], 7.0, 9.0, look);
        }
    }

    /// The Helix: a ramp wound about the second island.
    fn helix(&mut self) {
        const N: usize = 260;
        let [z, k] = ISLANDS[1];
        let c = [gx(z) + k * gw(z), 0.0, z];
        self.b.at(c[0], c[2]);
        // the angle and height at each step, and a point there
        let turn = |i: usize| {
            let t = i as f64 / N as f64;
            (t * 6.5 * TAU, 118.0 + 560.0 * t)
        };
        let on = |a: f64, r: f64, y: f64| [c[0] + a.sin() * r, y, c[2] + a.cos() * r];
        let sec = [[-5.0, 0.0], [4.4, 0.0], [4.4, 1.2], [5.2, 1.2], [5.2, -1.4], [-1.0, -5.0], [-5.0, -3.0], [-5.0, 0.0]];
        let (mut pts, mut edge) = (vec![], vec![]);
        for i in 0..=N {
            let (a, y) = turn(i);
            pts.extend(sec.map(|s| on(a, 55.0 + s[0], y + s[1])));
            edge.push(on(a, 55.0 + 4.0, y));
        }
        let lines = |k: usize| match k {
            3 => ink(0.9, 120.0),
            4 => ink(0.75, 50.0),
            5 => ink(0.5, 20.0),
            1 => ink(0.35, 4.0),
            _ => None,
        };
        let types = &[Paving, White, White, White, Hull, Hull, Plain];
        self.b.grid(&pts, N + 1, 8, Look { types, size: 160.0, tone: 122.0, line_k: Some(&lines), ..USUAL });
        self.rail(&edge);
        self.line_up(&edge, 0.75, -1.2);
        self.line_up(&edge, 0.5, -3.6);
        for i in (0..N).step_by(10) {
            let (a, y) = turn(i);
            self.b.beam(on(a, 30.0, y - 16.0), on(a, 56.0, y - 4.4), 1.8, 2.4, Look { lw: 0.55, tone: 130.0, ..USUAL });
        }
    }

    /// The Span: a street begun from the crown of the second island and not yet finished.
    fn unfinished(&mut self) {
        let [z0, k0] = ISLANDS[1];
        let (o, yaw, top, hw, len) = ([gx(z0) + k0 * gw(z0), 0.0, z0], -0.06_f64, 1246.0, 6.6, 168.0);
        let dir = [yaw.sin(), 0.0, yaw.cos()];
        let p0 = mad([o[0], top, o[2]], dir, 26.0);
        let p1 = add(mad(p0, dir, len), [0.0, 5.0, 0.0]);
        self.b.at(o[0], z0 + 110.0);
        let d = |s: f64| 2.5 + 15.0 * (1.0 - s).powf(2.4);
        let deck = self.sweep(Deck::new(p0, p1), 34, &road(hw, &d, 0.55), paved(150.0));
        let f = &Frame::new(p1, yaw);
        let look = Look { skin: Panels, cap: Some(Paving), tone: 122.0, lw: 0.8, ls: 200.0, ..USUAL };
        self.b.block(&Frame::new(o, yaw), [-24.0, 24.0], [1236.0, top], [-24.0, 30.0], look);
        for s in [-1.0, 1.0] {
            let e: Vec<V3> = (0..=40).map(|i| deck.at(i as f64 / 40.0 * 0.9, s * (hw - 0.45), 0.0)).collect();
            let high: Vec<V3> = e.iter().map(|p| [p[0], p[1] + 0.9, p[2]]).collect();
            self.b.rail(&high, 0.7, 2.4, 0.5);
            self.line_up(&e[..26], 0.5, s * 1.1);
            for _ in 0..6 {
                let p = deck.at(self.r.range(0.3, 0.98), s * hw * self.r.range(0.5, 0.95), -2.4);
                self.dangle(p, self.r.range(4.0, 40.0));
            }
        }
        // where the paving ends: girders of every length, and the bars that would have held the next pour
        for (i, l) in [9.5, 5.2, 12.4, 7.2, 14.5, 4.2].into_iter().enumerate() {
            let x = -hw * 0.86 + i as f64 * hw * 0.344;
            for [w, h, y] in [[1.0, 0.16, -0.75], [0.2, 1.1, -1.35], [1.0, 0.16, -2.0]] {
                self.b.beam(f.at(x, y, -3.0), f.at(x, y, l), w, h, Look { tone: 134.0, ls: 60.0, ..USUAL });
            }
        }
        for [z, a, b] in [[2.6, -0.92, 0.92], [5.0, -0.56, 0.6], [8.6, 0.1, 0.6]] {
            let look = Look { tone: 130.0, lw: 0.55, ls: 40.0, ..USUAL };
            self.b.beam(f.at(a * hw, -1.3, z), f.at(b * hw, -1.3, z), 0.7, 0.8, look);
        }
        for _ in 0..44 {
            let r = &self.r;
            let x = r.range(-1.0, 1.0) * hw * 0.96;
            let y = if r.chance(0.6) { -0.25 } else { -1.5 };
            let l = r.range(0.7, 3.4);
            let a = f.at(x, y, -0.4);
            let b = f.at(x + r.range(-0.06, 0.06), y + r.range(-0.05, 0.1), l * 0.6);
            let c = f.at(x + r.range(-0.4, 0.4), y + r.range(-0.5, 0.7) * l * 0.3, l);
            self.b.line(a, b, 0.7, 11.0, line::POLY);
            self.b.line(b, c, 0.7, 11.0, line::POLY);
        }
        for ([x, z], w, l, a) in [([-3.1, 1.6], 0.9, 7.0, 0.04), ([-2.0, 1.2], 0.8, 6.0, -0.05), ([2.2, 2.6], 0.9, 8.0, 0.03)] {
            let look = Look { skin: White, lw: 0.5, ls: 14.0, ..USUAL };
            self.b.block(&f.sub(x, -0.62, z, a), [-w / 2.0, w / 2.0], [0.0, 0.14], [-2.4, l - 2.4], look);
        }
        // stays, gathered at the mast
        let head = [o[0], top + 138.0, o[2]];
        self.b.beam([o[0], top - 2.0, o[2]], head, 3.4, 3.4, Look { tone: 122.0, lw: 0.8, ls: 160.0, ..USUAL });
        for s in [-1.0, 1.0] {
            for i in 0..7 {
                let i = i as f64;
                let to = [head[0], head[1] - i * 3.0 - 2.0, head[2]];
                self.b.line(deck.at(0.24 + i * 0.112, s * (hw + 0.1), 0.6), to, 0.75, 60.0, line::CABLE);
            }
        }
        for s in [-1.0, 1.0] {
            for i in 0..6 {
                let i = i as f64;
                let from = mad([o[0] + dir[2] * s * 20.0, top - 40.0 - i * 7.0, o[2] - dir[0] * s * 20.0], dir, -30.0);
                self.b.line(from, [head[0], head[1] - i * 4.0 - 2.0, head[2]], 0.6, 60.0, line::CABLE);
            }
        }
        self.derrick(f);
        for _ in 0..9 {
            // whatever they are still going to need
            let r = &self.r;
            let (x, z) = (r.range(-0.8, 0.8) * hw, -r.range(14.0, 44.0));
            let g = f.sub(x, 0.0, z, r.range(-0.3, 0.3));
            let xs = [-r.range(0.5, 1.0), r.range(0.5, 1.0)];
            let ys = [0.0, r.range(0.4, 1.3)];
            let zs = [-r.range(0.7, 2.4), r.range(0.7, 2.4)];
            let look = Look { skin: if r.chance(0.5) { White } else { Panels }, tone: 140.0, lw: 0.5, ..USUAL };
            self.b.block(&g, xs, ys, zs, look);
        }
        // the rest of it exists only as setting-out lines
        let far = 420.0;
        let go = |s: f64, a: f64, y: f64| {
            let q = mad(p1, dir, s);
            [q[0] + dir[2] * a, q[1] + y - (s / 420.0_f64).powi(2) * 26.0, q[2] - dir[0] * a]
        };
        for [a, y, w] in [[-hw, 1.1, 0.72], [hw, 1.1, 0.72], [-hw * 0.55, -2.6, 0.5], [hw * 0.55, -2.6, 0.5], [0.0, 0.0, 0.4]] {
            for i in 0..14 {
                let at = |i: f64| far * (i / 14.0).powf(1.5);
                let (i, on) = (i as f64, if a != 0.0 { 1.02 } else { 0.6 });
                let from = go(at(i), a, y);
                self.b.at(from[0], from[2]);
                self.b.line(from, go(at(i + on), a, y), w * (1.0 - i / 26.0), 110.0, line::PLAIN);
            }
        }
        for i in 1..11 {
            let s = far * (i as f64 / 11.0).powf(1.4);
            let (e, mid) = (1.8 + 3.0 * self.r.next(), go(s, 0.0, 0.0));
            self.b.at(mid[0], mid[2]);
            self.b.line(go(s, -hw - e, 1.1), go(s, hw + e, 1.1), 0.55, 70.0, line::PLAIN);
            self.b.line(go(s, -hw, 1.1), go(s, -hw * 0.55, -2.6), 0.45, 50.0, line::PLAIN);
            self.b.line(go(s, hw, 1.1), go(s, hw * 0.55, -2.6), 0.45, 50.0, line::PLAIN);
            self.b.line(go(s, -hw * 0.55, -2.6), go(s, hw * 0.55, -2.6), 0.45, 50.0, line::PLAIN);
            if i % 3 == 0 {
                for a in [-3.4, 3.4] {
                    self.b.line(go(s, a, 6.0), go(s, a, -self.r.range(260.0, 460.0)), 0.5, 160.0, line::PLAIN);
                }
            }
        }
        self.b.at(o[0], z0 + 110.0);
        for (s, a, kind, dir) in [(0.928, 2.6, 10, 0.0), (0.978, 0.6, 5, 0.0), (0.9, -5.2, 2, 1.0), (0.893, -4.1, 4, 2.0)] {
            self.b.person(deck.at(s, a, 0.0), kind, dir, 0.0, ROOMY);
        }
        for _ in 0..16 {
            let p = deck.at(self.r.range(0.05, 0.72), self.r.range(-0.7, 0.7) * hw, 0.0);
            self.someone(p, yaw, 0.6);
        }
        self.span = deck;
    }
    /// A derrick holding the next girder out over the drop.
    fn derrick(&mut self, f: &Frame) {
        let g = f.sub(-4.3, 0.0, -9.0, 0.32);
        let p = |x: f64, y: f64, z: f64| g.at(x, y, z);
        let (head, tip) = (p(0.0, 11.5, -0.8), p(0.0, 13.6, 21.0));
        let bar = |tone: f64, lw: f64| Look { tone, lw, ..USUAL };
        self.b.block(&g, [-1.7, 1.7], [0.0, 0.8], [-4.4, 1.6], Look { skin: Panels, ..bar(140.0, 0.6) });
        self.b.block(&g, [-1.1, 1.1], [0.8, 2.6], [-4.2, -2.2], Look { skin: Louvre, ..bar(150.0, 0.6) });
        for x in [-1.4, 1.4] {
            self.b.beam(p(x, 0.8, 0.0), head, 0.42, 0.42, bar(160.0, 0.6));
        }
        self.b.beam(p(0.0, 0.8, -4.0), head, 0.36, 0.36, bar(160.0, 0.55));
        // the jib: three bars that swell in the middle, and the zigzag between them
        let jib = |i: i32, [a, b]: P2| {
            let u = i as f64 / 12.0;
            let q = 1.05 * (1.0 - (u - 0.45).abs() * 1.25);
            add(mix(p(0.0, 1.4, 0.6), tip, u), [g.c * a * q, b * q, -g.s * a * q])
        };
        let bars = [[-0.7, -0.4], [0.7, -0.4], [0.0, 0.8]];
        for at in bars {
            for i in 0..12 {
                self.b.beam(jib(i, at), jib(i + 1, at), 0.26, 0.26, Look { cast: false, ..bar(165.0, 0.5) });
            }
        }
        for i in 0..12 {
            for (a, b) in [(bars[0], bars[2]), (bars[1], bars[2]), (bars[0], bars[1])] {
                let (from, to) = if i % 2 > 0 { (a, b) } else { (b, a) };
                self.b.line(jib(i, from), jib(i + 1, to), 0.6, 16.0, line::POLY);
            }
        }
        for q in [-0.3, 0.3] {
            self.b.line(add(head, [q, 0.0, 0.0]), add(tip, [q * 0.5, 0.0, 0.0]), 0.6, 30.0, line::POLY);
        }
        self.b.line(head, p(0.0, 0.9, -9.0), 0.6, 30.0, line::POLY);
        let hook = add(tip, [0.0, -9.5, 0.0]);
        self.b.line(tip, hook, 0.75, 34.0, line::CABLE);
        let (g0, g1) = (add(hook, [-5.2, -3.4, 1.4]), add(hook, [5.2, -3.1, -1.4]));
        self.b.line(hook, mix(g0, g1, 0.14), 0.6, 26.0, line::POLY);
        self.b.line(hook, mix(g0, g1, 0.86), 0.6, 26.0, line::POLY);
        for [w, h, y] in [[0.9, 0.16, 0.5], [0.2, 1.0, 0.0], [0.9, 0.16, -0.5]] {
            let look = Look { cast: false, ..bar(160.0, 0.6) };
            self.b.beam(add(g0, [0.0, y, 0.0]), add(g1, [0.0, y, 0.0]), w, h, look);
        }
        // the tag line, held by the man at the edge
        self.b.line(mix(g0, g1, 0.96), f.at(1.4, 0.9, -2.6), 0.4, 24.0, line::CABLE);
    }

    /// Giants on the skyline, seen mostly as pale shapes behind everything.
    fn giants(&mut self) {
        let o = Look { cast: false, tone: 118.0, lw: 0.85, ..USUAL };
        let f = &self.spot(760.0, 640.0);
        let (mut q, mut y, mut prof) = (215.0, 60.0, vec![]);
        for i in 0..13 {
            let h = 172.0 - i as f64 * 8.0;
            prof.extend([[q, y], [q * 0.955, y + h * 0.82], [q * 1.03, y + h * 0.86], [q * 1.03, y + h * 0.95], [q * 0.93, y + h]]);
            y += h;
            q *= 0.875;
        }
        prof.extend([[q * 0.4, y + 40.0], [0.0, y + 60.0]]);
        self.b.lathe(f, &prof, [0.0, TAU], 40, Look { skin: Floors, ls: 200.0, ..o });
        self.mast(f, [0.0, y + 40.0, 0.0], 260.0);

        let f = &self.spot(-880.0, 1580.0);
        for s in [-1.0, 1.0] {
            let foot = |a: f64, b: f64, z: f64| [[s * a, -z], [s * b, -z], [s * b, z], [s * a, z]];
            let skin = if s > 0.0 { Shards } else { Ribs };
            let look = Look { top: Some(&foot(74.0, 26.0, 30.0)), skin, ls: 900.0, ..o };
            self.b.prism_cut(f, &foot(190.0, 88.0, 58.0), 60.0, &|_, z| 1840.0 + s * 60.0 - z * 0.7, look);
        }
        for (y, w) in [(520.0, 124.0), (940.0, 90.0), (1360.0, 58.0)] {
            let look = Look { skin: Windows, base: Some(Under), ls: 300.0, ..o };
            self.b.block(f, [-w, w], [y, y + 44.0], [-34.0, 34.0], look);
        }

        let f = &self.spot(980.0, 2380.0);
        let prof = [
            [66.0, 60.0],
            [42.0, 260.0],
            [36.0, 900.0],
            [60.0, 1090.0],
            [250.0, 1196.0],
            [262.0, 1206.0],
            [262.0, 1228.0],
            [246.0, 1234.0],
            [150.0, 1250.0],
            [130.0, 1330.0],
            [70.0, 1396.0],
            [0.0, 1416.0],
        ];
        let types = &[Ribs, Ribs, Hull, Hull, White, Windows, White, Roof, Windows, Glass, Glass];
        self.b.lathe(f, &prof, [0.0, TAU], 52, Look { types, ls: 500.0, ..o });
        self.mast(f, [0.0, 1400.0, 0.0], 300.0);

        let f = &self.spot(-820.0, 3060.0);
        let mut pts = vec![];
        for i in 0..=44 {
            let t = i as f64 / 44.0 * 2.0 - 1.0;
            let (x, y) = (t * 460.0, 1560.0 * (1.0 - t.abs().powf(2.3)) + 40.0);
            let way = if t == 0.0 { 0.0 } else { t.signum() };
            let a = (-1560.0 * 2.3 * t.abs().powf(1.3) * way).atan2(460.0);
            let (q, nx, ny) = (lerp(34.0, 74.0, t.abs()), -a.sin(), a.cos());
            let square = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]];
            pts.extend(square.map(|[u, v]| f.at(x + nx * u * q, y + ny * u * q, v * q * 0.7)));
        }
        let lines = |k: usize| if k < 4 { ink(0.85, 800.0) } else { None };
        let types = &[Panels, Windows, Panels, Windows];
        self.b.grid(&pts, 45, 5, Look { types, closed_k: true, size: 1200.0, line_k: Some(&lines), ..o });

        let f = &self.spot(860.0, 3700.0);
        let mut pts = vec![];
        for i in 0..=30 {
            let t = i as f64 / 30.0;
            let (q, a, y) = (104.0 * (1.0 - 0.62 * t), t * 2.1, 60.0 + 1900.0 * t);
            for k in 0..=4 {
                let b = a + k as f64 * PI / 2.0 + PI / 4.0;
                pts.push(f.at(b.cos() * q * 1.4, y, b.sin() * q * 1.4));
            }
        }
        let edges = |k: usize| if k < 4 { ink(0.85, 900.0) } else { None };
        let floors = |i: usize| if i.is_multiple_of(5) { Some((0.6, 170.0, line::CORNER)) } else { None };
        let look = Look { skin: Floors, closed_k: true, swap: true, size: 1200.0, ..o };
        self.b.grid(&pts, 31, 5, Look { line_k: Some(&edges), line_i: Some(&floors), ..look });
        self.mast(f, [0.0, 1960.0, 0.0], 200.0);
    }
    fn spot(&mut self, dx: f64, z: f64) -> Frame {
        let x = gx(z) + dx;
        self.b.at(x, z);
        Frame::new([x, 0.0, z], self.r.range(-0.5, 0.5))
    }

    /// Towers the artist set out in construction lines and never came back to.
    fn outlines(&mut self) {
        for _ in 0..46 {
            let r = &self.r;
            let z = r.next() * P;
            let x = gx(z) + r.sign() * (gw(z) * 1.2 + r.range(200.0, 1500.0));
            let f = Frame::new([x, 0.0, z], round(r.next() * 4.0) * PI / 2.0 + r.range(-0.2, 0.2));
            let (a, b, h, e) = (r.range(34.0, 74.0), r.range(34.0, 74.0), r.range(700.0, 1500.0), r.range(20.0, 80.0));
            self.b.at(x, z);
            let b_ = &mut self.b;
            let mut go = |p: V3, q: V3| b_.line(f.at(p[0], p[1], p[2]), f.at(q[0], q[1], q[2]), r.range(0.5, 0.8), 260.0, line::GUIDE);
            for s in [-1.0, 1.0] {
                for t in [-1.0, 1.0] {
                    go([s * a, 60.0, t * b], [s * a, h + e, t * b]);
                }
            }
            let m = r.int(3, 7);
            for k in 1..=m {
                let y = 60.0 + (h - 60.0) * k as f64 / m as f64;
                for s in [-1.0, 1.0] {
                    go([-a - e, y, s * b], [a + e, y, s * b]);
                    go([s * a, y, -b - e], [s * a, y, b + e]);
                }
            }
            go([-a, h, -b], [a, h, b]);
            go([a, h, -b], [-a, h, b]);
        }
    }

    /// The monumental stair takes the place of one block of the canyon wall.
    pub fn stair(&mut self, f: &Frame, w: f64, h: f64) {
        const FLIGHTS: usize = 7;
        let (y0, run, land, a) = (118.0, 27.0, 9.0, w / 2.0 - 14.0);
        let rise = (h - y0) / FLIGHTS as f64;
        let (mut z, mut y, mut flights) = (26.0, y0, vec![]);
        for _ in 0..FLIGHTS {
            let prof = [[z, y], [z - run, y + rise], [z - run, y - 30.0], [z, y - 30.0]];
            let look = Look { types: &[Steps, Plain, Plain, Plain], lw: 0.7, ls: 120.0, tone: 120.0, ..USUAL };
            self.b.extrude(f, &prof, -a, a, look);
            flights.push([z, y, z - run, y + rise]);
            z -= run;
            y += rise;
            let look = Look { skin: White, cap: Some(Paving), tone: 122.0, lw: 0.55, ls: 80.0, ..USUAL };
            self.b.block(f, [-a, a], [y - 8.0, y], [z - land, z], look);
            for _ in 0..60 {
                let p = f.at(self.r.range(-a + 4.0, a - 4.0), y, z - self.r.range(1.0, land - 1.0));
                self.someone_in(p, self.r.next() * TAU, 0.3, Room { reach: 0.0, ..ROOMY });
            }
            for s in [-1.0, 1.0] {
                let x = s * a * 0.42;
                let size = self.r.range(7.0, 10.0);
                self.tree(f.at(x, y, z - land / 2.0), size);
                let look = Look { skin: White, lw: 0.5, ..USUAL };
                self.b.block(f, [x - 3.0, x + 3.0], [y, y + 1.1], [z - land + 1.5, z - 1.5], look);
            }
            z -= land;
        }
        for [z0, ya, z1, yb] in flights {
            for _ in 0..92 {
                let t = self.r.next();
                let x = (self.r.next() + self.r.next() - 1.0) * (a - 4.0);
                for _ in 0..self.r.int(1, 4) {
                    let u = clamp(t + self.r.range(-0.04, 0.04), 0.0, 1.0);
                    let p = f.at(x + self.r.range(-1.6, 1.6), lerp(ya, yb, u) + 0.15, lerp(z0, z1, u));
                    self.someone(p, 0.0, 0.0);
                }
            }
        }
        let top = z;
        for s in [-1.0, 1.0] {
            let prof = [[30.0, y0 - 60.0], [30.0, y0 + 9.0], [top, y + 12.0], [top, y0 - 60.0]];
            let look = Look { slope: White, ends: Some(Shards), tone: 116.0, lw: 0.9, ls: 300.0, ..USUAL };
            self.b.extrude(&f.sub(s * (a + 6.0), 0.0, 0.0, 0.0), &prof, -6.5, 6.5, look);
            for i in 0..6 {
                let t = i as f64 / 5.5;
                let g = f.sub(s * (a + 6.0), lerp(y0 + 9.0, y + 12.0, t), lerp(30.0, top, t), 0.0);
                self.b.block(&g, [-4.0, 4.0], [-8.0, 7.0], [-4.0, 4.0], Look { skin: Shards, lw: 0.7, ..USUAL });
                let urn = [[2.6, 0.0], [1.4, 3.0], [1.7, 9.0], [3.0, 13.0], [2.4, 17.0], [0.0, 18.6]];
                self.b.lathe(&g.sub(0.0, 7.0, 0.0, 0.0), &urn, [0.0, TAU], 12, Look { tone: 132.0, ..USUAL });
            }
        }
        let look = Look { skin: Panels, cap: Some(Paving), lw: 0.8, ..USUAL };
        self.b.block(f, [-a - 12.0, a + 12.0], [-40.0, y], [top - 60.0, top], look);
        for i in 0..9 {
            let x = lerp(-a + 6.0, a - 6.0, i as f64 / 8.0);
            let column = [[4.6, 0.0], [4.6, 3.0], [3.5, 5.0], [3.1, 58.0], [4.8, 63.0], [4.8, 67.0]];
            let look = Look { skin: Ribs, tone: 116.0, lw: 0.55, ..USUAL };
            self.b.lathe(&f.sub(x, y, top - 14.0, 0.0), &column, [0.0, TAU], 16, look);
        }
        let (front, back) = (top - 5.0, top - 40.0);
        let prof = [[front, y + 67.0], [front, y + 82.0], [back, y + 82.0], [back, y + 67.0]];
        let look = Look { skin: Panels, slope: Under, tone: 118.0, lw: 0.9, ls: 200.0, ..USUAL };
        self.b.extrude(f, &prof, -a - 6.0, a + 6.0, look);
        let look = Look { skin: Dark, lw: 0.5, ..USUAL };
        self.b.block(f, [-a, a], [y, y + 67.0], [top - 60.0, top - 38.0], look);
        // its gable faces the front
        let (g, eaves) = (f.sub(0.0, 0.0, (front + back) / 2.0, PI / 2.0), y + 82.0);
        let prof = [[-a - 6.0, eaves], [a + 6.0, eaves], [0.0, eaves + 26.0]];
        self.b.extrude(&g, &prof, -17.5, 17.5, USUAL);
        for _ in 0..3 {
            self.b.r.next(); // keeps everybody else's chances as they were
        }
    }
}

/// Falling water: its middle along the deck and its width in metres, how far out it is thrown, a phase of its own, where it
/// starts, how much of the way down it gets (0 to 1) and its tone.
struct Strand {
    c: f64,
    w: f64,
    out: f64,
    ph: f64,
    top: f64,
    long: f64,
    tone: f64,
}
