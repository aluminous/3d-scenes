//! A small heap of sand that the ground repeats, so that every grain close by has its own faces. The grains fall one by one
//! and roll until they lie on others. The graphics card draws them once, from above (`tile.wgsl`).
use crate::gpu::*;
use wgpu::*;

/// Points along the side of its picture.
const N: u32 = 1024;
/// How many grains of middling size lie along that side.
const GRAINS: usize = 40;
/// How many there are in all.
const MANY: usize = GRAINS * GRAINS * 3;
/// How deep one looks into it, in the same sizes. Both are in `ground.wgsl`, too.
const DEEP: f32 = 1.6;
const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// Balls: where their middles are and how large they are, in sizes of a middling grain. The heap goes round at its sides.
struct Heap {
    balls: Vec<[f32; 4]>,
    /// Which of them lie in each square.
    squares: Vec<Vec<u16>>,
}

impl Heap {
    /// How high a ball lies that comes down here, and where that is against the one it lies on.
    fn rest(&self, x: f32, y: f32, r: f32) -> (f32, Option<[f32; 2]>) {
        let side = GRAINS as f32;
        let square = |a: f32, k: usize| (a.rem_euclid(side) as usize + GRAINS - 2 + k) % GRAINS;
        let mut best = (0., None);
        for k in 0..25 {
            for n in &self.squares[square(y, k / 5) * GRAINS + square(x, k % 5)] {
                let b = self.balls[usize::from(*n)];
                let near = |a: f32| a - (a / side).round() * side;
                let (dx, dy) = (near(x - b[0]), near(y - b[1]));
                let left = (r + b[3]).powi(2) - dx * dx - dy * dy;
                if left > 0. && b[2] + left.sqrt() > best.0 {
                    best = (b[2] + left.sqrt(), Some([dx, dy]));
                }
            }
        }
        best
    }

    fn pour() -> Self {
        let mut heap = Self { balls: vec![], squares: vec![vec![]; GRAINS * GRAINS] };
        let mut dice = 0x2545_f491_u32;
        let mut roll = || {
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            (dice >> 8) as f32 / (1 << 24) as f32
        };
        for n in 0..MANY {
            // the wind sorts: most are alike, and few are large
            let odd = roll() + roll() + roll() + roll() - 2.;
            let mut r = 0.44 * (0.40 * odd).exp();
            // the lowest are only there to lie on, and leave no gap
            let (mut x, mut y) = ((n % GRAINS) as f32 + 0.4 * roll(), (n / GRAINS) as f32 + 0.4 * roll());
            let (mut z, mut on) = (roll() * 0.7, None);
            if n < GRAINS * GRAINS {
                r = 0.95;
            } else {
                // the wind fills hollows first, or there would be hills
                let spots = [(); 9].map(|()| {
                    let (x, y) = (roll() * GRAINS as f32, roll() * GRAINS as f32);
                    (x, y, heap.rest(x, y, r))
                });
                let lowest = spots.into_iter().min_by(|a, b| a.2 .0.total_cmp(&b.2 .0));
                (x, y, (z, on)) = lowest.expect("some spots");
            }
            let mut step = r * 0.6;
            while step > r * 0.1 {
                // off the ball below, or a little to one side of it
                let Some([dx, dy]) = on else { break };
                let far = dx.hypot(dy).max(1e-3);
                let lower = [[1., 0.], [0.6, 0.8], [0.6, -0.8]].into_iter().find_map(|[a, b]| {
                    let (u, v) = ((dx * a - dy * b) / far, (dx * b + dy * a) / far);
                    let at = heap.rest(x + u * step, y + v * step, r);
                    (at.0 < z - 0.002).then_some((x + u * step, y + v * step, at))
                });
                match lower {
                    Some(l) => (x, y, (z, on)) = l,
                    None => step *= 0.4,
                }
            }
            let side = GRAINS as f32;
            let (x, y) = (x.rem_euclid(side), y.rem_euclid(side));
            let square = (y as usize).min(GRAINS - 1) * GRAINS + (x as usize).min(GRAINS - 1);
            heap.squares[square].push(heap.balls.len() as u16);
            heap.balls.push([x, y, z, r]);
        }
        heap
    }

    /// As the graphics card wants them: the uppermost ones, twice or more often where they reach over a side.
    fn seen(&self) -> Vec<[f32; 6]> {
        let side = GRAINS as f32;
        // a few lie on top of all others, and may lose their tips
        let mut tops: Vec<f32> = self.balls.iter().map(|b| b[2] + b[3]).collect();
        tops.sort_by(f32::total_cmp);
        let top = tops[tops.len() - tops.len() / 200];
        let mut all = vec![];
        for (n, [x, y, z, r]) in self.balls.iter().enumerate() {
            // corners reach beyond where grains touch
            let r = r * 1.2;
            let high = (z - top + DEEP) / DEEP;
            if high + r / DEEP < -1.2 {
                continue;
            }
            for k in 0..9 {
                let (x, y) = (x + ((k % 3) as f32 - 1.) * side, y + ((k / 3) as f32 - 1.) * side);
                if [x, y].iter().all(|v| (-r..side + r).contains(v)) {
                    all.push([x / side, y / side, high, r / side, n as f32, r / DEEP]);
                }
            }
        }
        all
    }
}

pub fn tile(gpu: &Gpu) -> TextureView {
    let text = concat!(include_str!("shaders/grain.wgsl"), include_str!("shaders/tile.wgsl"));
    let module = gpu.module("tile", text);
    let layout = gpu.layout("tile", ShaderStages::FRAGMENT, &[Kind::Texture]);
    let whole = Look {
        label: "tile",
        module: &module,
        vertex: "vs",
        fragment: "fs",
        layouts: &[],
        buffers: &[VertexBufferLayout {
            array_stride: 24,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![0 => Float32x4, 1 => Float32x2],
        }],
        strip: true,
        inside: false,
        target: FORMAT,
        blend: None,
        depth: Some((CompareFunction::Greater, true)),
        samples: 1,
    };
    let half = Look { vertex: "vs_half", fragment: "fs_half", layouts: &[&layout], buffers: &[], depth: None, ..whole };
    let (whole, half) = (gpu.pipeline(&whole), gpu.pipeline(&half));
    let balls = Heap::pour().seen();
    let count = balls.len() as u32;
    let balls = gpu.filled("grains", BufferUsages::VERTEX, &balls);
    let mips = N.ilog2() + 1;
    let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
    let t = gpu.texture("tile", [N, N, 1], FORMAT, usage, mips, 1);
    let depth = gpu.texture("tile", [N, N, 1], DEPTH, TextureUsages::RENDER_ATTACHMENT, 1, 1);
    let level = |base_mip_level| {
        t.create_view(&TextureViewDescriptor { base_mip_level, mip_level_count: Some(1), ..Default::default() })
    };
    let mut encoder = gpu.encoder("tile");
    {
        let depth = depth.create_view(&Default::default());
        let mut pass = gpu.draw(&mut encoder, "tile", &level(0), None, Some(&depth));
        pass.set_pipeline(&whole);
        pass.set_vertex_buffer(0, balls.slice(..));
        pass.draw(0..4, 0..count);
    }
    for k in 1..mips {
        let group = gpu.bind("tile", &layout, &[seen(&level(k - 1))]);
        let mut pass = gpu.draw(&mut encoder, "tile", &level(k), None, None);
        pass.set_pipeline(&half);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    gpu.submit(encoder);
    t.create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grains_rest_on_each_other() {
        let start = std::time::Instant::now();
        let heap = Heap::pour();
        println!("poured in {:.0} ms", start.elapsed().as_secs_f32() * 1000.);
        assert_eq!(heap.balls.len(), MANY);
        let side = GRAINS as f32;
        let mut deepest = 0f32;
        for (i, a) in heap.balls.iter().enumerate().skip(GRAINS * GRAINS) {
            for b in &heap.balls[..i] {
                let near = |a: f32| a - (a / side).round() * side;
                let far = near(a[0] - b[0]).hypot(near(a[1] - b[1])).hypot(a[2] - b[2]);
                deepest = deepest.max((a[3] + b[3] - far) / a[3]);
            }
        }
        // they touch, but none is inside another
        assert!(deepest < 0.02, "{deepest}");
        // whatever hole one looks into, there is a grain
        let seen = heap.seen();
        let mut high: Vec<f32> = (0..2500)
            .map(|k| {
                let (x, y) = ((k % 50) as f32 / 50., (k / 50) as f32 / 50.);
                let over = seen.iter().filter_map(|b| {
                    let left = 1. - ((b[0] - x).powi(2) + (b[1] - y).powi(2)) / (b[3] / 1.2).powi(2);
                    (left > 0.).then(|| b[2] + left.sqrt() * b[5] / 1.2)
                });
                over.fold(-9., f32::max)
            })
            .collect();
        high.sort_by(f32::total_cmp);
        assert!(high[0] > -1. && high[1250] > 0.25, "{} {}", high[0], high[1250]);
    }
}
