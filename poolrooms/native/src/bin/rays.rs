//! Sends rays through the maze on the graphics card (`trace` in `world.wgsl`) and on the processor (`walk::march`), and tells where they
//! do not end at the same place: light would come through walls there.
//!
//!     rays [HOW_MANY] [SEED]
use native::*;
use poolrooms::chance::Chance;
use poolrooms::gpu::Kind;
use poolrooms::lists::{slot, Lists, ACROSS, BYTES};
use poolrooms::math::*;
use poolrooms::maze::{Level, Maze};
use poolrooms::near::Maze as _;
use poolrooms::solid::{stack, Solid};
use poolrooms::tiles::CHUNK;
use poolrooms::walk::{march, Ground};
use wgpu::*;

struct Land(Vec<Solid>);
impl Ground for Land {
    fn column(&self, x: i32, z: i32) -> u128 {
        let at = [x, z].map(|n| n.div_euclid(CHUNK));
        match at.iter().all(|n| (0..ACROSS).contains(n)) {
            true => self.0[slot(at)].column(x, z),
            false => u128::MAX,
        }
    }
}

const RAYS: &str = "
@group(0) @binding(0) var<storage, read> world: array<vec4u>;
@group(0) @binding(1) var<storage, read_write> probes: array<u32>;
@group(0) @binding(2) var<storage, read> asked: array<vec4f>;
@group(0) @binding(3) var<storage, read_write> told: array<vec4f>;
@compute @workgroup_size(64)
fn ask(@builtin(global_invocation_id) id: vec3u) {
    let from_ = asked[id.x * 2u];
    let way = asked[id.x * 2u + 1u];
    told[id.x] = vec4f(trace(from_.xyz, way.xyz, from_.w), 0.0) + 0.0 * f32(probes[0]);
}";

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u64>().expect("a number"));
    let (count, seed) = (args.next().unwrap_or(1 << 18) as usize / 64 * 64, args.next().unwrap_or(7));
    let (gpu, card) = open();
    let maze = Maze::new(Level { seed, deep: 0 });
    let world = gpu.buffer("world", BufferUsages::STORAGE, BYTES);
    let chunks = (0..ACROSS * ACROSS).map(|i| maze.build([i % ACROSS, i / ACROSS]).solid);
    let land = Land(chunks.collect());
    for (i, solid) in land.0.iter().enumerate() {
        for (offset, bytes) in Lists::new(solid).parts(i) {
            gpu.write(&world, offset, bytes);
        }
    }

    // from places in the air, half of the rays nearly along an axis
    let mut c = Chance::at(seed, &[99]);
    let far = f64::from(ACROSS * CHUNK);
    let mut rays: Vec<(V3, V3, f64)> = Vec::new();
    while rays.len() < count {
        let at = [c.between(0., far), c.between(-14., 40.), c.between(0., far)];
        let tile = at.map(|v| v.floor() as i32);
        if land.column(tile[0], tile[2]) & stack(tile[1], tile[1] + 1) != 0 {
            continue;
        }
        let mut way = [0; 3].map(|_| c.between(-1., 1.));
        if c.yes(0.5) {
            way[c.whole(0, 2) as usize] *= 0.02;
        }
        let (at, way) = (at.map(|v| f64::from(v as f32)), norm(way).map(|v| f64::from(v as f32)));
        // never out of what is known
        let out = [0, 2].map(|i| (if way[i] > 0. { far - at[i] } else { at[i] }) / way[i].abs().max(1e-9));
        rays.push((at, way, f64::from(c.between(5., 200.).min(out[0].min(out[1]) - 0.01).max(0.) as f32)));
    }
    let asked: Vec<[f32; 4]> = rays
        .iter()
        .flat_map(|(at, way, far)| {
            [[at[0], at[1], at[2], *far], [way[0], way[1], way[2], 0.]].map(|v| v.map(|v| v as f32))
        })
        .collect();

    let module = gpu.module(
        "rays",
        &[
            include_str!("../../../core/src/shaders/common.wgsl"),
            include_str!("../../../core/src/shaders/world.wgsl"),
            RAYS,
        ],
    );
    let layout = gpu.layout("rays", ShaderStages::COMPUTE, &[Kind::List, Kind::Output, Kind::List, Kind::Output]);
    let pipeline = gpu.compute(&module, "ask", &[&layout]);
    let probes = gpu.buffer("probes", BufferUsages::STORAGE, 64);
    let asked = gpu.filled("asked", BufferUsages::STORAGE, &asked);
    let size = count as u64 * 16;
    let told = gpu.buffer("told", BufferUsages::STORAGE | BufferUsages::COPY_SRC, size);
    let group = gpu.bind("rays", &layout, &[&world, &probes, &asked, &told].map(|b| b.as_entire_binding()));
    let back = gpu.buffer("back", BufferUsages::MAP_READ | BufferUsages::COPY_DST, size);
    let mut encoder = gpu.encoder("rays");
    {
        let mut pass = gpu.work(&mut encoder, "rays");
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(count as u32 / 64, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &back, 0, size);
    gpu.submit(encoder);
    back.slice(..).map_async(MapMode::Read, |r| r.expect("mapped"));
    wait(&gpu.device);
    let bytes = back.slice(..).get_mapped_range().expect("mapped").to_vec();
    let told: Vec<[f32; 4]> = bytes
        .chunks(16)
        .map(|b| std::array::from_fn(|i| f32::from_le_bytes(b[i * 4..][..4].try_into().unwrap())))
        .collect();

    let mut wrong = 0;
    for ((at, way, far), told) in rays.iter().zip(&told) {
        let here = march(&land, *at, *way, *far, |_| ());
        let there = (told[1] < 6.).then_some(f64::from(told[0]));
        let same = match (here, there) {
            (None, None) => true,
            (Some(a), Some(b)) => (a - b).abs() < 0.02,
            // at the very end it may be either
            (Some(a), None) | (None, Some(a)) => (a - far).abs() < 0.02,
        };
        if !same {
            wrong += 1;
            if wrong <= 12 {
                println!("from {at:.3?} to {way:.4?}, {far:.1} at most: {here:.3?}, on the graphics card {there:.3?}");
            }
        }
    }
    println!("{card}: {wrong} of {count} rays end elsewhere");
    std::process::exit(i32::from(wrong > 0));
}
