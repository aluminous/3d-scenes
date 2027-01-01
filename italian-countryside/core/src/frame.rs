//! Per-frame uniforms, mirrored by `Frame` in `shaders/common.wgsl`.

use glam::{Mat4, UVec4, Vec4};

/// Shadow maps: four that follow the eye, each finer than the next, and one of the whole land.
pub const CASCADES: usize = 5;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
pub struct Frame {
    pub vp: Mat4,
    pub vp_cur: Mat4,
    pub vp_prev: Mat4,
    pub cam: Vec4,
    pub cam_prev: Vec4,
    pub right: Vec4,
    pub up: Vec4,
    pub fwd: Vec4,
    pub res: Vec4,
    pub out_res: Vec4,
    /// Of this frame in ndc; by how many levels scanned pictures are read finer than the pixels, and the same as a factor.
    pub jitter: Vec4,
    pub sun: Vec4,
    pub sun_col: Vec4,
    pub wind: Vec4,
    pub gust: Vec4,
    pub misc: Vec4,
    pub fall: Vec4,
    pub lip: Vec4,
    pub flow: Vec4,
    pub reach: Vec4,
    pub look: Vec4,
    pub csm: [Mat4; CASCADES],
    pub csm_info: [Vec4; CASCADES],
    /// Evenly scattered thresholds, 32 by 32 texels, four to a word.
    pub scatter: [[UVec4; 32]; 2],
}

/// A tile of blue noise: every threshold's neighbours are as unlike it as can be, so what a filter leaves
/// behind looks like fine grain and not like a pattern. Points are put into the largest gap, one by one.
pub fn scatter() -> [[UVec4; 32]; 2] {
    const N: usize = 32;
    // how much a point crowds one so many steps away, going round the edges
    let near: [[f32; N]; N] = std::array::from_fn(|y| {
        let d = |v: usize| (v.min(N - v) as f32).powi(2);
        std::array::from_fn(|x| (-(d(x) + d(y)) / (2.0 * 1.5 * 1.5)).exp())
    });
    let mut heat = [0.0f32; N * N];
    let mut order: Vec<usize> = Vec::with_capacity(N * N);
    let mut taken = [false; N * N];
    let add = |heat: &mut [f32], at: usize, sign: f32| {
        for (i, h) in heat.iter_mut().enumerate() {
            *h += sign * near[(i / N).abs_diff(at / N)][(i % N).abs_diff(at % N)];
        }
    };
    let pick = |heat: &[f32], taken: &[bool], want: bool| {
        let best = |a: &usize, b: &usize| heat[*a].total_cmp(&heat[*b]);
        let free = (0..N * N).filter(|i| taken[*i] == want);
        if want { free.max_by(best) } else { free.min_by(best) }.unwrap()
    };
    // a loose start, evened out by moving the most crowded point into the widest gap
    let start = N * N / 10;
    let mut seed = 7u32;
    while order.len() < start {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let at = (seed >> 12) as usize % (N * N);
        if !taken[at] {
            taken[at] = true;
            order.push(at);
            add(&mut heat, at, 1.0);
        }
    }
    loop {
        let from = pick(&heat, &taken, true);
        taken[from] = false;
        add(&mut heat, from, -1.0);
        let to = pick(&heat, &taken, false);
        taken[to] = true;
        add(&mut heat, to, 1.0);
        if to == from {
            break;
        }
    }
    // rank the first points by crowding, then fill the gaps
    let mut rank = [0u32; N * N];
    let (first, warm) = (taken, heat);
    for r in (0..start).rev() {
        let at = pick(&heat, &taken, true);
        rank[at] = r as u32;
        taken[at] = false;
        add(&mut heat, at, -1.0);
    }
    (taken, heat) = (first, warm);
    for r in start..N * N {
        let at = pick(&heat, &taken, false);
        rank[at] = r as u32;
        taken[at] = true;
        add(&mut heat, at, 1.0);
    }
    let mut out = [[UVec4::ZERO; 32]; 2];
    for (i, r) in rank.iter().enumerate() {
        out[i / 512][i / 16 % 32][i / 4 % 4] |= (r * 256 / (N * N) as u32) << (i % 4 * 8);
    }
    out
}
