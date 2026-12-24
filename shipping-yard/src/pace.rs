//! Keeps the picture smooth on whatever card it meets: trades internal
//! resolution and foliage detail first, then the quality tier.

/// Internal resolution steps, and the share of foliage detail kept at each:
/// resolution alone does not help a card that is short on geometry.
const SCALES: [f32; 7] = [0.42, 0.5, 0.58, 0.67, 0.77, 0.88, 1.0];
const TRIM: [f32; 7] = [0.55, 0.64, 0.74, 0.84, 0.93, 1.0, 1.0];
const TOP: usize = SCALES.len() - 1;
/// Lowest step worth using in each tier before the next tier down looks better.
const LEAST: [usize; 3] = [0, 2, 3];
/// Step to begin with in each tier.
const FIRST: [usize; 3] = [3, 4, 5];
/// Calm frames before a step up, before one that may fail again, and before a richer tier.
const SOON: u32 = 150;
const LATER: u32 = 3000;
const LONG: u32 = 1200;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    None,
    /// Another resolution and share of detail.
    Step,
    /// Another tier as well.
    Tier,
}

pub struct Pace {
    pub tier: usize,
    /// Choose the tier too, not only the step within it.
    auto: bool,
    /// Richest tier to try.
    best: usize,
    /// Tier and step the automatic choice had come to when the visitor last chose.
    found: (usize, usize),
    step: usize,
    /// Smoothed time between frames.
    pub frame_ms: f32,
    /// Frames to wait before judging again.
    settle: u32,
    /// Frames with time to spare, and how many it takes to step up.
    calm: u32,
    wait: u32,
    /// Frames since the last step up, and since the last richer tier.
    raised: u32,
    richer: u32,
}

impl Pace {
    /// `guess` is the tier this card should manage, `pick` the visitor's choice if there is one.
    pub fn new(guess: usize, pick: Option<usize>) -> Self {
        let tier = pick.unwrap_or(guess);
        Self {
            tier,
            auto: pick.is_none(),
            best: guess,
            found: (guess, FIRST[guess]),
            step: FIRST[tier],
            frame_ms: 16.0,
            settle: 60,
            calm: 0,
            wait: SOON,
            raised: 9999,
            richer: 9999,
        }
    }
    /// The visitor chose a tier, or left it to the card again.
    pub fn choose(&mut self, guess: usize, pick: Option<usize>) {
        if self.auto {
            self.found = (self.tier, self.step);
        }
        (self.tier, self.step) = pick.map_or(self.found, |t| (t, self.step.max(LEAST[t])));
        (self.auto, self.best) = (pick.is_none(), guess);
        (self.calm, self.wait) = (0, SOON);
        self.rest(45);
    }
    /// Share of the canvas resolution to draw at.
    pub fn scale(&self) -> f32 {
        SCALES[self.step]
    }
    /// Share of the tier's foliage detail to keep.
    pub fn trim(&self) -> f32 {
        TRIM[self.step]
    }
    /// Leave the next few frames out of the reckoning.
    pub fn rest(&mut self, frames: u32) {
        self.settle = self.settle.max(frames);
    }

    /// Before anything is shown: the first pictures took `ms` each.
    /// Returns true if a lower tier should have a try.
    pub fn too_slow(&mut self, ms: f32) -> bool {
        let slow = self.auto && self.tier > 0 && ms > 30.0;
        self.tier -= slow as usize;
        slow
    }
    /// Pick the first step from that time.
    pub fn open(&mut self, ms: f32) {
        let (least, now) = (LEAST[self.tier], self.scale());
        let fits = |s: &usize| ms * (SCALES[*s] / now).powi(2) < 13.0;
        self.step = (least..=TOP - (self.tier == 0) as usize).rev().find(fits).unwrap_or(least);
    }

    /// Judge another frame: `ms` since the last one, and how long the card
    /// needs for one, where that can be told.
    pub fn judge(&mut self, ms: f32, card: Option<f32>) -> Change {
        self.frame_ms += (ms.min(120.0) - self.frame_ms) * 0.08;
        self.raised = self.raised.saturating_add(1);
        self.richer = self.richer.saturating_add(1);
        if self.settle > 0 {
            self.settle -= 1;
            return Change::None;
        }
        let was = self.tier;
        let least = if self.auto { LEAST[was] } else { 0 };
        if self.frame_ms > 21.5 && card.is_none_or(|c| c > 12.0) {
            self.calm = 0;
            if self.raised < 400 {
                self.wait = LATER; // the last step up was one too many
            }
            if self.step > least {
                self.step = self.step.saturating_sub(if self.frame_ms > 40.0 { 2 } else { 1 }).max(least);
            } else if self.auto && was > 0 {
                if self.richer < 2 * LONG {
                    self.best = was - 1; // tried and found too much
                }
                (self.tier, self.step) = (was - 1, 3);
            } else {
                return Change::None;
            }
        } else if self.frame_ms < card.map_or(17.6, |_| 21.2) && card.is_none_or(|c| c < 9.5) {
            // a card known to be idle is on time at 48 pictures a second, too
            self.calm += 1;
            if self.step < TOP && self.calm >= self.wait {
                self.step += 1;
            } else if self.step == TOP
                && self.auto
                && was < self.best
                && self.calm >= LONG
                && card.is_some_and(|c| c < 5.0)
            {
                (self.tier, self.step, self.richer) = (was + 1, LEAST[was + 1] + 1, 0);
            } else {
                return Change::None;
            }
            (self.calm, self.wait, self.raised) = (0, SOON, 0);
        } else {
            self.calm = self.calm.saturating_sub(1);
            return Change::None;
        }
        self.rest(30);
        if self.tier == was { Change::Step } else { Change::Tier }
    }
}

/// Rough guess at the tier for a card, from what the browser or driver calls it.
pub fn guess(card: &str, small: bool) -> usize {
    let card = card.to_lowercase();
    let has = |s: &[&str]| s.iter().any(|k| card.contains(k));
    if small
        || has(&[
            "swiftshader",
            "llvmpipe",
            "adreno",
            "mali",
            "powervr",
            "xclipse",
            "qualcomm",
            "arm",
            "img-tec",
            "imagination",
            "samsung",
        ])
    {
        0
    } else if has(&["intel", "gen-", "xe", "gcn", "kepler", "maxwell"]) {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run on a pretend card that needs `cost` ms for tier 2 at full resolution.
    fn run(p: &mut Pace, cost: f32, secs: f32, tells: bool) -> usize {
        run_at(p, cost, secs, tells, 60.0)
    }
    fn run_at(p: &mut Pace, cost: f32, secs: f32, tells: bool, hz: f32) -> usize {
        let (mut t, mut changes) = (0.0, 0);
        let beat = 1000.0 / hz;
        while t < secs * 1000.0 {
            let work = cost * [0.25, 0.5, 1.0][p.tier] * p.scale().powi(2).max(0.2);
            let ms = (work / beat).ceil().max(1.0) * beat;
            changes += (p.judge(ms, tells.then_some(work)) != Change::None) as usize;
            t += ms;
        }
        changes
    }

    #[test]
    fn a_fast_card_ends_at_full_quality() {
        let mut p = Pace::new(2, None);
        run(&mut p, 4.0, 60.0, true);
        assert_eq!((p.tier, p.step), (2, TOP));
    }

    #[test]
    fn a_slow_card_settles_and_stays() {
        for (cost, tells) in [(60.0, true), (45.0, true), (28.0, true), (60.0, false), (28.0, false)] {
            let mut p = Pace::new(2, None);
            run(&mut p, cost, 60.0, tells);
            let late = run(&mut p, cost, 120.0, tells);
            assert!(late <= 6, "cost {cost}: {late} changes in two minutes");
            assert!(p.frame_ms < 21.5, "cost {cost}: {} ms at tier {} step {}", p.frame_ms, p.tier, p.step);
        }
    }

    #[test]
    fn a_passing_burden_does_not_lower_the_tier_for_good() {
        let mut p = Pace::new(2, None);
        run(&mut p, 90.0, 10.0, true);
        assert!(p.tier < 2);
        run(&mut p, 4.0, 90.0, true);
        assert_eq!((p.tier, p.step), (2, TOP));
    }

    #[test]
    fn nor_does_one_soon_after_a_step_up() {
        let mut p = Pace::new(2, None);
        run(&mut p, 4.0, 20.0, true);
        run(&mut p, 40.0, 6.0, true);
        run(&mut p, 4.0, 90.0, true);
        assert_eq!((p.tier, p.step), (2, TOP));
    }

    #[test]
    fn slower_screens_recover_as_well() {
        for hz in [48.0, 50.0, 144.0] {
            let mut p = Pace::new(2, None);
            run_at(&mut p, 90.0, 10.0, true, hz);
            run_at(&mut p, 4.0, 90.0, true, hz);
            assert_eq!((p.tier, p.step), (2, TOP), "at {hz} Hz");
        }
    }

    #[test]
    fn auto_goes_back_to_where_it_stood() {
        let mut p = Pace::new(2, None);
        run(&mut p, 90.0, 30.0, true);
        let found = (p.tier, p.step);
        assert!(found.0 < 2);
        for pick in [2, 0] {
            p.choose(2, Some(pick));
            run(&mut p, 90.0, 20.0, true);
            p.choose(2, None);
            assert_eq!((p.tier, p.step), found);
        }
    }

    #[test]
    fn a_chosen_tier_is_kept() {
        let mut p = Pace::new(2, Some(1));
        run(&mut p, 200.0, 20.0, true);
        assert_eq!((p.tier, p.step), (1, 0));
        run(&mut p, 1.0, 90.0, true);
        assert_eq!((p.tier, p.step), (1, TOP));
    }
}
