//! The clocks at both ends of the station. As they are drawn it is twelve minutes to one, until somebody tells the time.
use crate::{builder::Frame, grove::Table, math::*};

/// Where the hands turn, seen from the middle of the clock, and how far they reach: the short one and the long one.
pub const HUB: V3 = [0.0, 0.0, 0.7];
const REACH: P2 = [1.6, 2.5];

pub struct Clocks {
    /// The strokes in the table that are hands, each with its clock.
    hands: Vec<(Frame, usize)>,
    minute: Option<i64>,
}
impl Clocks {
    pub fn new(clocks: &[Frame], table: &mut Table) -> Self {
        let hands =
            |f: &Frame| table.strokes_from(f.at(HUB[0], HUB[1], HUB[2]), REACH[1]).into_iter().map(|row| (*f, row)).collect::<Vec<_>>();
        Clocks { hands: clocks.iter().flat_map(hands).collect(), minute: None }
    }
    /// Sets them to an hour from 0 to 24. Gives the strokes that have moved, and where they end now.
    pub fn show(&mut self, hour: f64) -> Vec<(usize, V3)> {
        let minute = (hour * 60.0).floor() as i64;
        if self.minute.replace(minute) == Some(minute) {
            return vec![];
        }
        let turned = |i: usize| (minute as f64 / [720.0, 60.0][i] * TAU).sin_cos();
        let end = |(n, (f, row)): (usize, &(Frame, usize))| {
            let (i, (s, c)) = (n % 2, turned(n % 2));
            (*row, f.at(s * REACH[i], c * REACH[i], HUB[2]))
        };
        self.hands.iter().enumerate().map(end).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::Site;

    #[test]
    fn they_tell_the_time() {
        let site = Site::new(7);
        let mut clocks = Clocks::new(&site.clocks, &mut Table::new(&site.b.plots, &site.b.r));
        assert_eq!(clocks.hands.len(), 4, "two clocks with two hands each");
        let three = clocks.show(15.004);
        for ((f, _), ends) in clocks.hands.iter().step_by(2).zip(three.chunks(2)) {
            assert!(dist(ends[0].1, f.at(REACH[0], 0.0, HUB[2])) < 1e-6, "the short hand points to three");
            assert!(dist(ends[1].1, f.at(0.0, REACH[1], HUB[2])) < 1e-6, "the long hand points to twelve");
        }
        assert!(clocks.show(15.01).is_empty(), "nothing moves within a minute");
        assert_eq!(clocks.show(15.02).len(), 4);
    }
}
