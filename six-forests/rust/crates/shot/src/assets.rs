//! Reads the material atlases and scanned models from a folder.
use forest::gpu::{
    kit::Gpu,
    textures::{Atlas, Sources, picture},
};
use std::path::Path;
use zune_jpeg::{
    JpegDecoder,
    zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions},
};

/// The three source pictures of an atlas, decoded side by side.
pub fn atlas(gpu: &Gpu, folder: &Path, atlas: Atlas) -> Sources {
    let pictures = std::thread::scope(|scope| {
        let jobs = ["c", "n", "m"].map(|kind| {
            let path = folder.join(format!("{}_{kind}.jpg", atlas.name));
            scope.spawn(move || decode(&path))
        });
        jobs.map(|job| job.join().expect("decoder thread"))
    });
    let [color, normal, mask] = pictures.map(|(w, h, rgba)| picture(gpu, w, h, &rgba));
    Sources { color, normal, mask }
}

fn decode(path: &Path) -> (u32, u32, Vec<u8>) {
    let file = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(file), options);
    let rgba = decoder.decode().unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (w, h) = decoder.dimensions().expect("size is known after decoding");
    (w as u32, h as u32, rgba)
}
