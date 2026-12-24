//! How animals with a spine get about. The head steers, and the rest of the body follows the path that the head took.

use std::f64::consts::TAU;

use crate::math::{V3, mix, random, v3};

const KEEP: usize = 26; // points of the path behind the nose

pub struct Swimmer {
    /// From nose to tail.
    pub size: f64,
    /// Of the tightest turn.
    pub radius: f64,
    /// Strokes of the tail for every length swum.
    pub beats: f64,
    /// Of the tail, in lengths.
    pub swing: f64,
    pub pos: V3,
    pub dir: V3,
    pub speed: f64,
    /// How hard it works its tail.
    pub effort: f64,
    pub stroke: f64,
    pub bank: f64,
    /// How far the tail is raised above the path, in lengths.
    pub lift: f64,
    trail: [V3; KEEP],
    lead: f64, // from the first point of the trail to the nose
    hand: f64, // the side by which it turns right about, once it has chosen one
}

impl Swimmer {
    pub fn new(size: f64, radius: f64, pos: V3, dir: V3) -> Self {
        let mut s = Swimmer {
            size,
            radius,
            beats: 0.8,
            swing: 0.09,
            pos,
            dir,
            speed: 0.0,
            effort: 0.4,
            stroke: random() * 6.0,
            bank: 0.0,
            lift: 0.0,
            trail: [V3::ZERO; KEEP],
            lead: 0.0,
            hand: 0.0,
        };
        s.put(pos, dir);
        s
    }

    fn gap(&self) -> f64 {
        self.size / 16.0
    }
    /// Sets it down with its body straight.
    pub fn put(&mut self, pos: V3, dir: V3) {
        self.pos = pos;
        self.dir = dir.normalize_or_zero();
        self.lead = self.gap();
        self.trail = std::array::from_fn(|i| pos - self.dir * self.gap() * (i + 1) as f64);
    }
    /// Takes over from a body that moved otherwise: its spine becomes the path that it follows.
    pub fn follow(&mut self, spine: &[V3; 4], dir: V3) {
        self.put(spine[0], dir);
        self.trail = std::array::from_fn(|i| along(spine, (i + 1) as f64 * self.gap() / self.size));
    }

    /// Turns towards `want` as far as it can, and swims on. bank: how far it leans into a turn.
    pub fn swim(&mut self, dt: f64, want: V3, speed: f64, radius: f64, bank: f64) {
        let (dir, pos) = (self.dir, self.pos);
        self.speed = speed;
        let c = dir.dot(want).clamp(-1.0, 1.0);
        let (a, most) = (c.acos(), speed * dt / radius);
        let mut turn = 0.0;
        if a > 1e-4 {
            let mut axis = dir.cross(want);
            let flat = dir.x.hypot(dir.z);
            if c < -0.1 && flat > 0.4 {
                // Right about: by the side where the middle of the block is, and no change of mind on the way
                let side = dir.x * pos.z - dir.z * pos.x;
                if side.abs() > 0.35 || self.hand == 0.0 {
                    self.hand = if side < 0.0 { -1.0 } else { 1.0 };
                }
                let l = (1.0 - want.y * want.y).max(0.0).sqrt() * self.hand / flat;
                axis = dir.cross(v3(dir.z * l, want.y, -dir.x * l));
            } else if axis.length() < 1e-4 {
                axis = if flat > 0.4 { V3::Y } else { V3::X };
            }
            let axis = axis.normalize_or_zero();
            let t = a.min(most);
            self.dir = (dir * t.cos() + axis.cross(dir) * t.sin()).normalize_or_zero();
            turn = axis.y * t / most.max(1e-6);
        }
        self.bank = mix(self.bank, -turn * bank, 1.0 - (-dt / 0.5).exp());
        self.go(self.dir * speed * dt);
    }
    /// Moves the nose by d; the path and the stroke of the tail follow.
    pub fn go(&mut self, d: V3) {
        let far = d.length();
        self.pos += d;
        self.lead += far;
        self.stroke += far / self.size * self.beats * TAU;
        while self.lead >= self.gap() {
            self.trail.copy_within(0..KEEP - 1, 1);
            self.lead -= self.gap();
            self.trail[0] = self.pos - self.dir * self.lead;
        }
    }

    /// The point a share s of its length behind the nose.
    pub fn at(&self, s: f64) -> V3 {
        let d = s * self.size;
        if d <= self.lead {
            return self.pos.lerp(self.trail[0], d / self.lead.max(1e-6));
        }
        let u = ((d - self.lead) / self.gap()).min(KEEP as f64 - 1.001);
        let i = u as usize;
        self.trail[i].lerp(self.trail[i + 1], u - i as f64)
    }
    /// Four points along the spine, for things.rs. ahead: seconds since the last step
    pub fn spine(&self, ahead: f64) -> [V3; 4] {
        let mut p = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|s| self.at(s) + self.dir * self.speed * ahead);
        p[2].y += self.lift * self.size * 0.28;
        p[3].y += self.lift * self.size;
        p
    }
    /// The direction of its back.
    pub fn back(&self) -> V3 {
        let up = (V3::Y - self.dir * self.dir.y).normalize_or_zero();
        (up * self.bank.cos() + self.dir.cross(up) * self.bank.sin()).normalize_or_zero()
    }
}

/// A point on the smooth curve through four points of a spine. The shader draws the same curve.
pub fn along(p: &[V3; 4], s: f64) -> V3 {
    let a = s * 3.0;
    p[0] * (-(a - 1.0) * (a - 2.0) * (a - 3.0) / 6.0) + p[1] * (a * (a - 2.0) * (a - 3.0) / 2.0) + p[2] * (-a * (a - 1.0) * (a - 3.0) / 2.0) + p[3] * (a * (a - 1.0) * (a - 2.0) / 6.0)
}

/// Where a swimmer may go. It starts to turn away from the glass `reach` before `wall`, and stays below `top`.
/// look: how far ahead it sees all that coming, which should be about the radius of its turns.
pub struct Bounds {
    pub wall: f64,
    pub reach: f64,
    pub look: f64,
    pub top: f64,
}

/// Bends the way that a swimmer wants to go so that it keeps clear of the glass, the bottom and the surface.
pub fn keep_in(body: &Swimmer, want: V3, within: Bounds, bottom: impl Fn(f64, f64) -> f64) -> V3 {
    keep_clear(body.pos, body.dir, want, within, bottom)
}
/// The same for anything at `pos` that heads for `dir`.
pub fn keep_clear(pos: V3, dir: V3, want: V3, within: Bounds, bottom: impl Fn(f64, f64) -> f64) -> V3 {
    let mut out = want;
    let p = pos + dir * within.look;
    for k in [0, 2] {
        let near = ((p[k].abs() - within.wall + within.reach) / within.reach).clamp(0.0, 1.5);
        let s = p[k].signum();
        if near > 0.0 {
            out[k] = (out[k] * s).min(mix(1.0, -1.2, near)) * s;
        }
    }
    let deep = (p.y - bottom(p.x, p.z)).min(pos.y - bottom(pos.x, pos.z));
    if deep < 1.0 {
        out.y = out.y.max(1.0 - deep);
    }
    if p.y > within.top - 0.6 {
        out.y = out.y.min((within.top - p.y) * 1.6);
    }
    out.normalize_or_zero()
}
