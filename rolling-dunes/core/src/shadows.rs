//! Keeps the shadows of the land up to date while the sun or the moon goes over it, a little work in every frame.

use crate::land::{Land, Sweep};
use crate::work::Work;

/// The lamp is a disc, and so the edge of a shadow is soft. This is how much lower than its middle the light goes that the
/// first grains lose, for each meter. `common.wgsl` has the same number.
const DISC: f32 = 0.012;

/// How much that light sinks for each meter.
fn sinks(lamp: [f32; 3]) -> f32 {
    let middle = lamp[2].max(0.004) / lamp[0].hypot(lamp[1]).max(1e-4);
    (middle - DISC).max(middle * 0.3)
}

/// The shade on one square of a land. The one around it must have been done before.
pub async fn shade(land: &Land, k: usize, l: [f32; 3], wider: Option<&Sweep>, work: &mut Work) -> Sweep {
    land.swept(k, [-l[0], -l[1]], sinks(l), wider, work).await
}

#[derive(Default)]
pub struct Shadows {
    /// Where the lamp stood that they are made for.
    lamp: Option<[f32; 3]>,
    /// If some squares of the land are still to be done for it: the next one, and what was found for the one around it.
    rest: Option<(usize, Sweep)>,
}

impl Shadows {
    /// They are made for this lamp already.
    pub fn of(lamp: Option<[f32; 3]>) -> Self {
        Self { lamp, rest: None }
    }

    /// Does one square of the land if the lamp has moved, the widest first, or all of them at once if it has moved far.
    /// `done` gets each one's number and what was found.
    pub fn step(&mut self, land: &Land, lamp: [f32; 3], mut done: impl FnMut(usize, &Sweep)) {
        let off = self.lamp.map_or(9., |l| (0..3).map(|i| (l[i] - lamp[i]).abs()).fold(0., f32::max));
        let jump = off > 0.05;
        if jump {
            // what is half done is of no use any more
            self.rest = None;
        }
        if self.rest.is_none() {
            if off < 0.0015 {
                return;
            }
            self.lamp = Some(lamp);
        }
        let Some(l) = self.lamp else { return };
        loop {
            let (k, wider) = self.rest.take().map_or((0, None), |(k, s)| (k, Some(s)));
            let found = land.sweep(k, [-l[0], -l[1]], sinks(l), wider.as_ref());
            done(k, &found);
            if k + 1 == land.levels.len() {
                return;
            }
            self.rest = Some((k + 1, found));
            if !jump {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{Level, Skin, N};

    /// Three squares, one in the other, with a wall across them.
    fn land() -> Land {
        let level = |cell: f32, corner: f32| Level {
            cell,
            corner: [corner; 2],
            heights: (0..N * N)
                .map(|i| if ((i % N) as f32 * cell + corner - 1900.).abs() < 6. { 30. } else { 0. })
                .collect(),
            skin: Skin::default(),
        };
        let levels = vec![level(4., 0.).into(), level(1., 1500.).into(), level(0.25, 1800.).into()];
        Land::new(levels, [].into(), [1., 0.])
    }

    /// Far from what casts it, a shadow ends little by little: there one sees more and more of the lamp (`lit` in
    /// `common.wgsl`).
    #[test]
    fn long_shadows_end_softly() {
        let land = land();
        let mut row = vec![];
        Shadows::default().step(&land, [-0.98, 0., 0.2], |k, s| {
            if k == 1 {
                let i = |x: usize| if s.turned { x * N + 500 } else { 500 * N + x };
                row = (0..N).map(|x| (s.over[i(x)], s.far[i(x)])).collect();
            }
        });
        let hidden = |(over, far): (f32, f32)| (over / (1.5 * DISC * far + 0.36 * 0.2)).clamp(0., 1.);
        // the wall is 30 m high and stands at 400: its shadow ends 147 m behind it
        let hidden: Vec<f32> = row.into_iter().map(hidden).collect();
        assert!(hidden[390] == 0. && hidden[420] == 1. && hidden[520] == 1. && hidden[600] == 0.);
        // where the middle of the lamp comes out, a third of the soft edge is still to come
        assert!((hidden[553] - 0.67).abs() < 0.1, "{}", hidden[553]);
        let soft = hidden[500..600].iter().filter(|h| (0.05..0.95).contains(*h)).count();
        assert!((8..20).contains(&soft), "{soft} m");
        let jump = hidden[500..600].windows(2).map(|w| (w[0] - w[1]).abs()).fold(0., f32::max);
        assert!(jump < 0.15, "all at once: {jump}");
    }

    /// The lamp creeps, jumps in the middle of the work and comes to rest, as when somebody plays with the clock.
    #[test]
    fn jumps_do_no_harm() {
        let land = land();
        let at = |turn: f32| [turn.cos() * 0.9, turn.sin() * 0.9, 0.436];
        for before in 0..4 {
            let mut shadows = Shadows::default();
            let mut last: [Option<Vec<f32>>; 3] = Default::default();
            let mut turn = 0.3;
            let mut step = |turn: f32| shadows.step(&land, at(turn), |k, s| last[k] = Some(s.over.clone()));
            step(turn);
            for _ in 0..before {
                turn += 0.004;
                step(turn);
            }
            turn += 1.2;
            step(turn);
            for _ in 0..4 {
                step(turn);
            }
            let l = at(turn);
            let mut wider = None;
            for (k, last) in last.iter().enumerate() {
                let s = land.sweep(k, [-l[0], -l[1]], sinks(l), wider.as_ref());
                assert!(last.as_ref() == Some(&s.over), "square {k} is not up to date after {before} small steps");
                wider = Some(s);
            }
        }
    }
}
