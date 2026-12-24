//! Compares pictures of the same names in two folders:
//!
//!     compare FOLDER_A FOLDER_B [FOLDER_OUT] [name ...]
//!
//! prints how much they differ on average (of 255), how many pixels differ by more than 16, and where most of it is.
//! With a third folder it writes A, B and eight times the difference side by side.

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

struct Picture {
    size: [usize; 2],
    /// three bytes to the pixel
    data: Vec<u8>,
}

fn load(path: &Path) -> Option<Picture> {
    let mut reader = png::Decoder::new(BufReader::new(File::open(path).ok()?)).read_info().ok()?;
    let mut data = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut data).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let n = info.color_type.samples();
    let data = data.chunks_exact(n).take(w * h).flat_map(|p| [p[0], p[1 % n.min(3)], p[2 % n.min(3)]]).collect();
    Some(Picture { size: [w, h], data })
}
fn save(path: &Path, size: [usize; 2], data: &[u8]) {
    let file = BufWriter::new(File::create(path).expect("cannot write the difference"));
    let mut png = png::Encoder::new(file, size[0] as u32, size[1] as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header().and_then(|mut w| w.write_image_data(data)).expect("cannot write the difference");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [a, b, more @ ..] = args.as_slice() else { panic!("which two folders?") };
    let (out, names) = more.split_first().map_or((None, more), |(o, n)| (Some(o), n));
    let mut all: Vec<String> = std::fs::read_dir(a)
        .expect("the first folder")
        .filter_map(|f| f.ok()?.file_name().into_string().ok()?.strip_suffix(".png").map(str::to_owned))
        .filter(|n| names.is_empty() || names.contains(n))
        .collect();
    all.sort();
    if let Some(out) = out {
        std::fs::create_dir_all(out).expect("the folder for the differences");
    }
    for name in all {
        let file = format!("{name}.png");
        let (Some(p), Some(q)) = (load(&Path::new(a).join(&file)), load(&Path::new(b).join(&file))) else {
            println!("{name}: missing");
            continue;
        };
        if p.size != q.size {
            println!("{name}: sizes differ, {:?} and {:?}", p.size, q.size);
            continue;
        }
        let [w, h] = p.size;
        let apart: Vec<u8> = p.data.iter().zip(&q.data).map(|(x, y)| x.abs_diff(*y)).collect();
        let mean = apart.iter().map(|d| f64::from(*d)).sum::<f64>() / apart.len() as f64;
        let far = apart.chunks_exact(3).filter(|d| d.iter().any(|v| *v > 16)).count() as f64 / (w * h) as f64;
        // in which of 8 x 5 parts of the picture is it worst?
        let mut parts = [[0.0f64; 8]; 5];
        for (i, d) in apart.chunks_exact(3).enumerate() {
            let sum = f64::from(d[0]) + f64::from(d[1]) + f64::from(d[2]);
            parts[(i / w) * 5 / h][(i % w) * 8 / w] += sum / (3 * w * h / 40) as f64;
        }
        let worst = (0..40).max_by(|i, j| parts[i / 8][i % 8].total_cmp(&parts[j / 8][j % 8])).unwrap_or(0);
        let (x, y) = (worst % 8, worst / 8);
        println!("{name}: {mean:.3} on average, {:.2}% far off, worst {:.2} at {x}/{y}", far * 100.0, parts[y][x]);
        if let Some(out) = out {
            let mut sheet = Vec::with_capacity(w * h * 9);
            let bright: Vec<u8> = apart.iter().map(|d| d.saturating_mul(8)).collect();
            for y in 0..h {
                for picture in [&p.data, &q.data, &bright] {
                    sheet.extend_from_slice(&picture[y * w * 3..(y + 1) * w * 3]);
                }
            }
            save(&Path::new(out).join(&file), [w * 3, h], &sheet);
        }
    }
}
