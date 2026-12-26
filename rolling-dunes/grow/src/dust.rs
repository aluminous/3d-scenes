//! How desert dust scatters light, from the sizes and the color measured from the ground at Solar Village, Saudi Arabia
//! (Dubovik and others 2002, table 1), by Mie's theory of light on small spheres.
use rolling_dunes::air::{ANGLES, WAVES};
use rustfft::num_complex::Complex64 as C;

/// How much of the light a sphere takes out of the beam, how much of that it scatters, and where to.
fn mie(x: f64, m: C, cosines: &[f64], to: &mut [f64]) -> (f64, f64) {
    let last = (x + 4. * x.cbrt() + 2.) as usize;
    let y = m * x;
    let start = last.max(y.norm() as usize) + 16;
    let mut d = vec![C::default(); start + 1];
    for n in (1..start).rev() {
        let r = C::from((n + 1) as f64) / y;
        d[n] = r - 1. / (d[n + 1] + r);
    }
    let (mut p0, mut p1, mut c0, mut c1) = (x.cos(), x.sin(), -x.sin(), x.cos());
    let (mut out, mut scattered) = (0., 0.);
    let mut amplitudes = vec![(C::default(), C::default(), 0., 1.); cosines.len()];
    for n in 1..=last {
        let f = n as f64;
        let (p, c) = ((2. * f - 1.) * p1 / x - p0, (2. * f - 1.) * c1 / x - c0);
        let (now, before) = (C::new(p, -c), C::new(p1, -c1));
        let (s, t) = (d[n] / m + f / x, d[n] * m + f / x);
        let (a, b) = ((s * p - p1) / (s * now - before), (t * p - p1) / (t * now - before));
        scattered += (2. * f + 1.) * (a.norm_sqr() + b.norm_sqr());
        out += (2. * f + 1.) * (a + b).re;
        let w = (2. * f + 1.) / (f * (f + 1.));
        for (mu, (s1, s2, q0, q1)) in cosines.iter().zip(&mut amplitudes) {
            let tau = f * mu * *q1 - (f + 1.) * *q0;
            *s1 += (a * *q1 + b * tau) * w;
            *s2 += (a * tau + b * *q1) * w;
            (*q0, *q1) = (*q1, ((2. * f + 1.) * mu * *q1 - (f + 1.) * *q0) / f);
        }
        (p0, p1, c0, c1) = (p1, p, c1, c);
    }
    for (t, (s1, s2, ..)) in to.iter_mut().zip(&amplitudes) {
        *t = 0.5 * (s1.norm_sqr() + s2.norm_sqr());
    }
    (2. / (x * x) * out, 2. / (x * x) * scattered)
}

/// For each wavelength: how strongly dust dims light, against 550 nm, which share of that it scatters, and how much of it goes
/// where.
pub fn dust() -> Vec<f32> {
    let angle = |i: usize| std::f64::consts::PI * ((i as f64 + 0.5) / ANGLES as f64).powi(2);
    let cosines: Vec<f64> = (0..ANGLES).map(|i| angle(i).cos()).collect();
    let sizes: Vec<f64> = (0..200).map(|i| 0.05 * (15.0f64 / 0.05).powf(i as f64 / 199.)).collect();
    // fine and coarse grains, by volume
    let volume = |r: f64| {
        let bell = |much: f64, mid: f64, wide: f64| much / wide * (-((r / mid).ln() / wide).powi(2) / 2.).exp();
        bell(0.034, 0.12, 0.40) + bell(0.67, 2.32, 0.60)
    };
    let mut all = vec![];
    let mut look = |wave: f64, keep: bool| {
        // iron oxide takes blue and green. Twice as much as at Solar Village: redder sand
        let dark = 0.0012 + 2. * 0.0018 / (1. + ((wave - 0.568) / 0.016).exp());
        let (mut out, mut scattered, mut to, mut one) = (0., 0., vec![0.; ANGLES], vec![0.; ANGLES]);
        for r in &sizes {
            let (e, s) = mie(std::f64::consts::TAU * r / wave, C::new(1.56, dark), &cosines, &mut one);
            let many = volume(*r) / r.powi(3);
            out += many * r * r * e;
            scattered += many * r * r * s;
            to.iter_mut().zip(&one).for_each(|(t, o)| *t += many * o);
        }
        if keep {
            // all directions together make 1
            let ring = |i: usize| {
                let edge = |i: usize| (std::f64::consts::PI * (i as f64 / ANGLES as f64).powi(2)).cos();
                std::f64::consts::TAU * (edge(i) - edge(i + 1))
            };
            let sum: f64 = to.iter().enumerate().map(|(i, t)| t * ring(i)).sum();
            all.push((out, scattered / out, to.iter().map(|t| t / sum).collect::<Vec<_>>()));
        }
        out
    };
    let green = look(0.55, false);
    for w in WAVES {
        look(f64::from(w), true);
    }
    let mut data = vec![];
    data.extend(all.iter().map(|a| (a.0 / green) as f32));
    data.extend(all.iter().map(|a| a.1 as f32));
    for a in &all {
        data.extend(a.2.iter().map(|v| *v as f32));
    }
    println!("share scattered: {:.3?}", &data[WAVES.len()..WAVES.len() * 2]);
    data
}
