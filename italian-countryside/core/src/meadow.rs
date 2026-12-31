//! What grows on the ground round the visitor. It is sown in tiles as they come near and always in the same way, in four
//! layers: the closer, the denser.

use crate::land::{Cover, Land, POOL};
use crate::mesh::{Copy, Instance};
use crate::noise::{Rng, fbm2, h2, mix, smooth};
use crate::plants::{Plants, TALL};
use crate::sight::Sight;
use crate::stage::Lists;
use glam::{IVec2, Vec2, Vec3, ivec2, vec2, vec3};
use wgpu::{Buffer, Queue};

/// Metres along the side of a tile, how far its plants reach, and plants to a square metre.
const LAYERS: [(f32, f32, f32); 4] = [(4.0, 10.0, 42.0), (8.0, 28.0, 14.0), (20.0, 82.0, 3.2), (50.0, 210.0, 0.55)];
/// Plants that may be sown in a frame, so that it does not take long.
const HASTE: usize = 9000;

/// How far each layer reaches, for the shaders.
pub fn reach(share: f32) -> [f32; 4] {
    LAYERS.map(|l| l.1 * share)
}

struct Slot {
    tile: Option<IVec2>,
    /// Kinds of plants, and where their copies are.
    runs: Vec<(u16, std::ops::Range<u32>)>,
    mid: Vec3,
    half: Vec3,
}

struct Layer {
    size: f32,
    reach: f32,
    /// Places along each side of a tile, each with room for a plant.
    side: usize,
    /// Tiles along each side of the square that is kept.
    span: i32,
    /// Where its copies begin.
    first: u32,
    slots: Vec<Slot>,
}

pub struct Meadow {
    plants: Plants,
    layers: Vec<Layer>,
    sown: Vec<(u16, Instance)>,
    packed: Vec<Instance>,
}

impl Meadow {
    /// `first`: where in the buffer of copies its own begin. `thick`: share of the full density.
    pub fn new(plants: Plants, first: usize, thick: f32) -> Self {
        let mut first = first as u32;
        let layers = LAYERS
            .iter()
            .map(|(size, reach, dense)| {
                let side = (size * (dense * thick).sqrt()).round() as usize;
                let span = (2.0 * reach / size).ceil() as i32 + 1;
                let count = (span * span) as usize;
                let l = Layer {
                    size: *size,
                    reach: *reach,
                    side,
                    span,
                    first,
                    slots: (0..count).map(|_| Slot { tile: None, runs: vec![], mid: Vec3::ZERO, half: Vec3::ZERO }).collect(),
                };
                first += (count * side * side) as u32;
                l
            })
            .collect();
        Self { plants, layers, sown: vec![], packed: vec![] }
    }

    /// Copies that it needs room for.
    pub fn room(&self) -> usize {
        self.layers.iter().map(|l| l.slots.len() * l.side * l.side).sum()
    }

    /// Sows the tiles that have come near, the closest first; `all` at once, or as many as a frame has time for.
    pub fn sow(&mut self, land: &Land, eye: Vec3, queue: &Queue, copies: &Buffer, all: bool) {
        let at = vec2(eye.x, eye.z);
        let mut left = if all { usize::MAX } else { HASTE };
        for n in 0..self.layers.len() {
            let l = &self.layers[n];
            let middle = (at / l.size).floor().as_ivec2();
            let mut due: Vec<(f32, IVec2, usize)> = vec![];
            for dz in -l.span / 2..=l.span / 2 {
                for dx in -l.span / 2..=l.span / 2 {
                    let tile = middle + ivec2(dx, dz);
                    let slot = (tile.y.rem_euclid(l.span) * l.span + tile.x.rem_euclid(l.span)) as usize;
                    let mid = (tile.as_vec2() + 0.5) * l.size;
                    let away = ((mid - at).abs() - l.size * 0.5).max(Vec2::ZERO).length();
                    if away < l.reach && l.slots[slot].tile != Some(tile) {
                        due.push((away, tile, slot));
                    }
                }
            }
            due.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, tile, slot) in due {
                let count = self.layers[n].side * self.layers[n].side;
                if left < count {
                    return;
                }
                left -= count;
                self.fill(land, n, tile, slot, queue, copies);
            }
        }
    }

    fn fill(&mut self, land: &Land, n: usize, tile: IVec2, slot: usize, queue: &Queue, copies: &Buffer) {
        let l = &mut self.layers[n];
        self.sown.clear();
        let step = l.size / l.side as f32;
        let mut r = Rng::new((h2(tile.x, tile.y, 400 + n as u32) as u64) << 8 | n as u64);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for z in 0..l.side {
            for x in 0..l.side {
                let p = tile.as_vec2() * l.size + (vec2(x as f32, z as f32) + vec2(r.f(), r.f())) * step;
                if let Some((kind, c)) = plant(land, &self.plants, n, p, &mut r) {
                    (lo, hi) = (lo.min(c.pos.y), hi.max(c.pos.y));
                    self.sown.push((kind, c.pack()));
                }
            }
        }
        self.sown.sort_by_key(|(k, _)| *k);
        let first = l.first + (slot * l.side * l.side) as u32;
        let s = &mut l.slots[slot];
        s.tile = Some(tile);
        s.runs.clear();
        for (i, (kind, _)) in self.sown.iter().enumerate() {
            let i = first + i as u32;
            match s.runs.last_mut() {
                Some((k, run)) if k == kind => run.end = i + 1,
                _ => s.runs.push((*kind, i..i + 1)),
            }
        }
        if self.sown.is_empty() {
            return;
        }
        let mid = (tile.as_vec2() + 0.5) * l.size;
        s.mid = vec3(mid.x, (lo + hi) * 0.5 + 0.5, mid.y);
        s.half = vec3(l.size * 0.5 + 0.7, (hi - lo) * 0.5 + 0.7, l.size * 0.5 + 0.7);
        self.packed.clear();
        self.packed.extend(self.sown.iter().map(|(_, i)| *i));
        queue.write_buffer(copies, first as u64 * 32, bytemuck::cast_slice(&self.packed));
    }

    /// Lists what a view shows. Only the two finest shadow maps have room for grass.
    pub fn list(&self, view: usize, eye: Vec3, share: f32, sight: &Sight, lists: &mut Lists) {
        if view > 2 {
            return;
        }
        for (n, l) in self.layers[..if view == 0 { 4 } else { 2 }].iter().enumerate() {
            for s in l.slots.iter().filter(|s| !s.runs.is_empty()) {
                let off = (s.mid - eye).abs();
                let away = (off - s.half).max(Vec3::ZERO).length();
                // a coarse layer only begins where the finer one gets thinner
                let hidden = n > 1 && vec2(off.x + s.half.x, off.z + s.half.z).length() < self.layers[n - 1].reach * share * 0.5;
                if away < l.reach * share && !hidden && sight.sees_box(s.mid, s.half) {
                    // most of a tile is farther off than its closest corner
                    let away = away.max(off.length() - l.size * 0.25);
                    for (kind, run) in &s.runs {
                        // half of it is enough to make the ground dark in the coarser shadows
                        let run = if view == 2 { run.start..run.start + (run.len() as u32).div_ceil(2) } else { run.clone() };
                        lists.run(*kind, run, away, 1.0);
                    }
                }
            }
        }
    }
}

/// What grows at a place, if anything.
fn plant(land: &Land, p: &Plants, layer: usize, at: Vec2, r: &mut Rng) -> Option<(u16, Copy)> {
    let c: Cover = land.cover_at(at);
    let lane = land.lane(at);
    let d = lane.abs();
    let luck = r.f();
    let mut out = Copy { yaw: r.f() * std::f32::consts::TAU, prio: r.f(), reach: layer as u8, ..Default::default() };
    // tufts keep to spots, and leave the ground bare between them
    let spots = 0.5 + 0.5 * fbm2(at / 1.7, 2, 51);
    let mut high = c.tall * r.range(0.72, 1.18) * mix(0.80, 1.22, spots);
    let mut chance = 1.0 - c.bare * 0.96 - c.wood * 0.6;
    // a grazed slope is smooth from afar
    if layer >= 2 {
        chance *= smooth(0.11, 0.30, c.tall);
    }
    if d < 2.3 {
        // on the track: some in its middle, more towards the edge
        let edge = smooth(1.45, 2.25, d + (spots - 0.5) * 0.5);
        let middle = smooth(0.42, 0.10, d + (spots - 0.5) * 0.3) * smooth(0.30, 0.55, spots);
        chance *= (edge * edge).max(middle * 0.85);
        high = mix(r.range(0.035, 0.10), high * 0.7, edge);
    }
    // stones lie where nothing grows: small ones on the track, larger ones beside the water
    let shore = land.water(at).is_some_and(|w| (-0.9..0.25).contains(&w)) && c.bare > 0.4;
    let many = if layer > 2 {
        0.0
    } else if shore {
        [0.45, 0.75, 0.85][layer] * smooth(0.40, 0.75, c.bare)
    } else {
        [0.60, 0.40, 0.0][layer] * smooth(0.15, 0.55, spots)
    };
    if luck > chance && d < 2.1 || shore && r.f() < many {
        // the wheels have pushed them aside
        let worn = if shore { 0.0 } else { smooth(0.30, 0.12, (d - 0.8).abs()) * 0.75 };
        if !shore && r.f() > many * (1.0 - worn) {
            return None;
        }
        let small = [0.007, 0.012, 0.05][layer];
        out.scale = if shore {
            mix([0.02, 0.04, 0.08][layer], [0.10, 0.20, 0.36][layer], r.f().powi(3))
        } else {
            mix(small, small * 4.0, r.f().powi(4))
        };
        out.pos = vec3(at.x, land.height(at) - out.scale * r.range(0.1, 0.4), at.y);
        out.lean = vec2(r.s(), r.s()) * 0.3;
        out.give = 0.0;
        // the stream brings stones of many kinds from the mountain, few as pale as those on the track
        let tone = if shore { mix(0.34, 0.95, r.f().powf(1.6)) } else { r.range(0.75, 1.25) };
        out.tint = vec3(1.0, r.range(0.95, 1.0), r.range(0.84, 0.98)) * tone;
        let list = &p.pebbles[(shore && r.f() < 0.6 || r.f() < 0.15) as usize];
        return Some((list[r.below(list.len())], out));
    }
    // trodden down where the bicycle stands
    high *= mix(0.25, 1.0, smooth(0.8, 1.7, at.distance(land.rest)));
    if luck > chance {
        return None;
    }
    if land.water(at).is_some_and(|w| w > 0.05) {
        return None;
    }
    let y = land.height(at);
    out.pos = vec3(at.x, y - 0.012, at.y);
    let dry = (c.dry + 0.34 * fbm2(at / 5.0, 3, 52) + 0.22 * r.s()).clamp(0.0, 1.0);
    // some greens are yellower than others
    let warm = (0.5 + 0.35 * fbm2(at / 9.0, 2, 53) + 0.25 * r.s()).clamp(0.0, 1.0);
    let light = r.range(0.82, 1.16);
    out.tint = vec3(mix(0.80, 1.28, warm), 1.0, mix(1.10, 0.72, warm)) * light;
    out.dry = dry;
    let any = |list: &[u16], r: &mut Rng| list[r.below(list.len())];
    let far = layer.saturating_sub(1).min(2);
    let what = r.f();

    // wheat, sown so that little else comes up
    if r.f() < smooth(0.15, 0.55, c.wheat) && d > 2.6 {
        out.scale = (high / 0.62).clamp(0.55, 1.05) * r.range(0.94, 1.06);
        out.dry = (c.dry * 1.1 + 0.12 * r.s() + 0.1 * fbm2(at / 12.0, 2, 54)).clamp(0.0, 1.0);
        out.tint = Vec3::splat(light);
        out.give = 0.55;
        if what < c.poppies * 0.3 && layer < 2 {
            out.stretch = 1.2;
            out.scale = 1.05;
            return Some((any(&p.poppies, r), out));
        }
        return Some((any(&p.wheat[far], r), out));
    }

    let tall = smooth(0.10, 0.45, high);
    let bloom = 0.5 + 0.5 * fbm2(at / 3.1, 3, 55);
    // where the spray reaches there are buttercups instead of poppies
    let damp = smooth(95.0, 62.0, at.distance(vec2(POOL.x, POOL.z)));
    let red = c.poppies * smooth(0.38, 0.66, bloom) * (1.0 - damp);
    let other = 0.5 + 0.5 * fbm2(at / 4.3 + 7.7, 3, 56);
    let white = c.daisies * smooth(0.40, 0.70, other);
    out.lean = vec2(r.s(), r.s()) * 0.05;
    if layer >= 2 && d > 2.9 {
        let k = layer - 2;
        let mut bunch = |j: usize, dry: f32, h: f32| {
            out.dry = dry;
            out.tint = Vec3::splat(light);
            out.scale = r.range(0.85, 1.1);
            out.stretch = (h / 0.55).clamp(0.2, 1.4);
            Some((p.bunches[j][k], out))
        };
        if what < red * 0.80 {
            return bunch(0, 0.0, high.max(0.3));
        }
        if what < red * 0.80 + white * 0.22 {
            return bunch(if bloom < 0.5 { 1 } else { 2 }, 0.0, high.max(0.12));
        }
        if what > 1.0 - 0.22 * tall {
            return bunch(3, dry, high);
        }
    } else if layer < 2 && d > 1.7 {
        let mut from = 0.0;
        let mut pick = |share: f32| {
            from += share;
            what < from
        };
        // height of a flower over the grass it stands in
        let over = |tall: f32| (high * 1.25 / tall).clamp(0.22, 1.25);
        out.scale = r.range(0.85, 1.12);
        if pick(red * 0.36) {
            out.stretch = over(0.52).max(0.55);
            (out.tint, out.dry) = (vec3(r.range(0.85, 1.05), r.range(0.8, 1.1), 1.0) * r.range(0.9, 1.05), 0.1);
            return Some((any(&p.poppies, r), out));
        }
        if pick(white * 0.055) {
            out.stretch = over(0.40);
            (out.tint, out.dry) = (Vec3::ONE, 0.0);
            return Some((any(&p.daisies, r), out));
        }
        if pick(white * 0.030 * tall) {
            out.stretch = over(0.70);
            (out.tint, out.dry) = (Vec3::ONE, 0.15);
            return Some((any(&p.umbels, r), out));
        }
        if pick(c.daisies * 0.050 * smooth(0.45, 0.7, 1.0 - other) + 0.17 * damp * smooth(0.36, 0.62, bloom)) {
            out.stretch = over(0.30);
            (out.tint, out.dry) = (Vec3::ONE, 0.0);
            return Some((any(&p.buttercups, r), out));
        }
        if pick(red * 0.030) {
            out.stretch = over(0.50);
            (out.tint, out.dry) = (Vec3::ONE, 0.1);
            return Some((any(&p.cornflowers, r), out));
        }
        if pick(0.060 * tall) {
            out.stretch = over(0.72).clamp(0.5, 1.25);
            out.dry = (dry + 0.25).min(1.0);
            return Some((any(&p.oats, r), out));
        }
        if pick(0.075 * tall) {
            out.stretch = over(0.60).clamp(0.5, 1.25);
            return Some((any(&p.brome, r), out));
        }
        if pick(0.050) {
            out.scale *= mix(0.45, 1.0, tall);
            out.dry = dry * 0.35;
            return Some((any(&p.weeds, r), out));
        }
        out.scale = 1.0;
    }
    // everything else is grass; tall ones have some shorter ones below them
    if layer < 2 && r.f() < 0.35 {
        high *= r.range(0.45, 0.8);
    }
    let k = if high < 0.19 {
        0
    } else if high < 0.46 {
        1
    } else {
        2
    };
    out.scale = (high / TALL[k]).clamp(0.35, 1.5);
    Some((any(&p.grass[k][far], r), out))
}
