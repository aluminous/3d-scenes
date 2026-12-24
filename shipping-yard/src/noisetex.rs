//! Tiling noise textures baked once at start-up.
use crate::util::*;

pub const N: usize = 512;

/// (noise, gradient): noise = (fbm, cells, grain, cracks); gradient holds the
/// slopes of fbm and grain as snorm pairs for bump detail.
pub fn bake() -> (Vec<u8>, Vec<i8>) {
    let mut f = vec![[0f32; 4]; N * N];
    let inv = 1.0 / N as f32;
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 * inv, y as f32 * inv);
            let fb = fbm2(u * 4.0, v * 4.0, 4, 6, 3);
            let (c1, _) = worley2(u * 14.0, v * 14.0, 14, 7);
            let (c2, _) = worley2(u * 34.0, v * 34.0, 34, 19);
            let grain = fbm2(u * 32.0, v * 32.0, 32, 3, 23);
            let wx = fbm2(u * 6.0, v * 6.0, 6, 3, 31) * 0.35;
            let wy = fbm2(u * 6.0, v * 6.0, 6, 3, 47) * 0.35;
            let (a, b) = worley2(u * 5.0 + wx, v * 5.0 + wy, 5, 61);
            f[y * N + x] = [
                (0.5 + fb * 0.95).clamp(0.0, 1.0),
                (c1 * 0.75 + c2 * 0.35).clamp(0.0, 1.0),
                (0.5 + grain * 0.9).clamp(0.0, 1.0),
                (1.0 - (b - a) * 5.0).clamp(0.0, 1.0),
            ];
        }
    }
    let mut noise = vec![0u8; N * N * 4];
    let mut grad = vec![0i8; N * N * 4];
    let at = |x: usize, y: usize, c: usize| f[(y % N) * N + x % N][c];
    for y in 0..N {
        for x in 0..N {
            let i = (y * N + x) * 4;
            for c in 0..4 {
                noise[i + c] = (at(x, y, c) * 255.0 + 0.5) as u8;
            }
            let g = |c: usize, k: f32| {
                let dx = (at(x + 1, y, c) - at(x + N - 1, y, c)) * k;
                let dy = (at(x, y + 1, c) - at(x, y + N - 1, c)) * k;
                [(dx.clamp(-1.0, 1.0) * 127.0) as i8, (dy.clamp(-1.0, 1.0) * 127.0) as i8]
            };
            let (a, b) = (g(0, 12.0), g(2, 4.0));
            grad[i..i + 4].copy_from_slice(&[a[0], a[1], b[0], b[1]]);
        }
    }
    (noise, grad)
}
