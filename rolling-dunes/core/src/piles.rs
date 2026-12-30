//! Which rocks show the sand that has piled up beside them (`drifts.rs`). The graphics card has room for the pictures of a few,
//! and as the eye goes on others take their turn. The sand comes and goes bit by bit, or one would see it jump.

use crate::ahead::Gaze;
use crate::crowd::{middle, Crowd};

/// So many pictures there is room for. `PILES` in `beside.wgsl`.
pub const PILES: usize = 10;
/// So many should show at once. The room for the others is for those that are about to go.
const MANY: usize = 8;
/// How many seconds the sand beside a rock takes to come, or to go.
const CHANGE: f32 = 1.;
/// A rock out of the picture counts as if it were so many times farther away, one that comes into it as soon as the eye turns a
/// little as if it were so many times, and one whose sand shows already as if it were so much nearer, or two would take turns.
const ASIDE: f32 = 2.5;
const BESIDE: f32 = 1.7;
const STAYS: f32 = 0.85;

/// The sand beside a rock of a certain kind, and how much of it has come, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Pile {
    pub rock: usize,
    pub kind: usize,
    pub come: f32,
}

#[derive(Default)]
pub struct Piles(pub [Option<Pile>; PILES]);

impl Piles {
    fn shows(&self, (rock, kind): (usize, usize)) -> bool {
        self.0.iter().flatten().any(|p| (p.rock, p.kind) == (rock, kind))
    }

    /// Which should show for an eye there, the one that matters most first.
    pub fn right(&self, crowd: &Crowd, gaze: &Gaze) -> Vec<(usize, usize)> {
        let some = crowd.close.iter().filter_map(|&i| {
            let r = &crowd.rocks[i];
            // what lies all in the sand has nothing beside it
            let (kind, _) = r.piled().filter(|_| r.from[0] < r.to[0])?;
            let (middle, half) = middle(r.from, r.to);
            // the sand reaches farther than the rock
            let aside = match [4., 15. + 0.25 * r.away].map(|near| gaze.catches(middle, half, near)) {
                [true, _] => 1.,
                [_, true] => BESIDE,
                _ => ASIDE,
            };
            let stays = self.0.iter().flatten().any(|p| p.rock == i);
            Some((r.away * aside * if stays { STAYS } else { 1. }, (i, *kind)))
        });
        let mut some: Vec<_> = some.collect();
        some.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        some.into_iter().map(|s| s.1).take(MANY).collect()
    }

    /// Goes on for `dt` seconds toward those that are `right`, or to the end of that if the eye `leaps`. Returns for which of them
    /// the graphics card needs another picture: mostly one at a time.
    pub fn go_on(&mut self, right: &[(usize, usize)], dt: f32, leaps: bool) -> Vec<usize> {
        if leaps {
            self.0.iter_mut().for_each(|p| *p = p.filter(|p| right.contains(&(p.rock, p.kind))));
        }
        let mut new = vec![];
        for &(rock, kind) in right {
            if self.shows((rock, kind)) {
                continue;
            }
            let Some(k) = self.0.iter().position(Option::is_none) else { break };
            self.0[k] = Some(Pile { rock, kind, come: 0. });
            new.push(k);
            if !leaps {
                break;
            }
        }
        let by = if leaps { 1. } else { dt / CHANGE };
        // the sand beside a rock stays as it was until there is room for that of its new kind
        let waits: Vec<usize> = right.iter().filter(|r| !self.shows(**r)).map(|r| r.0).collect();
        for pile in &mut self.0 {
            let Some(p) = pile else { continue };
            let stays = right.contains(&(p.rock, p.kind)) || waits.contains(&p.rock);
            p.come = (p.come + if stays { by } else { -by }).clamp(0., 1.);
            if p.come == 0. && !stays {
                *pile = None;
            }
        }
        new
    }

    /// How much of each shows. That begins and ends slowly.
    pub fn come(&self) -> [f32; PILES] {
        self.0.map(|p| p.map_or(0., |p| p.come * p.come * (3. - 2. * p.come)))
    }

    /// How many the graphics card has to look at, to find all that show.
    pub fn many(&self) -> usize {
        self.0.iter().rposition(Option::is_some).map_or(0, |k| k + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rocks::Dice;

    const STEP: f32 = 1. / 60.;

    fn much(piles: &Piles, rock: usize) -> f32 {
        let of = |(p, come): (&Option<Pile>, f32)| p.filter(|p| p.rock == rock).map_or(0., |_| come);
        piles.0.iter().zip(piles.come()).map(of).sum()
    }

    /// Whatever should show, sand never comes or goes by more than a little from one picture to the next. In the end all of that
    /// is there, and nothing else.
    #[test]
    fn sand_never_jumps() {
        let (mut piles, mut dice) = (Piles::default(), Dice::new(7));
        let mut right: Vec<(usize, usize)> = (0..MANY).map(|i| (i, 1)).collect();
        assert_eq!(piles.go_on(&right, 0., true).len(), MANY);
        let mut new = 0;
        for i in 0..20_000 {
            // for some seconds much changes, then nothing
            if i % 600 < 400 && dice.roll() < 0.1 {
                let at = (dice.roll() * MANY as f32) as usize % MANY;
                if dice.roll() < 0.4 {
                    right[at].1 ^= 1;
                } else {
                    let rock = (dice.roll() * 30.) as usize;
                    if right.iter().all(|r| r.0 != rock) {
                        right[at] = (rock, 1);
                    }
                }
            }
            let before: Vec<f32> = (0..30).map(|rock| much(&piles, rock)).collect();
            let some = piles.go_on(&right, STEP, false);
            assert!(some.len() <= 1);
            new += some.len();
            for (rock, was) in before.iter().enumerate() {
                // two kinds of one may go at once, and in the middle each of them goes 1.5 times as fast as in the mean
                assert!((much(&piles, rock) - was).abs() < 3.1 * STEP / CHANGE, "{was} -> {}", much(&piles, rock));
            }
            if i % 600 == 599 {
                let mut there: Vec<_> = piles.0.iter().flatten().map(|p| (p.rock, p.kind)).collect();
                let mut all = right.clone();
                there.sort_unstable();
                all.sort_unstable();
                assert_eq!(there, all);
                assert!(piles.0.iter().flatten().all(|p| p.come == 1.));
            }
        }
        println!("{new} pictures for the graphics card");
        assert!(new > 500);
    }

    /// A rock that changes over into another kind keeps its sand meanwhile, also if there is no room for another picture yet.
    #[test]
    fn sand_stays_while_a_rock_changes() {
        let mut piles = Piles::default();
        let right: Vec<(usize, usize)> = (0..MANY).map(|i| (i, 1)).collect();
        piles.go_on(&right, 0., true);
        let finer: Vec<(usize, usize)> = (0..MANY).map(|i| (i, 0)).collect();
        let mut long = 0;
        while (0..MANY).any(|i| !piles.shows((i, 0))) || piles.0.iter().flatten().any(|p| p.come < 1.) {
            piles.go_on(&finer, STEP, false);
            for rock in 0..MANY {
                assert!((much(&piles, rock) - 1.).abs() < 1e-3, "{}", much(&piles, rock));
            }
            long += 1;
        }
        // so many at a time as there is room for besides those that show
        assert!((long as f32) * STEP < (MANY.div_ceil(PILES - MANY) as f32 + 0.5) * CHANGE);
    }
}
