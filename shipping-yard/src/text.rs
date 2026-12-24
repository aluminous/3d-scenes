//! Painted markings: fictional line names, ISO-style codes and graffiti,
//! rasterised once into a mask texture array.
use fontdue::{Font, FontSettings};

pub const LW: usize = 1024;
pub const LH: usize = 512;
pub const LAYERS: usize = 8;

const BARLOW: &[u8] = include_bytes!("../assets/fonts/BarlowCondensed-SemiBold.subset.ttf");
const STENCIL: &[u8] = include_bytes!("../assets/fonts/SairaStencilOne.subset.ttf");
const MARKER: &[u8] = include_bytes!("../assets/fonts/PermanentMarker.subset.ttf");

fn font(b: &[u8]) -> Font {
    Font::from_bytes(b, FontSettings { scale: 200.0, ..Default::default() }).expect("bundled font")
}

struct Canvas {
    px: Vec<f32>,
}

impl Canvas {
    /// Draw `s` so its cap height spans `cap` pixels with baseline at `y`.
    /// `sx` stretches horizontally; returns the advance in pixels.
    fn text(
        &mut self,
        f: &Font,
        s: &str,
        x: f32,
        y: f32,
        cap: f32,
        sx: f32,
        slope: f32,
        clip: (usize, usize, usize, usize),
    ) -> f32 {
        let m = f.metrics('H', 100.0);
        let px = cap * 100.0 / m.height.max(1) as f32;
        let mut pen = x;
        for ch in s.chars() {
            let (gm, bmp) = f.rasterize(ch, px);
            if gm.width > 0 {
                let ox = pen + gm.xmin as f32 * sx;
                let oy = y - gm.ymin as f32 - gm.height as f32;
                let w = (gm.width as f32 * sx).ceil() as i32 + 1;
                for j in 0..gm.height as i32 {
                    for i in 0..w {
                        let u = i as f32 / sx;
                        let (u0, fu) = (u.floor() as usize, u.fract());
                        let g =
                            |k: usize| if k < gm.width { bmp[j as usize * gm.width + k] as f32 / 255.0 } else { 0.0 };
                        let c = g(u0) * (1.0 - fu) + g(u0 + 1) * fu;
                        let tx = ox + i as f32;
                        let ty = oy + j as f32 + (tx - x) * slope;
                        if tx < 0.0 || ty < 0.0 {
                            continue;
                        }
                        let (tx, ty) = (tx as usize, ty as usize);
                        if tx >= clip.0 && ty >= clip.1 && tx < clip.2 && ty < clip.3 {
                            let p = &mut self.px[ty * LW + tx];
                            *p = p.max(c);
                        }
                    }
                }
            }
            pen += gm.advance_width * sx;
        }
        pen - x
    }
    fn width(f: &Font, s: &str, cap: f32) -> f32 {
        let m = f.metrics('H', 100.0);
        let px = cap * 100.0 / m.height.max(1) as f32;
        s.chars().map(|c| f.metrics(c, px).advance_width).sum()
    }
    fn rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        for y in y0..y1.min(LH) {
            for x in x0..x1.min(LW) {
                self.px[y * LW + x] = 1.0;
            }
        }
    }
}

/// Builds every layer: the top half is the long-side logo (4:1), bottom left
/// is the data panel for the right-hand door, bottom right is graffiti.
pub fn liveries() -> Vec<Vec<u8>> {
    let (bar, sten, mark) = (font(BARLOW), font(STENCIL), font(MARKER));
    let lines: [(&str, &str, usize, &str); LAYERS] = [
        ("KORALINE", "KRLU 482913 4", 0, "BLOOM"),
        ("OSTRAL", "OSTU 730188 2", 1, "STILL HERE"),
        ("TIDEMARK", "TDMU 159046 7", 0, "SLOW TIDE"),
        ("HALCYON", "HCNU 604271 5", 1, "AFTER US"),
        ("MONSOON", "MSNU 317750 9", 0, "GROW"),
        ("PELAGIA", "PLGU 226834 1", 1, "NO SHIPS"),
        ("VERANO", "VRNU 948102 6", 0, "LUSH"),
        ("", "QYRU 551907 3", 1, "LET IT GROW"),
    ];
    lines
        .iter()
        .enumerate()
        .map(|(k, (name, code, style, tag))| {
            let mut c = Canvas { px: vec![0.0; LW * LH] };
            if !name.is_empty() {
                let f = if *style == 1 { &sten } else { &bar };
                let cap = 150.0;
                let w = Canvas::width(f, name, cap);
                let sx = (880.0 / w).clamp(0.6, 1.9);
                let x = 512.0 - w * sx * 0.5;
                c.text(f, name, x, 196.0, cap, sx, 0.0, (0, 0, LW, 256));
                if k % 3 == 0 {
                    c.rect(72, 214, 952, 224);
                } else if k % 3 == 1 {
                    c.rect(72, 20, 952, 30);
                    c.rect(72, 214, 952, 224);
                }
            }
            // data panel, 512 x 256 texels for a square metre of door
            let clip = (0, 256, 512, 512);
            c.text(&bar, code, 34.0, 256.0 + 40.0, 26.0, 2.0, 0.0, clip);
            c.text(&bar, "22G1", 340.0, 256.0 + 76.0, 26.0, 2.0, 0.0, clip);
            let rows = [
                ("MAX. GROSS", "30,480 KG"),
                ("", "67,200 LB"),
                ("TARE", "2,230 KG"),
                ("", "4,920 LB"),
                ("NET", "28,250 KG"),
                ("", "62,280 LB"),
                ("CU. CAP.", "33.2 CU.M"),
            ];
            for (i, (a, b)) in rows.iter().enumerate() {
                let y = 256.0 + 122.0 + i as f32 * 19.5;
                c.text(&bar, a, 40.0, y, 11.5, 2.0, 0.0, clip);
                c.text(&bar, b, 270.0, y, 11.5, 2.0, 0.0, clip);
            }
            // graffiti
            let cap = 104.0;
            let w = Canvas::width(&mark, tag, cap);
            let sx = (430.0 / w).clamp(0.45, 1.5);
            c.text(&mark, tag, 768.0 - w * sx * 0.5, 256.0 + 180.0, cap, sx, -0.055, (520, 262, 1018, 508));
            // a light blur turns coverage into something the shader can re-sharpen
            let mut out = vec![0u8; LW * LH];
            for y in 0..LH {
                for x in 0..LW {
                    let mut s = 0.0;
                    let mut n = 0.0;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                            if xx >= 0 && yy >= 0 && (xx as usize) < LW && (yy as usize) < LH {
                                let w = if dx == 0 && dy == 0 {
                                    4.0
                                } else if dx == 0 || dy == 0 {
                                    2.0
                                } else {
                                    1.0
                                };
                                s += c.px[yy as usize * LW + xx as usize] * w;
                                n += w;
                            }
                        }
                    }
                    out[y * LW + x] = (s / n * 255.0 + 0.5) as u8;
                }
            }
            out
        })
        .collect()
}
