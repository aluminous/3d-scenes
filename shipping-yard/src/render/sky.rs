//! CPU side of the atmosphere: what colour the sun is by the time it lands.
use glam::{Vec3, vec3};

const RG: f32 = 6360.0;
const RT: f32 = 6460.0;
pub const SOLAR: Vec3 = vec3(22.0, 21.2, 20.4);

fn extinction(h: f32, haze: f32) -> Vec3 {
    let r = (-h / 8.0).exp();
    let a = (-h / 1.2).exp() * haze;
    let o = (1.0 - (h - 25.0).abs() / 15.0).max(0.0);
    vec3(5.802e-3, 13.558e-3, 33.1e-3) * r + Vec3::splat(4.44e-3 * a) + vec3(0.650e-3, 1.881e-3, 0.085e-3) * o
}

/// Transmittance from the ground toward a direction with vertical cosine `mu`.
pub fn transmittance(mu: f32, haze: f32) -> Vec3 {
    let r = RG + 0.02;
    let disc = r * r * (mu * mu - 1.0) + RT * RT;
    let len = -r * mu + disc.max(0.0).sqrt();
    let n = 48;
    let mut od = Vec3::ZERO;
    let mut pt = 0.0;
    for k in 0..n {
        let t = len * ((k + 1) as f32 / n as f32).powi(2);
        let m = (pt + t) * 0.5;
        let h = (r * r + m * m + 2.0 * r * mu * m).sqrt() - RG;
        od += extinction(h.max(0.0), haze) * (t - pt);
        pt = t;
    }
    vec3((-od.x).exp(), (-od.y).exp(), (-od.z).exp())
}

/// Direct sun illuminance at the ground; fades out as the disc sinks.
pub fn sun_light(dir: Vec3, haze: f32) -> Vec3 {
    let vis = crate::util::smoothstep(-0.014, 0.012, dir.y);
    SOLAR * transmittance(dir.y.max(-0.004), haze) * vis
}
