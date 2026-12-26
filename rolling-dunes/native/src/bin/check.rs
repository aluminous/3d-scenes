//! Makes the three calls of the wallpaper app with odd sizes, hours and settings, one after another, as a phone might.
//! Ends with an error if the graphics driver complains or anything panics.

use rolling_dunes::wallpaper::{Input, Wallpaper};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use wgpu::*;

const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

fn main() {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("no graphics device");
    let limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
    let wanted = DeviceDescriptor { required_limits: limits, ..Default::default() };
    let (device, queue) = pollster::block_on(adapter.request_device(&wanted)).expect("no graphics device");
    let wrong = Arc::new(AtomicUsize::new(0));
    let count = wrong.clone();
    device.on_uncaptured_error(Arc::new(move |e: Error| {
        eprintln!("{e}");
        count.fetch_add(1, Ordering::Relaxed);
    }));

    let nan = f32::NAN;
    let plain =
        Input { dt: 1. / 30., hour: 17., settings: &[0., 0.5, 0.25, 0.], page: 0.5, tilt: [0.; 2], touch: None };
    let odd = [
        ("plain", plain),
        ("back again", Input { dt: 0., ..plain }),
        ("another place", Input { settings: &[4., 1., 1., 1.], ..plain }),
        ("finger", Input { settings: &[5., 0.5, 0.2, 0.], touch: Some([0.5, 0.8]), ..plain }),
        ("finger off the picture", Input { touch: Some([9., -4.]), ..plain }),
        ("finger nowhere", Input { touch: Some([nan, nan]), ..plain }),
        ("another each time", Input { settings: &[8., 0., 0., 0.], dt: 0., ..plain }),
        ("no such place", Input { settings: &[99., 7., -3., 5.], ..plain }),
        ("below zero", Input { settings: &[-3., nan, nan, nan], ..plain }),
        ("no settings", Input { settings: &[], ..plain }),
        ("midnight", Input { hour: 0., ..plain }),
        ("24", Input { hour: 24., ..plain }),
        ("no hour", Input { hour: nan, ..plain }),
        ("sunrise", Input { hour: 6., page: 0., tilt: [1., 1.], ..plain }),
        ("sunset", Input { hour: 18., page: 1., tilt: [-1., -1.], ..plain }),
        ("far off", Input { hour: -1e9, page: nan, tilt: [nan, 1e30], ..plain }),
        ("long wait", Input { dt: 1e6, ..plain }),
        ("time runs back", Input { dt: -5., ..plain }),
    ];
    let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 7, &odd[8].1);
    let sizes = [(180, 390, 2.6), (1, 1, 1.), (1, 900, 3.), (700, 3, 0.), (333, 217, nan), (0, 0, 2.)];
    for (n, (wide, high, density)) in sizes.into_iter().enumerate() {
        let size = w.resize(wide, high, density, n as u32 % 4);
        assert!(size.0 > 0 && size.1 > 0);
        let t = device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = t.create_view(&Default::default());
        for (name, input) in odd.iter().skip(if n > 1 { 5 } else { 0 }) {
            let before = wrong.load(Ordering::Relaxed);
            w.frame(&view, input);
            device.poll(PollType::wait_indefinitely()).expect("the device is gone");
            assert_eq!(before, wrong.load(Ordering::Relaxed), "{name} at {size:?}");
        }
        println!("{wide} x {high}: fine, drawn at {} x {}", size.0, size.1);
    }
}
