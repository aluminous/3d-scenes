//! Writes a shaded map of the island as a PPM file.
use cove::glam::vec2;
use cove::terrain::*;
fn main() {
    let t0 = std::time::Instant::now();
    let t = Terrain::build();
    eprintln!("terrain in {:.0} ms", t0.elapsed().as_secs_f32() * 1e3);
    let n = 768;
    let mut out = format!("P6\n{n} {n}\n255\n").into_bytes();
    for j in 0..n {
        for i in 0..n {
            let p = LAND_MIN + vec2(i as f32 + 0.5, j as f32 + 0.5) * (LAND_SIZE / n as f32);
            let h = t.at(p);
            let c = t.cover_at(p);
            let l = 0.45 + 0.55 * t.normal(p).dot(cove::glam::vec3(-0.5, 0.7, -0.5).normalize()).max(0.0);
            let base = if h < 0.0 {
                let k = (1.0 + h / 7.0).clamp(0.0, 1.0);
                [30.0 + 170.0 * k * k, 90.0 + 130.0 * k - 60.0 * c[3], 130.0 + 80.0 * k - 40.0 * c[3]]
            } else {
                let s = [225.0, 208.0, 170.0];
                let g = [70.0, 105.0, 50.0];
                let r = [130.0, 122.0, 115.0];
                std::array::from_fn(|k| {
                    let v = s[k] + (g[k] - s[k]) * c[0];
                    v + (r[k] - v) * c[1]
                })
            };
            let line = (h.abs() * 2.0).fract() < 0.04 && h < 4.0;
            for v in base {
                out.push((v * l * if line { 0.75 } else { 1.0 }).clamp(0.0, 255.0) as u8);
            }
        }
    }
    std::fs::write(std::env::args().nth(1).unwrap(), out).unwrap();
}
