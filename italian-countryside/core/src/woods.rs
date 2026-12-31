//! Where trees and bushes stand.

use crate::land::{self, LIP, Land, NEAR_HALF, POOL};
use crate::mesh::Copy;
use crate::noise::{Rng, fbm2, h2, mix, smooth};
use crate::trees::Trees;
use glam::{Vec2, Vec3, vec2, vec3};

/// The farm on the knoll in the west, and the way that its house faces.
pub const FARM: Vec2 = vec2(-270.0, -110.0);
/// The three trees on the hill.
pub const THREE: [Vec2; 3] = [vec2(-58.0, -209.0), vec2(-69.0, -217.0), vec2(-82.0, -211.0)];

struct Planter<'a> {
    land: &'a Land,
    out: Vec<(u16, Copy)>,
    r: Rng,
}

impl Planter<'_> {
    /// One of `kinds` at `p`, between `lo` and `hi` times its usual size.
    fn tree(&mut self, kinds: &[u16], p: Vec2, lo: f32, hi: f32) {
        let r = &mut self.r;
        let kind = kinds[r.below(kinds.len())];
        let warm = 0.5 + 0.30 * r.s();
        let light = r.range(0.86, 1.12);
        self.out.push((
            kind,
            Copy {
                pos: vec3(p.x, self.land.height(p) - 0.06, p.y),
                yaw: r.f() * std::f32::consts::TAU,
                lean: vec2(r.s(), r.s()) * 0.035,
                scale: r.range(lo, hi),
                stretch: r.range(0.92, 1.08),
                tint: vec3(mix(0.80, 1.22, warm), 1.0, mix(1.10, 0.80, warm)) * light,
                dry: 0.0,
                prio: r.f(),
                give: r.range(0.7, 1.0),
                reach: 5,
            },
        ));
    }

    /// The same in a wood, where only crowns show from afar: there the trees stand deeper, so that no stems are seen between them.
    fn crowd(&mut self, kinds: &[u16], p: Vec2, lo: f32, hi: f32, deep: f32) {
        self.tree(kinds, p, lo, hi);
        let c = &mut self.out.last_mut().unwrap().1;
        c.pos.y -= deep * c.scale;
    }

    /// Bushes seldom stand alone: a large one, and smaller and lower ones that crowd round it.
    fn thicket(&mut self, kinds: &[u16], p: Vec2, lo: f32, hi: f32) {
        self.tree(kinds, p, lo, hi);
        let c = &mut self.out.last_mut().unwrap().1;
        c.stretch *= self.r.range(0.72, 1.12);
        let size = c.scale;
        let more = (self.r.f().powi(2) * 6.0) as usize;
        for _ in 0..more {
            let a = self.r.f() * std::f32::consts::TAU;
            let k = self.r.range(0.35, 0.80);
            let q = p + vec2(a.cos(), a.sin()) * size * self.r.range(1.1, 2.6);
            if self.free(q, 0.7) {
                self.tree(kinds, q, size * k, size * k);
                self.out.last_mut().unwrap().1.stretch *= self.r.range(0.65, 1.0);
            }
        }
    }

    /// Whether a crown of this width has room there.
    fn free(&self, p: Vec2, wide: f32) -> bool {
        self.land.lane(p).abs() > 3.0 + wide && self.land.water(p).is_none() && self.land.cover_at(p).bare < 0.5
    }
}

pub fn plant(land: &Land, t: &Trees) -> Vec<(u16, Copy)> {
    let mut w = Planter { land, out: vec![], r: Rng::new(2024) };

    // the old oak beside the track and a few more trees along it
    w.tree(&[t.old_oak], vec2(3.0, 155.5), 1.0, 1.0);
    w.out[0].1 = Copy { yaw: 0.35, lean: Vec2::ZERO, stretch: 1.0, tint: Vec3::ONE, ..w.out[0].1 };
    for (x, z) in [(-16.5, 164.0), (-23.0, 121.0), (24.0, 74.0), (-21.0, 236.0), (43.0, 252.0)] {
        w.tree(&t.oaks, vec2(x, z), 0.75, 1.0);
    }
    for p in THREE {
        w.tree(&t.oaks[..2], p, 0.72, 0.92);
    }

    // olives in rows on the slope west of the track
    for i in 0..11 {
        for k in 0..12 {
            let q = vec2(i as f32 * 7.4, k as f32 * 6.8) + vec2(w.r.s(), w.r.s()) * 0.6;
            let p = vec2(-152.0, 34.0) + vec2(q.x * 0.97 - q.y * 0.24, q.x * 0.24 + q.y * 0.97);
            if w.r.f() < 0.94 && w.free(p, 3.0) {
                w.tree(&t.olives, p, 0.85, 1.15);
            }
        }
    }

    // cypresses along the drive of the farm, and pines beside the house
    for i in 0..17 {
        for side in [-1.0, 1.0] {
            let along = vec2(0.93, 0.37);
            let p = FARM + along * (26.0 + i as f32 * 8.2) + along.perp() * side * 4.6;
            if w.r.f() < 0.95 && w.free(p, 1.0) {
                w.tree(&t.cypresses, p, 0.80, 1.05);
            }
        }
    }
    for (x, z) in [(-19.0, 13.0), (-23.0, -6.0), (-8.0, -21.0)] {
        w.tree(&t.pines, FARM + vec2(x, z), 0.85, 1.05);
    }
    for (x, z) in [(17.0, -12.0), (12.0, 17.0), (-13.0, 22.0), (-28.0, 24.0), (26.0, 16.0)] {
        w.tree(&t.oaks, FARM + vec2(x, z), 0.6, 0.85);
    }
    for (x, z) in [(136.0, 395.0), (149.0, 402.0), (142.0, 412.0)] {
        w.tree(&t.pines, vec2(x, z), 0.9, 1.1);
    }

    // poplars and willows of the stream
    let mut s = 0.0;
    while s < 1.0 {
        let k = (s * (land::STREAM.len() - 1) as f32).floor() as usize;
        let f = s * (land::STREAM.len() - 1) as f32 - k as f32;
        let (a, b) = (land::STREAM[k], land::STREAM[(k + 1).min(land::STREAM.len() - 1)]);
        let (a, b) = (vec2(a[0], a[1]), vec2(b[0], b[1]));
        let across = (b - a).normalize_or(Vec2::X).perp();
        for side in [-1.0, 1.0] {
            let p = a.lerp(b, f) + across * side * w.r.range(9.0, 17.0);
            // the end of the valley stays open, for the sake of the view
            if s * (land::STREAM.len() - 1) as f32 > 3.2 && w.r.f() < 0.55 && w.free(p, 2.0) && p.abs().max_element() < NEAR_HALF - 20.0 {
                let kinds = if w.r.f() < 0.5 { &t.poplars } else { &t.elms };
                w.tree(kinds, p, 0.7, 1.05);
            }
        }
        s += 0.0052;
    }

    // hedges between the fields, and the woods
    let (step, n) = (4.6, (2.0 * (NEAR_HALF - 30.0) / 4.6) as i32);
    for j in 0..n {
        for i in 0..n {
            let h = h2(i, j, 90);
            let jitter = vec2((h & 1023) as f32, (h >> 10 & 1023) as f32) / 1023.0;
            let p = (vec2(i as f32, j as f32) + jitter) * step - (NEAR_HALF - 30.0);
            let luck = (h >> 20) as f32 / 4096.0;
            // the hill and the lane of poppies keep their view
            let lane = land.lane(p).abs();
            let c = land.cover_at(p);
            if c.wood > 0.02 {
                let crowd = smooth(0.25, 0.75, c.wood + 0.25 * fbm2(p / 30.0, 2, 63));
                // in the valley the crowns close over the track
                if luck < crowd * 0.30 && w.free(p, mix(3.0, 0.6, land::grove(p))) {
                    let dark = 0.5 + 0.5 * fbm2(p / 60.0, 2, 64);
                    let pick = w.r.f();
                    let kinds = if pick < 0.62 {
                        &t.oaks
                    } else if pick < 0.90 {
                        &t.elms
                    } else if dark > 0.55 {
                        &t.cypresses
                    } else {
                        &t.pines
                    };
                    w.crowd(kinds, p, 0.60, 1.08, 3.0 * smooth(34.0, 60.0, lane));
                } else if luck > 1.0 - crowd * 0.22 && w.free(p, 1.0) {
                    w.tree(&t.bushes, p, 0.8, 1.4);
                }
                continue;
            }
            if lane < 48.0 || luck > 0.62 {
                continue;
            }
            let f = land::field(p);
            if f.edge < 2.4 && c.bare < 0.5 {
                // some borders have a hedge, others only a strip of grass
                let q = (p / 95.0).floor();
                let hedge = fbm2(p / 120.0 + 9.0, 2, 65) + ((h2(q.x as i32, q.y as i32, 91) & 255) as f32 / 255.0 - 0.5) * 0.5;
                if hedge > 0.02 && w.free(p, 1.0) {
                    if luck < 0.12 {
                        let kinds = if luck < 0.05 { &t.oaks } else { &t.elms };
                        w.tree(kinds, p, 0.55, 0.95);
                    } else {
                        w.tree(&t.bushes, p, 0.7, 1.25);
                    }
                }
            }
        }
    }

    // broom and single bushes on the verges and slopes
    for _ in 0..900 {
        let m = land.mark(w.r.f() * land.end());
        let side = if w.r.f() < 0.5 { -1.0 } else { 1.0 };
        let p = vec2(m.pos.x, m.pos.z) + vec2(-m.dir.y, m.dir.x) * side * w.r.range(4.4, 42.0);
        let spot = fbm2(p / 26.0, 2, 66);
        let grazed = smooth(-20.0, -60.0, p.y) * smooth(-420.0, -380.0, p.y);
        let c = land.cover_at(p);
        if spot < mix(0.22, 0.42, grazed) || c.wheat > 0.2 || c.bare > 0.3 || !w.free(p, 0.9) {
            continue;
        }
        if w.r.f() < 0.62 {
            w.thicket(&t.brooms, p, 0.6, 1.15);
        } else {
            w.thicket(&t.bushes, p, 0.35, 0.9);
        }
    }

    // small firs and bushes round the waterfall
    for _ in 0..900 {
        let a = w.r.f() * std::f32::consts::TAU;
        let p = vec2(POOL.x, POOL.z) + vec2(a.cos(), a.sin()) * w.r.range(30.0, 190.0);
        let up = land.normal(p).y;
        if up < 0.62 || !w.free(p, 1.6) || p.distance(vec2(LIP.x, LIP.z)) < 34.0 || fbm2(p / 22.0, 2, 67) < 0.05 {
            continue;
        }
        let (off, _) = land::valley(p);
        if off < 5.0 {
            if w.r.f() < 0.3 {
                w.tree(&t.bushes, p, 0.25, 0.6);
            }
        } else if w.r.f() < 0.45 {
            w.tree(&t.firs, p, 0.35, 1.0);
        } else {
            w.tree(&t.bushes, p, 0.4, 1.1);
        }
    }

    // low bushes that sheep leave alone, on the slopes of the valley
    for _ in 0..12000 {
        let m = land.mark(land.end() - w.r.f() * 420.0);
        let p = vec2(m.pos.x, m.pos.z) + vec2(w.r.s(), w.r.s()) * 130.0;
        let (off, _) = land::valley(p);
        let up = land.normal(p).y;
        let dry = land.water(p).is_none_or(|deep| deep < -1.5);
        if off < 7.0
            || up < 0.60
            || !dry
            || land.lane(p).abs() < 4.5
            || land.cover_at(p).bare > 0.9
            || fbm2(p / 13.0, 3, 69) < mix(0.06, 0.26, smooth(0.80, 0.95, up))
        {
            continue;
        }
        let kinds = if w.r.f() < 0.14 { &t.brooms } else { &t.bushes };
        w.tree(kinds, p, 0.16, 0.50);
    }

    // woods of the land beyond; the farthest have one crown for several trees
    for (step, near, far, lo, hi) in [(14.5, 0.0, 2000.0, 0.70, 1.35), (25.0, 2000.0, 3900.0, 1.25, 1.9)] {
        let n = (2.0 * far / step) as i32;
        for (i, j) in (0..n * n).map(|k| (k % n, k / n)) {
            let h = h2(i, j, 92);
            let p = (vec2(i as f32, j as f32) + vec2((h & 1023) as f32, (h >> 10 & 1023) as f32) / 1023.0) * step - far;
            let r = p.length();
            if p.abs().max_element() < NEAR_HALF - 26.0 || r > far || r <= near {
                continue;
            }
            let e = 16.0;
            let y = land.smooth_height(p);
            let steep = vec2(land.smooth_height(p + vec2(e, 0.0)) - y, land.smooth_height(p + vec2(0.0, e)) - y).length() / e;
            let luck = (h >> 20) as f32 / 4096.0;
            if luck < smooth(0.35, 0.8, land::wooded(p, steep)) * mix(1.0, 0.55, smooth(1800.0, 3900.0, r)) {
                // firs and pines keep to themselves
                let dark = fbm2(p / 90.0, 2, 68) + 0.25 * w.r.s();
                let kinds = if near > 0.0 || dark < 0.22 {
                    &t.oaks
                } else if w.r.f() < 0.7 {
                    &t.firs
                } else {
                    &t.pines
                };
                let more = if dark < 0.22 { 1.0 } else { 1.15 };
                w.crowd(kinds, p, lo * more, hi * more, 3.4);
            } else if luck > 1.0 - 0.015 * (step / 25.0) * (step / 25.0) {
                w.tree(&t.elms, p, 0.8, 1.2);
            }
        }
    }
    w.out
}
