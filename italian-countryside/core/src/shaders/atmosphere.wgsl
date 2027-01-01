// Sky scattering after Hillaire 2020: transmittance and multiple scattering tables, a world-space
// sky table, and a camera volume for aerial perspective. Lengths are in km.

const RG = 6360.0;
const RT = 6460.0;
const RAY = vec3f(0.005802, 0.013558, 0.0331);
const MIE_S = 0.0100;   // twice the clear-air value
const MIE_A = 0.00062;
const HAZE = 0.11;      // the breath of fields and woods, which lies near the ground: hills lose their colour in it, the zenith does not
const HAZE_H = 0.30;
const OZO = vec3f(0.00065, 0.001881, 0.000085);
const MIE_G = 0.78;

struct Medium { ray: vec3f, mie: f32, ext: vec3f };
fn medium(h: f32) -> Medium {
  let r = RAY * exp(-h / 8.0);
  let m = exp(-h / 1.2);
  let near = HAZE * exp(-max(h, 0.0) / HAZE_H);
  let o = OZO * max(0.0, 1.0 - abs(h - 25.0) / 15.0);
  return Medium(r, MIE_S * m + near, r + (MIE_S + MIE_A) * m + near * 1.03 + o);
}

fn trans_uv(r: f32, mu: f32) -> vec2f {
  let hh = sqrt(RT * RT - RG * RG);
  let rho = sqrt(max(0.0, r * r - RG * RG));
  let d = max(0.0, -r * mu + sqrt(max(0.0, r * r * (mu * mu - 1.0) + RT * RT)));
  let lo = RT - r; let hi = rho + hh;
  return vec2f((d - lo) / (hi - lo), rho / hh);
}

fn exit_top(r: f32, mu: f32) -> f32 { return -r * mu + sqrt(max(0.0, r * r * (mu * mu - 1.0) + RT * RT)); }

// How much of the light clears the planet's edge, softened over the sun's disk.
fn clears_ground(r: f32, mu: f32) -> f32 {
  let horizon = -sqrt(max(0.0, 1.0 - (RG * RG) / (r * r)));
  return smoothstep(horizon - 0.0045, horizon + 0.0045, mu);
}

fn rayleigh(c: f32) -> f32 { return 3.0 / (16.0 * PI) * (1.0 + c * c); }
fn mie(c: f32, g: f32) -> f32 {
  let g2 = g * g;
  return 3.0 / (8.0 * PI) * (1.0 - g2) * (1.0 + c * c) / ((2.0 + g2) * pow(max(1.0 + g2 - 2.0 * g * c, 1e-4), 1.5));
}
