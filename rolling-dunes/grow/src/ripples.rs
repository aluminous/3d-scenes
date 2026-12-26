//! Ripples grow where hopping grains land: the higher the ground they start from, the farther they fly (Nishimori and Ouchi 1993).
use rayon::prelude::*;

pub const N: usize = 512;

/// A square of ripples that joins at its edges. The wind goes along x. Highest about 1, lowest about -1.
pub fn ripples() -> Vec<f32> {
    let hash = |i: usize| ((i as f32 * 12.9898).sin() * 43758.547).rem_euclid(1.);
    let mut h: Vec<f32> = (0..N * N).map(|i| hash(i) * 0.1).collect();
    for _ in 0..2600 {
        // creep
        let a: Vec<f32> = (0..N * N)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % N, i / N);
                let at = |dx: usize, dy: usize| h[(y + dy) % N * N + (x + dx) % N];
                let near = at(N - 1, 0) + at(1, 0) + at(0, N - 1) + at(0, 1);
                let far = at(N - 1, N - 1) + at(1, N - 1) + at(N - 1, 1) + at(1, 1);
                h[i] + 0.4 * (near / 6. + far / 12. - h[i])
            })
            .collect();
        // hops along each row
        h = a.clone();
        h.par_chunks_mut(N).zip(a.par_chunks(N)).for_each(|(to, from)| {
            for x in 0..N {
                let far = x as f32 + (7.3 + 2. * from[x]).clamp(1., 40.);
                let (k, w) = (far as usize, far.fract());
                to[x] -= 0.1;
                to[k % N] += 0.1 * (1. - w);
                to[(k + 1) % N] += 0.1 * w;
            }
        });
        let mean = h.iter().sum::<f32>() / (N * N) as f32;
        h.par_iter_mut().for_each(|v| *v -= mean);
    }
    let mut sorted = h.clone();
    sorted.sort_by(f32::total_cmp);
    let most = sorted[N * N * 97 / 100].max(-sorted[N * N * 3 / 100]);
    h.iter().map(|v| v / most).collect()
}
