//! Apple's MetalFX between two passes of wgpu: a picture of few pixels becomes one of many.
//! There are two kinds. `Temporal` puts many pictures together, each taken from a slightly different spot, and wants to know how
//! far everything is away and where it was before. `Spatial` makes do with the one picture.
//!
//! Everything is here on every system, so that no scene has to ask on which one it runs. Off a Mac `can` is false and there are no scalers.
use wgpu::*;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as system;
#[cfg(not(target_os = "macos"))]
mod none;
#[cfg(not(target_os = "macos"))]
use none as system;

/// What the texture that a scaler writes to has to allow. Those that it reads need what every picture of a pass has.
pub const OUTPUT: TextureUsages = TextureUsages::STORAGE_BINDING
    .union(TextureUsages::RENDER_ATTACHMENT)
    .union(TextureUsages::TEXTURE_BINDING);

/// Whether this graphics chip can do both kinds.
pub fn can(device: &Device) -> bool {
    system::can(device)
}

/// MetalFX needs a command buffer of its own, so a frame falls into two halves. Whatever is written to a buffer after this is only there for the second one.
fn between(
    device: &Device,
    queue: &Queue,
    encoder: &mut CommandEncoder,
    scaled: Option<CommandBuffer>,
) {
    let before = std::mem::replace(encoder, device.create_command_encoder(&Default::default()));
    queue.submit([before.finish()].into_iter().chain(scaled));
}

/// wgpu empties a texture when it is first read, unless it has seen something written to it. It does not see what MetalFX writes.
fn begin(device: &Device, queue: &Queue, to: &Texture) {
    let mut encoder = device.create_command_encoder(&Default::default());
    let (view, ops) = (
        &to.create_view(&Default::default()),
        Operations {
            load: LoadOp::Clear(Color::BLACK),
            store: StoreOp::Store,
        },
    );
    encoder.begin_render_pass(&RenderPassDescriptor {
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops,
        })],
        ..Default::default()
    });
    queue.submit([encoder.finish()]);
}

/// How the numbers in the picture that `Spatial` reads stand for light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// As a screen takes them, from 0 to 1.
    Shown = 0,
    /// Light as it is, with no upper end.
    Open = 2,
}

/// Enlarges one picture by itself.
pub struct Spatial(system::Scaler);
impl Spatial {
    /// From all of `from` to all of `to`. None if MetalFX does not do this, for example because of the formats.
    pub fn new(
        device: &Device,
        queue: &Queue,
        from: &Texture,
        to: &Texture,
        light: Light,
    ) -> Option<Self> {
        begin(device, queue, to);
        system::spatial(device, queue, from, to, light).map(Self)
    }
    /// Between two passes. What `encoder` holds is handed in first, and it is an empty one afterwards: see `between`.
    pub fn run(&self, device: &Device, queue: &Queue, encoder: &mut CommandEncoder) {
        between(device, queue, encoder, self.0.run(device, None))
    }
}

/// What `Temporal` reads. All have the same size.
#[derive(Clone, Copy)]
pub struct Seen<'a> {
    /// Light as it is, before any tone curve.
    pub color: &'a Texture,
    /// Any number that is larger the farther away something is, or with `near_is_large` the other way round: a depth buffer, or 1 / distance.
    pub depth: &'a Texture,
    pub near_is_large: bool,
    /// Where each point was in the picture before, less where it is now, without the shift of either picture. In units of `Shot::way`.
    pub ways: &'a Texture,
}

/// What changes from picture to picture.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    /// How far beside the middle of a pixel this picture was taken, in pixels, -0.5 to 0.5, to the right and down.
    pub shift: [f32; 2],
    /// What 1 in `Seen::ways` comes to in pixels of the small picture, to the right and down.
    pub way: [f32; 2],
    /// Nothing is known of the pictures before. That is so for the first one in any case.
    pub fresh: bool,
}

/// Makes a large picture of many small ones.
pub struct Temporal {
    scaler: system::Scaler,
    used: std::sync::atomic::AtomicBool,
}
impl Temporal {
    /// None if MetalFX does not do this: it enlarges up to three times along an edge.
    pub fn new(device: &Device, queue: &Queue, seen: Seen, to: &Texture) -> Option<Self> {
        begin(device, queue, to);
        system::temporal(device, queue, seen, to).map(|scaler| Self {
            scaler,
            used: false.into(),
        })
    }
    /// Between two passes. What `encoder` holds is handed in first, and it is an empty one afterwards: see `between`.
    pub fn run(&self, device: &Device, queue: &Queue, encoder: &mut CommandEncoder, shot: Shot) {
        let first = !self.used.swap(true, std::sync::atomic::Ordering::Relaxed);
        between(
            device,
            queue,
            encoder,
            self.scaler.run(
                device,
                Some(Shot {
                    fresh: shot.fresh || first,
                    ..shot
                }),
            ),
        );
    }
}

/// What the last pass of a scene needs to let the sun and lamps be brighter than a white page: `above` and `brighter`, for the head of its shader. If the picture has
/// 8 or 10 bits to a color, there is nothing beyond white, and both leave everything as it is.
/// Values are those of sRGB, going on beyond 1, up to `PEAK` in light. Whoever shows the picture fits that to what the screen can do just now.
pub fn brighter(picture: TextureFormat) -> String {
    format!(
        "const BRIGHTER: bool = {};\n{}",
        picture == TextureFormat::Rgba16Float,
        include_str!("brighter.wgsl")
    )
}
/// The brightest that it gets, where a white page is 1: in light, and as a value of the picture.
pub const PEAK: f32 = 4.0;
pub const PEAK_VALUE: f32 = 1.8248;
