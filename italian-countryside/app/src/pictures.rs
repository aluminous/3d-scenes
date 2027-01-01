//! The pictures inside the library: those of `assets/`, half as large. `tools/pack.py app` makes them.

use italian_countryside::assets::Pictures;
use wgpu::*;
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};

macro_rules! packed {
    ($($name:literal),+ $(,)?) => {
        &[$(
            (concat!($name, "_c.jpg"), include_bytes!(concat!("../assets/", $name, "_c.jpg"))),
            (concat!($name, "_n.jpg"), include_bytes!(concat!("../assets/", $name, "_n.jpg"))),
            (concat!($name, "_m.jpg"), include_bytes!(concat!("../assets/", $name, "_m.jpg"))),
        )+]
    };
}

const FILES: &[(&str, &[u8])] = packed![
    "ground/gravel",
    "ground/stones",
    "ground/moss",
    "ground/soil",
    "ground/thatch",
    "ground/schist",
    "ground/lichen",
    "ground/bark",
    "ground/wood",
    "ground/wall",
    "ground/tiles",
    "ground/clods",
    "ground/face",
    "ground/crag",
    "ground/boulder",
    "ground/sward",
    "plants0",
    "plants1",
];

pub struct Inside;

/// Width, height, and four bytes for each texel.
fn decode(file: &str) -> (u32, u32, Vec<u8>) {
    let (_, bytes) = FILES.iter().find(|f| f.0 == file).unwrap_or_else(|| panic!("{file} is not packed"));
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    let rgba = decoder.decode().expect("a whole picture");
    let (w, h) = decoder.dimensions().expect("its size is known by now");
    (w as u32, h as u32, rgba)
}

impl Pictures for Inside {
    async fn put(&self, file: &str, queue: &Queue, to: &Texture) {
        let (w, _, rgba) = decode(file);
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None };
        queue.write_texture(to.as_image_copy(), &rgba, layout, to.size());
    }

    fn halved(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_packed_at_the_right_size() {
        for file in italian_countryside::assets::files() {
            let (w, h, rgba) = decode(&file);
            let size = if file.starts_with("plants") { 1024 } else { 512 };
            assert_eq!((w, h, rgba.len()), (size, size, (size * size * 4) as usize), "{file}");
        }
    }
}
