//! Keeps the picture smooth on whatever card it meets: trades resolution and
//! small detail first, then the quality tier.

/// Resolution steps, along an edge, and the share of small detail kept at each:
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
    /// Another resolution and share of small detail.
    Step,
    /// Another tier as well.
    Tier,
}

#[derive(Clone, Debug)]
pub struct Pace {
    /// 0 light, 1 medium, 2 full.
    pub tier: usize,
    /// Time for a frame to aim for, in milliseconds.
    beat: f32,
    /// The resolution that the visitor chose, if it is to stay the same.
    fixed: Option<f32>,
    /// Choose the tier too, not only the step within it.
    auto: bool,
    /// Richest tier to try.
    best: usize,
    /// Tier and step the automatic choice had come to when the visitor last chose.
    found: (usize, usize),
    step: usize,
    /// Tier, step and time between frames before the first of the latest steps down.
    before: Option<(usize, usize, f32)>,
    /// The time between frames that fewer pixels have not changed: something else sets it, such as a browser that saves power.
    held: f32,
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
            beat: 1000.0 / 60.0,
            fixed: None,
            auto: pick.is_none(),
            best: guess,
            found: (guess, FIRST[guess]),
            step: FIRST[tier],
            before: None,
            held: 0.0,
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
        (self.calm, self.wait, self.before, self.held) = (0, SOON, None, 0.0);
        self.rest(45);
    }
    /// The frame rate to aim for.
    pub fn aim(&mut self, fps: f32) {
        let beat = 1000.0 / fps.clamp(10.0, 360.0);
        if (beat - self.beat).abs() > 0.05 * self.beat {
            (self.calm, self.wait, self.frame_ms, self.before, self.held) = (0, SOON, beat, None, 0.0);
            self.rest(45);
        }
        self.beat = beat;
    }
    /// Draw at this share of the full resolution whatever happens, or as the card manages. Returns whether that is new.
    pub fn fix(&mut self, share: Option<f32>) -> bool {
        let share = share.map(|s| s.clamp(0.25, 1.0));
        let new = share != self.fixed;
        if new {
            self.fixed = share;
            (self.calm, self.before, self.held) = (0, None, 0.0);
            self.rest(45);
        }
        new
    }
    /// The share of the full resolution that was chosen, if any.
    pub fn fixed(&self) -> Option<f32> {
        self.fixed
    }
    /// Share of the full resolution to draw at, along an edge.
    pub fn scale(&self) -> f32 {
        self.fixed.unwrap_or(SCALES[self.step])
    }
    /// Share of the tier's small detail to keep.
    pub fn trim(&self) -> f32 {
        if self.fixed.is_some() { 1.0 } else { TRIM[self.step] }
    }
    /// Leave the next few frames out of the reckoning.
    pub fn rest(&mut self, frames: u32) {
        self.settle = self.settle.max(frames);
    }

    /// Before anything is shown: the first pictures took `ms` each.
    /// Returns true if a lower tier should have a try.
    pub fn too_slow(&mut self, ms: f32) -> bool {
        let slow = self.auto && self.tier > 0 && ms > 1.8 * self.beat;
        self.tier -= slow as usize;
        slow
    }
    /// Pick the first step from that time.
    pub fn open(&mut self, ms: f32) {
        let (least, now) = (LEAST[self.tier], SCALES[self.step]);
        let fits = |s: &usize| ms * (SCALES[*s] / now).powi(2) < 0.78 * self.beat;
        self.step = (least..=TOP - (self.tier == 0) as usize).rev().find(fits).unwrap_or(least);
    }

    /// Judge another frame: `ms` since the last one, and how long the card
    /// needs for one, where that can be told.
    pub fn judge(&mut self, ms: f32, card: Option<f32>) -> Change {
        let beat = self.beat;
        self.frame_ms += (ms.min(7.2 * beat) - self.frame_ms) * 0.08;
        self.raised = self.raised.saturating_add(1);
        self.richer = self.richer.saturating_add(1);
        if self.settle > 0 {
            self.settle -= 1;
            return Change::None;
        }
        if self.frame_ms < 0.8 * self.held {
            self.held = 0.0;
        }
        let was = self.tier;
        let (least, top) = match self.fixed {
            Some(_) => (self.step, self.step),
            None => (if self.auto { LEAST[was] } else { 0 }, TOP),
        };
        if self.frame_ms > (1.29 * beat).max(1.25 * self.held) && card.is_none_or(|c| c > 0.72 * beat) {
            self.calm = 0;
            let (tier, step, ms) = *self.before.get_or_insert((was, self.step, self.frame_ms));
            if card.is_none() && self.step == least && (was == 0 || !self.auto) && self.frame_ms > 0.9 * ms {
                // all of it was in vain, so it may as well look good
                (self.held, self.before) = (self.frame_ms, None);
                if (tier, step) == (was, self.step) {
                    return Change::None;
                }
                (self.tier, self.step) = (tier, step);
                self.best = self.best.max(tier); // it was not this tier that was too much
                self.rest(30);
                return if tier == was { Change::Step } else { Change::Tier };
            }
            if self.raised < 400 {
                self.wait = LATER; // the last step up was one too many
            }
            if self.step > least {
                self.step = self.step.saturating_sub(if self.frame_ms > 2.4 * beat { 2 } else { 1 }).max(least);
            } else if self.auto && was > 0 {
                if self.richer < 2 * LONG {
                    self.best = was - 1; // tried and found too much
                }
                (self.tier, self.step) = (was - 1, 3);
            } else {
                return Change::None;
            }
        } else if self.frame_ms < card.map_or(1.056, |_| 1.272) * beat && card.is_none_or(|c| c < 0.57 * beat) {
            // a card known to be idle is on time on a screen that shows 48 pictures a second, too
            self.calm += 1;
            self.before = None;
            if self.step < top && self.calm >= self.wait {
                self.step += 1;
            } else if self.step >= top
                && self.auto
                && was < self.best
                && self.calm >= LONG
                && card.is_none_or(|c| c < 0.3 * beat)
            {
                // where nobody can tell how busy the card is, only trying shows whether it manages; if it does not, `best` remembers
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

/// Share of the small detail to keep where somebody else has chosen this share of the resolution: resolution alone does not help
/// a card that is short on geometry.
pub fn detail(share: f32) -> f32 {
    let at = SCALES.iter().rposition(|s| *s <= share).unwrap_or(0).min(TOP - 1);
    let on = (share - SCALES[at]) / (SCALES[at + 1] - SCALES[at]);
    TRIM[at] + (TRIM[at + 1] - TRIM[at]) * on.clamp(0.0, 1.0)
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

    #[test]
    fn detail_goes_with_the_share() {
        for i in 0..SCALES.len() {
            assert!((detail(SCALES[i]) - TRIM[i]).abs() < 1e-5);
        }
        assert_eq!((detail(0.1), detail(1.0), detail(2.0)), (TRIM[0], 1.0, 1.0));
    }

    /// Run on a pretend card that needs `cost` ms for tier 2 at full resolution.
    fn run(p: &mut Pace, cost: f32, secs: f32, tells: bool) -> usize {
        run_at(p, cost, secs, tells, 60.0)
    }
    fn run_at(p: &mut Pace, cost: f32, secs: f32, tells: bool, hz: f32) -> usize {
        let (mut t, mut changes) = (0.0, 0);
        let beat = 1000.0 / hz;
        while t < secs * 1000.0 {
            let work = cost * [0.25, 0.5, 1.0][p.tier] * p.scale().powi(2).max(0.2);
            // the page leaves out pictures of the screen to draw no more often than it was asked to
            let least = (p.beat / beat).floor().max(1.0);
            let ms = (work / beat).ceil().max(least) * beat;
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
        for tells in [true, false] {
            let mut p = Pace::new(2, None);
            run(&mut p, 90.0, 10.0, tells);
            assert!(p.tier < 2);
            run(&mut p, 4.0, 90.0, tells);
            assert_eq!((p.tier, p.step), (2, TOP), "the card tells: {tells}");
        }
    }

    #[test]
    fn a_card_that_does_not_tell_gets_one_try_at_a_richer_tier() {
        let mut p = Pace::new(2, None);
        run(&mut p, 45.0, 120.0, false);
        let found = p.tier;
        assert!(found < 2);
        for _ in 0..20 {
            run(&mut p, 45.0, 30.0, false);
            assert_eq!(p.tier, found);
        }
    }

    #[test]
    fn a_browser_that_holds_back_soon_after_a_richer_tier_is_not_held_against_it() {
        let mut p = Pace::new(2, None);
        run(&mut p, 90.0, 10.0, false);
        while p.tier < 2 {
            run(&mut p, 4.0, 1.0, false);
        }
        run_at(&mut p, 4.0, 60.0, false, 30.0);
        run(&mut p, 4.0, 60.0, false);
        run(&mut p, 90.0, 10.0, false);
        assert!(p.tier < 2);
        run(&mut p, 4.0, 90.0, false);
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
    fn fewer_frames_leave_time_for_more_pixels() {
        let mut at = [30.0, 60.0, 120.0].map(|fps| {
            let mut p = Pace::new(2, Some(2));
            p.aim(fps);
            run_at(&mut p, 24.0, 120.0, true, 120.0);
            assert!(p.frame_ms < 1.29 * 1000.0 / fps, "{} ms at {fps}", p.frame_ms);
            p.scale()
        });
        assert_eq!(at[0], 1.0);
        at.reverse();
        assert!(at.is_sorted_by(|a, b| a < b), "{at:?}");
    }

    #[test]
    fn a_chosen_resolution_is_kept() {
        let mut p = Pace::new(2, Some(2));
        assert!(p.fix(Some(0.77)) && !p.fix(Some(0.77)));
        run(&mut p, 200.0, 20.0, true);
        run(&mut p, 1.0, 90.0, true);
        assert_eq!((p.scale(), p.trim(), p.tier), (0.77, 1.0, 2));
        // the tier still follows the card if that is left to it
        let mut p = Pace::new(2, None);
        p.fix(Some(1.0));
        run(&mut p, 60.0, 30.0, true);
        assert_eq!((p.scale(), p.tier), (1.0, 0));
        assert!(p.fix(None));
        run(&mut p, 1.0, 120.0, true);
        assert_eq!((p.scale(), p.tier), (1.0, 2));
    }

    #[test]
    fn a_browser_that_holds_back_does_not_cost_pixels() {
        for pick in [None, Some(2)] {
            let mut p = Pace::new(2, pick);
            run_at(&mut p, 4.0, 60.0, false, 60.0);
            let best = (p.tier, p.step);
            run_at(&mut p, 4.0, 90.0, false, 30.0);
            assert_eq!((p.tier, p.step), best, "at 30 pictures a second, whatever is drawn");
            assert_eq!(run_at(&mut p, 4.0, 300.0, false, 30.0), 0, "and it is not tried again and again");
            // once it runs freely, a scene that is too much is noticed again
            run_at(&mut p, 4.0, 20.0, false, 60.0);
            run_at(&mut p, 40.0, 60.0, false, 60.0);
            assert!((p.tier, p.step) < best && p.frame_ms < 21.5, "{} ms", p.frame_ms);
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
