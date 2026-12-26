//! Marks in the sand that the wind smooths again: furrows of a finger, and sand that slides down where it lies too steep.

/// So many can there be.
pub const MOST: usize = 48;

#[derive(Default)]
pub struct Marks {
    /// Where, seconds since, and how wide. Less than 0: it slides.
    all: Vec<[f32; 4]>,
    /// Seconds until sand slides by itself again, and how often it has.
    calm: f32,
    slid: usize,
}

/// What the shader gets.
pub struct Drawn {
    pub marks: [[f32; 4]; MOST],
    pub count: usize,
    pub middle: [f32; 2],
    /// Nothing is marked farther than this from the middle.
    pub reach: f32,
}

fn apart(m: &[f32; 4], q: [f32; 2]) -> f32 {
    (m[0] - q[0]).hypot(m[1] - q[1])
}

impl Marks {
    /// A finger is at `q`. `wide`: how wide it is there. `steep`: the sand lies as steep as it can.
    pub fn touch(&mut self, q: [f32; 2], wide: f32, steep: bool) {
        if steep {
            if self.all.iter().all(|m| m[2] > 3. || apart(m, q) > wide * 1.5) {
                self.all.push([q[0], q[1], 0., -wide]);
            }
            return;
        }
        // the shader joins points that follow each other
        if self.all.iter().all(|m| m[2] > 3. || apart(m, q) > wide * 0.8) {
            self.all.push([q[0], q[1], 0., wide]);
        }
    }

    /// `every`: so many seconds pass until sand slides by itself at one of the `brinks`, or 0 if it never does.
    pub fn step(&mut self, dt: f32, wind: f32, every: f32, brinks: &[[f32; 2]]) {
        self.all.iter_mut().for_each(|m| m[2] += dt);
        if every > 0. && !brinks.is_empty() {
            // most often when the wind is strong
            self.calm -= dt * (0.3 + 1.4 * wind);
            if self.calm < 0. {
                let i = self.slid.wrapping_mul(7919) % brinks.len();
                let [x, y] = brinks[i];
                self.all.push([x, y, 0., -(0.25 + 0.02 * (i % 17) as f32)]);
                self.calm = every * (0.5 + (self.slid % 7) as f32 * 0.17);
                self.slid += 1;
            }
        }
        self.all.retain(|m| m[2] < if m[3] < 0. { 40. } else { 4. / (0.02 + 0.20 * wind) });
        let many = self.all.len().saturating_sub(MOST);
        self.all.drain(..many);
    }

    pub fn draw(&self) -> Drawn {
        let count = self.all.len().min(MOST);
        let mut marks = [[0.; 4]; MOST];
        marks[..count].copy_from_slice(&self.all[..count]);
        let n = count.max(1) as f32;
        let middle = [0, 1].map(|k| marks.iter().map(|m| m[k]).sum::<f32>() / n);
        let far = |m: &[f32; 4]| apart(m, middle) + m[3].abs() * if m[3] < 0. { 16. } else { 3. };
        let reach = marks[..count].iter().map(far).fold(0., f32::max);
        Drawn { marks, count, middle, reach }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_never_too_many() {
        let mut m = Marks::default();
        for i in 0..3000 {
            let t = i as f32 / 10.;
            m.touch([t.cos() * 5., (t * 1.3).sin() * 5.], 0.05, i % 700 > 600);
            m.step(1. / 60., 0.5, 3., &[[1., 2.], [3., 4.]]);
            let d = m.draw();
            assert!(d.count <= MOST);
            assert!(d.marks[..d.count].iter().all(|m| apart(m, d.middle) <= d.reach));
        }
        for _ in 0..3000 {
            m.step(0.1, 0.5, 0., &[]);
        }
        assert_eq!(m.draw().count, 0);
    }
}
