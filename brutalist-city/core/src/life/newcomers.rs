//! Who comes along: figures, clothes, pace, and people who belong together.

use super::Life;
use super::crowd::{Mate, Walker};
use crate::clips::Clip;
use crate::path::{Place, chunk, place};
use crate::people::dress;

/// The figure of an old man, who takes his time and does not drive.
pub(super) const ELDER: usize = 6;

impl Life {
    /// Somebody new who goes along the street, on one side of it and one way: 1 or -1.
    pub(super) fn newcomer(&mut self, side: f64, way: f64, z: f64) -> Walker {
        let wet = self.is_wet(z);
        let rng = &mut self.rng;
        let (r, luck) = (rng.unit(), rng.unit());
        let (who, clip, items) = dress(r, luck, wet, self.day.cold);
        // every other figure is a woman, a little shorter
        let size = rng.range(0.945, 1.045) * if who % 2 == 1 { 0.955 } else { 1. };
        let is_garden = |z| place(chunk(z)) == Place::Garden;
        let garden = is_garden(z) && is_garden(z + way * 70.) && rng.chance(0.45);
        let (seed, rank, lane) = (rng.unit(), rng.unit(), rng.unit());
        let pace = clip.stride().1 * size.sqrt() * rng.range(0.90, 1.10);
        let mut w = Walker {
            who,
            clip,
            items,
            size,
            seed,
            rank,
            luck,
            lane,
            garden,
            pace,
            speed: pace,
            phase: rng.unit(),
            ..Walker::new(side, way, z)
        };
        w.off = w.footway(z).favorite;
        w
    }

    /// Somebody new, and maybe whoever they are with.
    pub(super) fn passer_by(&mut self, side: f64, way: f64, z: f64, shown: f64) {
        let mut w = self.newcomer(side, way, z);
        w.shown = shown;
        if self.day.wet || !self.rng.chance(0.26) {
            self.crowd.add(w);
            return;
        }
        let (mate, beside) = self.companion(&mut w);
        let lead = self.crowd.add(w);
        let id = self.crowd.add(Walker { lead: Some(lead), ..mate });
        self.crowd[lead].mate = Some(Mate { id, beside });
    }

    /// Whoever belongs to `w`, one in five times a child, and how many meters to the side they walk. The two of them
    /// agree on a pace.
    fn companion(&mut self, w: &mut Walker) -> (Walker, f64) {
        let rng = &mut self.rng;
        let is_child = rng.chance(0.2);
        let (r, luck) = (rng.unit(), rng.unit());
        let mut mate = *w;
        (mate.who, mate.clip, mate.items) = dress(r, luck, self.day.wet, self.day.cold);
        if is_child {
            let figures: &[usize] = if self.day.cold { &[2, 7, 5] } else { &[2, 3, 4, 5, 4, 11] };
            (mate.who, mate.clip, mate.items) = (rng.pick(figures), Clip::Easy, 0);
        }
        mate.size = if is_child { rng.range(0.62, 0.80) } else { rng.range(0.93, 1.04) };
        (mate.seed, mate.phase) = (rng.unit(), rng.unit());
        let side = if rng.chance(0.5) { 1. } else { -1. };
        let beside = side * rng.range(0.56, 0.66);
        mate.off += beside;

        mate.join_in();
        w.join_in();
        if w.who == ELDER && !is_child {
            mate.clip = Clip::Old;
        }
        w.pace = w.pace.min(1.22) * if is_child { 0.86 } else { 1. };
        if w.clip == Clip::Old || mate.clip == Clip::Old {
            w.pace = w.pace.min(0.84);
        }
        (mate, beside)
    }
}

impl Walker {
    /// Nobody hurries or looks at their phone while they are with somebody.
    fn join_in(&mut self) {
        if matches!(self.clip, Clip::Phone | Clip::Brisk) {
            (self.clip, self.items) = (Clip::Walk, 0);
        }
    }
}
