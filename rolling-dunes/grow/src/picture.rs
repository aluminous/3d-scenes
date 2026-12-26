//! Pictures from above, to judge the land by.
use crate::sim::Land;

pub fn save(path: &str, land: &Land, marks: &[[f32; 2]]) {
    let (n, h) = (land.n, land.ground());
    let mut px = vec![0u8; n * n * 3];
    let (sun, up) = ([-0.80f32, 0.42], 0.40);
    for y in 0..n {
        for x in 0..n {
            let at = |i: usize, j: usize| h[j.min(n - 1) * n + i.min(n - 1)];
            let gx = (at(x + 1, y) - at(x.max(1) - 1, y)) / (2. * land.cell);
            let gy = (at(x, y + 1) - at(x, y.max(1) - 1)) / (2. * land.cell);
            let l = ((-gx * sun[0] - gy * sun[1] + up) / (gx * gx + gy * gy + 1.).sqrt()).clamp(0., 1.).powf(0.7);
            let bare = land.sand[y * n + x] < 0.1;
            let c = if bare { [0.35, 0.28, 0.27] } else { [1., 0.8, 0.6] };
            // y up in the picture
            let i = ((n - 1 - y) * n + x) * 3;
            for k in 0..3 {
                px[i + k] = (l * c[k] * 255.) as u8;
            }
        }
    }
    for m in marks {
        for d in 0..9usize {
            for (a, b) in [(d, 4), (4, d)] {
                let (x, y) = (m[0] as usize + a, m[1] as usize + b);
                if x >= 4 && y >= 4 && x < n + 4 && y < n + 4 {
                    let i = ((n - 1 - (y - 4)) * n + x - 4) * 3;
                    px[i..i + 3].copy_from_slice(&[0, 120, 255]);
                }
            }
        }
    }
    let file = std::fs::File::create(path).expect("the picture cannot be written");
    let mut p = png::Encoder::new(std::io::BufWriter::new(file), n as u32, n as u32);
    p.set_color(png::ColorType::Rgb);
    p.write_header().and_then(|mut w| w.write_image_data(&px)).expect("the picture cannot be written");
}
