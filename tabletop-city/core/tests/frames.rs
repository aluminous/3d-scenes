//! Draws many frames without a graphics card: wgpu checks everything it is told, and does nothing. Any complaint of its
//! validation ends the test.

use tabletop_city::wallpaper::{Input, Wallpaper};
use wgpu::*;

/// A device that does nothing. It offers no more than the scene may ask for.
fn device(features: Features) -> (Device, Queue) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::NOOP;
    d.backend_options.noop.enable = true;
    let adapter = pollster::block_on(Instance::new(d).request_adapter(&Default::default())).expect("no adapter");
    let largest = Limits { max_texture_dimension_2d: 4096, ..adapter.limits() };
    let wanted = DeviceDescriptor {
        required_limits: Limits::downlevel_defaults().using_resolution(largest),
        required_features: features,
        ..Default::default()
    };
    pollster::block_on(adapter.request_device(&wanted)).expect("no device")
}

/// Draws with everything that can change while the wallpaper runs.
fn run(quality: u32, features: Features) {
    let (device, queue) = device(features);
    let format = TextureFormat::Rgba8Unorm;
    let canvas = |(width, height)| {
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
        texture.create_view(&Default::default())
    };
    let river = [0.0, 0.0, 0.0, 0.0, 0.4];
    let first = Input { dt: 0.0, hour: 12.0, settings: &river, page: 0.5, tilt: [0.0; 2] };
    let mut wallpaper = Wallpaper::new(device.clone(), queue, format, quality, &first);
    let mut draw = |size: Option<(u32, u32)>, frames: usize, hour: f32, settings: &[f32]| {
        let size = size.unwrap_or((1080, 2400));
        let target = canvas(wallpaper.resize(size.0, size.1, 2.75, quality));
        for i in 0..frames {
            // the first frame after each change comes after the wallpaper was out of sight
            let dt = if i == 0 { 0.0 } else { 1.0 / 30.0 };
            let page = i as f32 / frames as f32;
            wallpaper.frame(&target, &Input { dt, hour, settings, page, tilt: [page, -page] });
            device.poll(PollType::Poll).expect("the device is gone");
        }
    };
    draw(None, 5, 12.0, &river);
    // the phone is turned while the look spreads and the light changes
    draw(Some((2400, 1080)), 120, 22.0, &[0.0, 0.0, 1.0, 0.0, 0.4]);
    // another city from view to view, then another place with a new view each time
    draw(None, 200, 22.0, &[0.0, 2.0, 1.0, 2.0, 1.0]);
    draw(Some((1, 1)), 3, 19.0, &[3.0, 1.0, 0.0, 1.0, 0.0]);
    // nonsense
    draw(Some((0, 7)), 3, f32::NAN, &[f32::NAN, -1.0, 99.0]);
    draw(None, 3, -1e9, &[]);
}

#[test]
fn a_phone_with_few_features_draws_without_complaints() {
    run(0, Features::empty());
}
#[test]
fn a_better_one_does_too() {
    run(2, Features::SHADER_EARLY_DEPTH_TEST);
}
