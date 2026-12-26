//! Rock is drawn by itself (`rocks.rs` of the core). The land that the scene gets is only sand, which goes on under it.

/// Where so little sand lies that rock shows, or nearly does, puts sand as if it were stretched from side to side.
/// `thin`: how deep it lies, 0 to 1, on a grid of half the size.
pub fn cover(ground: &mut [f32], thin: &[f32], n: usize, round: bool) {
    let m = n / 2;
    let on = |k: usize, by: isize, n: usize| {
        let k = k as isize + by;
        if round {
            k.rem_euclid(n as isize) as usize
        } else {
            k.clamp(0, n as isize - 1) as usize
        }
    };
    let bare: Vec<usize> = (0..n * n)
        .filter(|i| {
            let (x, y) = (i % n / 2, i / n / 2);
            (0..9).any(|k| thin[on(y, k / 3 - 1, m) * m + on(x, k % 3 - 1, m)] < 0.97)
        })
        .collect();
    let mut known = vec![true; n * n];
    for i in &bare {
        known[*i] = false;
    }
    let near = |i: usize| {
        let (x, y) = (i % n, i / n);
        [y * n + on(x, 1, n), y * n + on(x, -1, n), on(y, 1, n) * n + x, on(y, -1, n) * n + x]
    };
    // something to begin with, from the rim inward
    let mut left = bare.clone();
    while !left.is_empty() {
        let new: Vec<(usize, f32)> = (left.iter())
            .filter_map(|i| {
                let all: Vec<f32> = near(*i).into_iter().filter(|k| known[*k]).map(|k| ground[k]).collect();
                (!all.is_empty()).then(|| (*i, all.iter().sum::<f32>() / all.len() as f32))
            })
            .collect();
        assert!(!new.is_empty(), "nothing but rock");
        for (i, v) in new {
            ground[i] = v;
            known[i] = true;
        }
        left.retain(|i| !known[*i]);
    }
    for _ in 0..1500 {
        for i in &bare {
            let mean = near(*i).iter().map(|k| ground[*k]).sum::<f32>() / 4.;
            ground[*i] += (mean - ground[*i]) * 1.8;
        }
    }
    println!("rock: {:.2} % of the land covered", bare.len() as f32 / (n * n) as f32 * 100.);
}
