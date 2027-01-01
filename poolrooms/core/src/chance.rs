//! Chance that falls the same way every time for the same place, so that the maze is still there when one comes back.

#[derive(Clone, Debug)]
pub struct Chance(u64);

/// Stirs a number until nothing of it is left to see.
fn stir(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Chance {
    /// `what`: any numbers that say what is being decided, and where.
    pub fn at(seed: u64, what: &[i32]) -> Self {
        let mix = |h: u64, w: &i32| {
            stir(h.wrapping_add(0x9e37_79b9_7f4a_7c15) ^ (*w as u32 as u64).wrapping_mul(0xd6e8_feb8_6659_fd93))
        };
        Self(what.iter().fold(stir(seed ^ 0x5851_f42d_4c95_7f2d), mix))
    }

    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        stir(self.0)
    }

    /// From 0 up to 1.
    pub fn unit(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }

    /// A whole number from `a` to `b`, both of them possible.
    pub fn whole(&mut self, a: i32, b: i32) -> i32 {
        a + (self.unit() * f64::from((b - a).max(0) + 1)) as i32
    }

    /// True so many times out of one.
    pub fn yes(&mut self, often: f64) -> bool {
        self.unit() < often
    }

    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.unit() * of.len() as f64) as usize]
    }

    /// Picks one of several, each as likely as its number says next to the others.
    pub fn weigh<T: Copy>(&mut self, of: &[(T, f64)]) -> T {
        let mut left = self.unit() * of.iter().map(|o| o.1).sum::<f64>();
        for (one, weight) in of {
            left -= weight;
            if left < 0. {
                return *one;
            }
        }
        of.iter().rev().find(|o| o.1 > 0.).unwrap_or(&of[0]).0
    }

    pub fn shuffle<T>(&mut self, all: &mut [T]) {
        for i in (1..all.len()).rev() {
            all.swap(i, (self.unit() * (i + 1) as f64) as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_place_gets_the_same() {
        let draw = |seed, what: &[i32]| Chance::at(seed, what).bits();
        assert_eq!(draw(1, &[2, -3]), draw(1, &[2, -3]));
        assert_ne!(draw(1, &[2, -3]), draw(1, &[-3, 2]));
        assert_ne!(draw(1, &[2, -3]), draw(2, &[2, -3]));
        let mut c = Chance::at(5, &[]);
        let mean = (0..10_000).map(|_| c.unit()).sum::<f64>() / 1e4;
        assert!((mean - 0.5).abs() < 0.02, "{mean}");
        let sixes = (0..6_000).filter(|_| c.whole(1, 6) == 6).count();
        assert!((800..1200).contains(&sixes), "{sixes}");
        assert!((0..1000).all(|_| c.weigh(&[(0, 0.), (1, 1.), (2, 0.)]) == 1));
    }
}
