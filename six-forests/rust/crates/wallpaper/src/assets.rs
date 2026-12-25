//! The pictures and models inside the library, made by `tools/wallpaper-assets.py`.
use forest::gpu::{
    kit::Gpu,
    textures::{Atlas, BARK, GROUND, LEAF, Sources, picture},
};
use image_webp::{UpsamplingMethod, WebPDecodeOptions, WebPDecoder};
use std::io::Cursor;

/// An atlas and its three files: colour; slopes and roughness; height (or cut-out) and occlusion.
type Packed = (Atlas, [&'static [u8]; 3]);

macro_rules! packed {
    ($atlas:expr, $name:literal) => {
        (
            $atlas,
            [
                include_bytes!(concat!("../assets/", $name, "_c.webp")),
                include_bytes!(concat!("../assets/", $name, "_n.webp")),
                include_bytes!(concat!("../assets/", $name, "_m.webp")),
            ],
        )
    };
}

pub const ATLASES: [Packed; 3] = [packed!(LEAF, "leaf"), packed!(BARK, "bark"), packed!(GROUND, "ground")];
const MODELS: &[u8] = include_bytes!("../assets/models.json.z");

/// The text of `models.json`.
pub fn models() -> String {
    let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(MODELS).expect("models.json.z is whole");
    String::from_utf8(bytes).expect("models.json is text")
}

/// The three pictures of an atlas, on the graphics device.
pub fn sources(gpu: &Gpu, [color, normal, mask]: [&[u8]; 3]) -> Sources {
    let upload = |(width, height, rgba): Texels| picture(gpu, width, height, &rgba);
    Sources { color: upload(coloured(color)), normal: upload(stacked::<3>(normal)), mask: upload(stacked::<2>(mask)) }
}

/// Width, height, and four bytes for each texel.
type Texels = (u32, u32, Vec<u8>);

/// Red, green and blue. `smooth` blends the colours, of which WebP has only one for every four texels.
fn decode(file: &[u8], smooth: bool) -> (u32, u32, Vec<u8>) {
    let mut options = WebPDecodeOptions::default();
    options.lossy_upsampling = if smooth { UpsamplingMethod::Bilinear } else { UpsamplingMethod::Simple };
    let mut decoder = WebPDecoder::new_with_options(Cursor::new(file), options).expect("a WebP picture");
    let (width, height) = decoder.dimensions();
    let mut rgb = vec![0; decoder.output_buffer_size().expect("a picture that fits in memory")];
    decoder.read_image(&mut rgb).expect("a whole picture");
    assert_eq!(rgb.len(), (width * height * 3) as usize, "a picture without alpha");
    (width, height, rgb)
}

fn coloured(file: &[u8]) -> Texels {
    let (width, height, rgb) = decode(file, true);
    (width, height, rgb.as_chunks().0.iter().flat_map(|&[r, g, b]| [r, g, b, 255]).collect())
}

/// A picture whose `N` channels lie below each other in shades of grey.
fn stacked<const N: usize>(file: &[u8]) -> Texels {
    let (width, height, grey) = decode(file, false);
    let mut rgba = vec![255; grey.len() / 3 / N * 4];
    for (channel, part) in grey.chunks_exact(grey.len() / N).enumerate() {
        for (texel, shade) in rgba.chunks_exact_mut(4).zip(part.chunks_exact(3)) {
            texel[channel] = shade[1];
        }
    }
    (width, height / N as u32, rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_unpacks_to_the_size_of_its_atlas() {
        for (atlas, [color, normal, mask]) in ATLASES {
            let rows = atlas.layers.div_ceil(atlas.columns);
            for (width, height, rgba) in [coloured(color), stacked::<3>(normal), stacked::<2>(mask)] {
                assert_eq!((width, height), (atlas.columns * 512, rows * 512), "{}", atlas.name);
                assert_eq!(rgba.len(), (width * height * 4) as usize);
            }
        }
        assert!(grow::scans::Scans::parse(&models()).is_ok());
    }
}
