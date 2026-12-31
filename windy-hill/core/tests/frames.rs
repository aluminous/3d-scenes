//! Draws some frames without a graphics card: wgpu checks all shaders and everything else that it is told, and does nothing. Any
//! complaint of its validation ends the test.

use wgpu::*;
use windy_hill::wallpaper::{Input, Moves, Wallpaper};

/// A device that does nothing. It offers no more than the scene may ask for.
fn device() -> (Device, Queue) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::NOOP;
    d.backend_options.noop.enable = true;
    let adapter = pollster::block_on(Instance::new(d).request_adapter(&Default::default())).expect("no adapter");
    let largest = Limits { max_texture_dimension_2d: 4096, ..adapter.limits() };
    let required_limits = Limits::downlevel_defaults().using_resolution(largest);
    let wanted = DeviceDescriptor { required_limits, ..Default::default() };
    pollster::block_on(adapter.request_device(&wanted)).expect("no device")
}

/// Every place once, by day and at night, with ink and without, while a hand stirs the grass.
fn run(quality: u32, format: TextureFormat) {
    let (device, queue) = device();
    let input = Input { dt: 0., hour: 12., settings: &[], page: 0.5, tilt: [0.; 2], touch: None, moves: None };
    let mut hill = Wallpaper::new(device.clone(), queue, format, quality, &input);
    let (width, height) = hill.resize(540, 1200, 2., quality);
    let texture = device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target = texture.create_view(&Default::default());
    for i in 0..40 {
        let settings = [(i / 4) as f32, 0.9, (i % 3 / 2) as f32];
        let hand = Moves { on: 1, at: [0.5, 0.8], held: 1, fingers: [[0.5, 0.8, 1.]; 2], ..Moves::default() };
        let (dt, hour) = (if i % 4 == 0 { 0. } else { 0.05 }, if i % 8 < 4 { 12. } else { 23. });
        let moves = (i % 4 == 3).then_some(&hand);
        hill.frame(&target, &Input { dt, hour, settings: &settings, moves, ..input });
        device.poll(PollType::Poll).expect("the device is gone");
    }
}

#[test]
fn low_quality_draws_without_complaints() {
    run(0, TextureFormat::Rgba8Unorm);
}
#[test]
fn high_quality_and_a_bright_screen_do_too() {
    run(2, TextureFormat::Rgba16Float);
}
