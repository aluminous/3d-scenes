//! Reads the material atlases and scanned models from a folder.
use forest::gpu::{
    kit::Gpu,
    textures::{Atlas, Sources},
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
    let [color, normal, mask] = pictures.map(|(w, h, rgba)| upload(gpu, w, h, &rgba));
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

fn upload(gpu: &Gpu, width: u32, height: u32, rgba: &[u8]) -> wgpu::Texture {
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas picture"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let layout =
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) };
    gpu.queue.write_texture(texture.as_image_copy(), rgba, layout, size);
    texture
}
