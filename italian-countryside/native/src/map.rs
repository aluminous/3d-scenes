//! The land from above, to see where everything is.

use italian_countryside::VIEWS;
use italian_countryside::glam::{Vec3, vec2, vec3};
use italian_countryside::land::{LANE_FAR, Land, N, NEAR_HALF, NEAR_STEP, POOL, POOL_R, near_place};

pub fn draw(path: &str) {
    let land = Land::build();
    let mut out = vec![0u8; N * N * 3];
    for (k, px) in out.chunks_exact_mut(3).enumerate() {
        let (x, y) = (k % N, k / N);
        let p = near_place(x, y);
        let c = land.cover[k];
        let h = land.near[k];
        let mut col = vec3(0.30, 0.42, 0.12).lerp(vec3(0.62, 0.55, 0.30), c.dry);
        col = col.lerp(vec3(0.85, 0.72, 0.35), c.wheat * c.dry);
        col = col.lerp(vec3(0.85, 0.15, 0.08), c.poppies);
        col = col.lerp(vec3(0.95, 0.95, 0.85), c.daisies * 0.25);
        col = col.lerp(vec3(0.08, 0.20, 0.06), c.wood);
        col = col.lerp(vec3(0.50, 0.42, 0.36), c.bare);
        let n = land.normal(p);
        col *= 0.35 + 0.9 * n.dot(vec3(-0.6, 0.6, 0.35).normalize()).max(0.0);
        // a line for every five metres
        let e = land.near[if x + 1 < N { k + 1 } else { k }];
        let s = land.near[if y + 1 < N { k + N } else { k }];
        if (h / 5.0).floor() != (e / 5.0).floor() || (h / 5.0).floor() != (s / 5.0).floor() {
            col *= 0.72;
        }
        if land.water(p).is_some() {
            col = vec3(0.15, 0.35, 0.6);
        }
        if p.distance(vec2(POOL.x, POOL.z)) < POOL_R {
            col = vec3(0.3, 0.6, 0.8);
        }
        if land.lane[k].abs() < 1.9 {
            col = vec3(1.0, 0.95, 0.85);
        } else if land.lane[k].abs() < LANE_FAR && (land.lane[k].abs() - 3.6).abs() < 1.0 {
            col = col.lerp(Vec3::ONE, 0.15);
        }
        px.copy_from_slice(&(col.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).to_array().map(|v| v as u8));
    }
    for v in VIEWS.map(|v| v.wide) {
        for i in 0..14 {
            let p = v.pos.lerp(v.pos + (v.at - v.pos).normalize() * 28.0, i as f32 / 14.0);
            let q = ((vec2(p.x, p.z) + NEAR_HALF) / NEAR_STEP).as_ivec2();
            let r = if i == 0 { 2 } else { 0 };
            for dy in -r..=r {
                for dx in -r..=r {
                    let k = ((q.y + dy) * N as i32 + q.x + dx) as usize * 3;
                    out[k..k + 3].copy_from_slice(&[255, 0, 255]);
                }
            }
        }
    }
    headless::save(path, [N as u32, N as u32], &out);
    for v in VIEWS {
        println!("{:>18}: ground {:6.1} m", v.name, land.height(vec2(v.wide.pos.x, v.wide.pos.z)));
    }
    let heights = |from: f32, to: f32| land.track.iter().skip(from as usize).take((to - from) as usize).map(|m| m.pos.y);
    println!(
        "track: {} m, from {:.1} m to {:.1} m",
        land.end(),
        heights(0.0, 1e4).fold(f32::MAX, f32::min),
        heights(0.0, 1e4).fold(f32::MIN, f32::max)
    );
}

/// Prints how high the ground is along a line, `x0/z0/x1/z1`.
pub fn heights(line: &str) {
    let v: Vec<f32> = line.split('/').map(|x| x.parse().expect("number")).collect();
    let (a, b) = (vec2(v[0], v[1]), vec2(v[2], v[3]));
    let land = Land::build();
    for k in 0..=40 {
        let p = a.lerp(b, k as f32 / 40.0);
        println!("{:8.1} {:8.1} {:8.2}", p.x, p.y, land.smooth_height(p));
    }
}

/// Prints where the track is, a point to every `step` metres.
pub fn track(step: &str) {
    let land = Land::build();
    let step: usize = step.parse().expect("number");
    for (s, m) in land.track.iter().enumerate().step_by(step) {
        println!("{:5} m: {:7.1} {:6.1} {:7.1}, towards {:5.2} {:5.2}", s as f32 - land.start, m.pos.x, m.pos.y, m.pos.z, m.dir.x, m.dir.y);
    }
}
