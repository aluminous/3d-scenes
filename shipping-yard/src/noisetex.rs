//! Tiling noise textures baked once at start-up.
use crate::util::*;
use glam::{Vec2, vec2};

pub const N: usize = 512;

/// `fbm2` over the whole tile, with each point of the lattice looked up only once.
fn fbm(mut cells: usize, octaves: u32, seed: u32) -> Vec<f32> {
    let mut sum = vec![0f32; N * N];
    let (mut amp, mut all) = (0.5, 0.0);
    for o in 0..octaves {
        let side = cells + 1;
        let leans: Vec<Vec2> = (0..side * side)
            .map(|k| lean((k % side % cells) as i32, (k / side % cells) as i32, seed + o * 17))
            .collect();
        let at = |t: usize| (t * cells / N, (t * cells % N) as f32 / N as f32);
        for (y, row) in sum.chunks_mut(N).enumerate() {
            let (j, fy) = at(y);
            for (x, s) in row.iter_mut().enumerate() {
                let (i, fx) = at(x);
                let q = j * side + i;
                *s += amp * in_cell(vec2(fx, fy), [leans[q], leans[q + 1], leans[q + side], leans[q + side + 1]]);
            }
        }
        all += amp;
        amp *= 0.5;
        cells *= 2;
    }
    sum.iter_mut().for_each(|s| *s /= all);
    sum
}

/// Points strewn one to a cell, `cells` to a side of the tile. Gives the distances to the nearest two.
fn strewn(cells: i32, seed: u32) -> impl Fn(f32, f32) -> (f32, f32) {
    let side = cells + 4; // two more all around, so that nothing has to wrap
    let point = |k: i32| {
        let (i, j) = (k % side - 2, k / side - 2);
        let h = hash2(i.rem_euclid(cells), j.rem_euclid(cells), seed);
        vec2(i as f32 + (h & 0xffff) as f32 / 65536.0, j as f32 + (h >> 16) as f32 / 65536.0)
    };
    let points: Vec<Vec2> = (0..side * side).map(point).collect();
    move |x, y| {
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let (mut f1, mut f2) = (81.0, 81.0);
        for row in j + 1..j + 4 {
            let k = (row * side + i + 1) as usize;
            for p in &points[k..k + 3] {
                let d = p.distance_squared(vec2(x, y));
                if d < f1 {
                    (f1, f2) = (d, f1);
                } else if d < f2 {
                    f2 = d;
                }
            }
        }
        (f1.sqrt(), f2.sqrt())
    }
}

/// (noise, gradient): noise = (fbm, cells, grain, cracks); gradient holds the
/// slopes of fbm and grain as snorm pairs for bump detail.
pub fn bake() -> (Vec<u8>, Vec<i8>) {
    let (mut noise, mut slopes) = (vec![0u8; N * N * 4], vec![0i8; N * N * 4]);
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    for (c, layer, gain, steep) in [(0, (4, 6, 3), 0.95, 12.0), (2, (32, 3, 23), 0.9, 4.0)] {
        let mut h = fbm(layer.0, layer.1, layer.2);
        h.iter_mut().for_each(|v| *v = (0.5 + *v * gain).clamp(0.0, 1.0));
        let slope = |a: usize, b: usize| (((h[b] - h[a]) * steep).clamp(-1.0, 1.0) * 127.0) as i8;
        for k in 0..N * N {
            let (x, y, last) = (k % N, k / N, N - 1);
            noise[k * 4 + c] = byte(h[k]);
            slopes[k * 4 + c] = slope(y * N + ((x + last) & last), y * N + ((x + 1) & last));
            slopes[k * 4 + c + 1] = slope(((y + last) & last) * N + x, ((y + 1) & last) * N + x);
        }
    }
    let (large, small, plates) = (strewn(14, 7), strewn(34, 19), strewn(5, 61));
    let (bend_x, bend_y) = (fbm(6, 3, 31), fbm(6, 3, 47));
    for k in 0..N * N {
        let (u, v) = ((k % N) as f32 / N as f32, (k / N) as f32 / N as f32);
        noise[k * 4 + 1] = byte(large(u * 14.0, v * 14.0).0 * 0.75 + small(u * 34.0, v * 34.0).0 * 0.35);
        let (a, b) = plates(u * 5.0 + bend_x[k] * 0.35, v * 5.0 + bend_y[k] * 0.35);
        noise[k * 4 + 3] = byte(1.0 - (b - a) * 5.0);
    }
    (noise, slopes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_holds_what_fbm2_gives_point_by_point() {
        let tile = fbm(6, 3, 31);
        for (x, y) in [(0, 0), (17, 300), (256, 85), (511, 511)] {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            assert_eq!(tile[y * N + x], fbm2(u * 6.0, v * 6.0, 6, 3, 31), "at {x}, {y}");
        }
    }
}
