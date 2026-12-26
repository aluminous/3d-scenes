//! What the air is made of, and how it colors light: twelve wavelengths from violet to red, not three colors, because dust
//! that eats green as well as blue is what turns a sky the color of peaches.

/// In micrometers.
pub const WAVES: [f32; 12] =
    [0.4125, 0.4375, 0.4625, 0.4875, 0.5125, 0.5375, 0.5625, 0.5875, 0.6125, 0.6375, 0.6625, 0.6875];
/// Directions in the table of dust. Number `i` stands for an angle of pi (i / ANGLES)^2 from straight on.
pub const ANGLES: usize = 256;

/// Made by `grow light`: how strongly dust dims each wavelength, which share it scatters, and where to.
static DUST: &[u8] = include_bytes!("../data/dust.bin");

pub struct Dust {
    pub dims: [f32; 12],
    pub scatters: [f32; 12],
    /// For each wavelength, how much goes into each direction.
    pub into: Vec<f32>,
}

pub fn dust() -> Dust {
    let all: Vec<f32> = DUST.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    Dust {
        dims: std::array::from_fn(|i| all[i]),
        scatters: std::array::from_fn(|i| all[12 + i]),
        into: all[24..].to_vec(),
    }
}

/// How strongly clean air scatters each wavelength at the ground, by the meter.
pub fn clean() -> [f32; 12] {
    WAVES.map(|w| 1.24062e-6 * w.powi(-4))
}

/// How strongly ozone dims light in the middle of its layer, by the meter.
pub fn ozone() -> [f32; 12] {
    WAVES.map(|w| 2.0e-6 * (-0.5 * ((w - 0.6) / 0.05).powi(2)).exp())
}

/// How much of each wavelength desert sand throws back.
pub fn sand() -> [f32; 12] {
    const SEEN: [[f32; 2]; 6] = [[0.40, 0.09], [0.48, 0.14], [0.53, 0.19], [0.57, 0.29], [0.62, 0.38], [0.70, 0.44]];
    WAVES.map(|w| {
        let i = SEEN.iter().position(|s| s[0] > w).unwrap_or(SEEN.len() - 1).max(1);
        let ([a, x], [b, y]) = (SEEN[i - 1], SEEN[i]);
        x + (y - x) * (w - a) / (b - a)
    })
}

/// The light of a body as hot as this, by wavelength.
fn glow(kelvin: f32) -> [f32; 12] {
    WAVES.map(|w| 1. / (w.powi(5) * ((14388. / (w * kelvin)).exp() - 1.)))
}

/// What the eye makes of each wavelength (Wyman and others 2013), as red, green and blue of a screen. Not yet white.
fn seen() -> [[f32; 12]; 3] {
    let bell = |w: f32, mid: f32, left: f32, right: f32| {
        let t = (w * 1000. - mid) / if w * 1000. < mid { left } else { right };
        (-0.5 * t * t).exp()
    };
    let xyz = WAVES.map(|w| {
        [
            1.056 * bell(w, 599.8, 37.9, 31.0) + 0.362 * bell(w, 442.0, 16.0, 26.7)
                - 0.065 * bell(w, 501.1, 20.4, 26.2),
            0.821 * bell(w, 568.8, 46.9, 40.5) + 0.286 * bell(w, 530.9, 16.3, 31.1),
            1.217 * bell(w, 437.0, 11.8, 36.0) + 0.681 * bell(w, 459.0, 26.0, 13.8),
        ]
    });
    [[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]]
        .map(|m| xyz.map(|c| m[0] * c[0] + m[1] * c[1] + m[2] * c[2]))
}

pub fn sums(m: &[[f32; 12]; 3], light: &[f32; 12]) -> [f32; 3] {
    m.map(|row| row.iter().zip(light).map(|(a, b)| a * b).sum())
}

/// Turns twelve wavelengths, as shares of what the sun sends, into a color. Sunlight above the air is white.
pub fn to_color() -> [[f32; 12]; 3] {
    let sun = glow(5778.);
    let eye = seen();
    let white = sums(&eye, &sun);
    std::array::from_fn(|k| std::array::from_fn(|i| eye[k][i] * sun[i] / white[k]))
}

/// What a camera does that takes light of this warmth for white: factors for red, green and blue.
pub fn white_balance(kelvin: f32) -> [f32; 3] {
    let eye = seen();
    let (day, wanted) = (sums(&eye, &glow(5778.)), sums(&eye, &glow(kelvin)));
    std::array::from_fn(|k| day[k] / day[1] * wanted[1] / wanted[k])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_stays_white() {
        let m = to_color();
        assert!(sums(&m, &[1.; 12]).iter().all(|v| (v - 1.).abs() < 1e-4));
        assert!(white_balance(5778.).iter().all(|v| (v - 1.).abs() < 1e-4));
        let warm = white_balance(8000.);
        assert!(warm[0] > 1.05 && warm[2] < 0.95, "{warm:?}");
        let sand = sums(&m, &sand());
        println!("sand {sand:?}");
        assert!(sand[0] > sand[1] * 1.5 && sand[1] > sand[2], "{sand:?}");
    }

    #[test]
    fn dust_keeps_its_light() {
        let d = dust();
        for (w, row) in d.into.chunks(ANGLES).enumerate() {
            let edge = |i: usize| (std::f32::consts::PI * (i as f32 / ANGLES as f32).powi(2)).cos();
            let all: f32 =
                row.iter().enumerate().map(|(i, v)| v * std::f32::consts::TAU * (edge(i) - edge(i + 1))).sum();
            assert!((all - 1.).abs() < 0.01, "{w}: {all}");
            // most of it goes ahead, and it takes more blue than red
            assert!(row[0] > 50. * row[ANGLES / 2]);
        }
        assert!(d.scatters[1] < 0.89 && d.scatters[10] > 0.95);
    }
}
