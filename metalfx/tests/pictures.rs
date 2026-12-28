//! Draws a pattern that is known everywhere with too few pixels, and looks at what MetalFX makes of it.
#![cfg(target_os = "macos")]
use metalfx::*;
use wgpu::*;

const SMALL: [u32; 2] = [160, 100];
const LARGE: [u32; 2] = [320, 200];

fn half(v: f32) -> [u8; 2] {
    let b = v.to_bits();
    let (sign, e, m) = (
        (b >> 16 & 0x8000) as u16,
        (b >> 23 & 255) as i32 - 112,
        (b >> 13 & 1023) as u16,
    );
    (if e <= 0 {
        sign
    } else {
        sign | (e as u16) << 10 | m
    })
    .to_le_bytes()
}
fn unhalf(b: &[u8]) -> f32 {
    let h = u16::from_le_bytes([b[0], b[1]]);
    let (e, m) = ((h >> 10 & 31) as i32, (h & 1023) as f32 / 1024.0);
    (if h >> 15 == 0 { 1.0 } else { -1.0 })
        * if e == 0 {
            m * 2f32.powi(-14)
        } else {
            (1.0 + m) * 2f32.powi(e - 15)
        }
}

struct Chip {
    device: Device,
    queue: Queue,
}
impl Chip {
    /// None on a computer without MetalFX, as in most places where tests run by themselves.
    fn open() -> Option<Self> {
        let mut how = InstanceDescriptor::new_without_display_handle();
        how.backends = Backends::METAL;
        let adapter =
            pollster::block_on(Instance::new(how).request_adapter(&Default::default())).ok()?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default())).ok()?;
        can(&device).then_some(Chip { device, queue })
    }
    fn texture(
        &self,
        [width, height]: [u32; 2],
        format: TextureFormat,
        usage: TextureUsages,
    ) -> Texture {
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        self.device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
    fn read_by_passes(&self, format: TextureFormat) -> Texture {
        self.texture(
            SMALL,
            format,
            TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST,
        )
    }
    fn output(&self) -> Texture {
        self.texture(
            LARGE,
            TextureFormat::Rgba16Float,
            OUTPUT | TextureUsages::COPY_SRC,
        )
    }
    fn write(&self, t: &Texture, bytes: &[u8]) {
        let row = bytes.len() as u32 / t.height();
        self.queue.write_texture(
            t.as_image_copy(),
            bytes,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
            t.size(),
        );
    }
    fn read(&self, t: &Texture) -> Vec<f32> {
        let row = (t.width() * 8).next_multiple_of(256);
        let b = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (row * t.height()) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &b,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            t.size(),
        );
        self.queue.submit([e.finish()]);
        b.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        self.device
            .poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .unwrap();
        let all = b.slice(..).get_mapped_range().unwrap();
        all.chunks(row as usize)
            .flat_map(|r| {
                r[..t.width() as usize * 8]
                    .chunks(8)
                    .map(unhalf)
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// Slanted bars that are finer than the small picture can show, from 0 to 1. In pixels of the small picture.
fn bars(x: f32, y: f32) -> f32 {
    0.5 + 0.4 * (x * 2.1 + y * 0.9).sin() * (y * 1.7 - x * 0.4).cos()
}
fn pixels([w, h]: [u32; 2], f: impl Fn(f32, f32) -> f32) -> Vec<f32> {
    (0..w * h)
        .map(|i| f((i % w) as f32 + 0.5, (i / w) as f32 + 0.5))
        .collect()
}
fn halton(mut i: u32, base: u32) -> f32 {
    let (mut part, mut sum) = (1.0, 0.0);
    while i > 0 {
        part /= base as f32;
        sum += part * (i % base) as f32;
        i /= base;
    }
    sum
}
/// How far apart two large pictures are, away from the edges.
fn apart(a: &[f32], b: &[f32]) -> f32 {
    let w = LARGE[0] as usize;
    let inside = |i: &usize| {
        (40..w - 40).contains(&(i % w)) && (40..LARGE[1] as usize - 40).contains(&(i / w))
    };
    let all: Vec<_> = (0..a.len())
        .filter(inside)
        .map(|i| (a[i] - b[i]).abs())
        .collect();
    all.iter().sum::<f32>() / all.len() as f32
}

/// `step`: how far the pattern goes from picture to picture. `signs`: of what MetalFX is told about the shift and the way.
fn temporal(chip: &Chip, step: [f32; 2], signs: [f32; 2]) -> f32 {
    let color = chip.read_by_passes(TextureFormat::Rgba16Float);
    let depth = chip.read_by_passes(TextureFormat::R32Float);
    let ways = chip.read_by_passes(TextureFormat::Rgba16Float);
    let to = chip.output();
    let scaler = Temporal::new(
        &chip.device,
        &chip.queue,
        Seen {
            color: &color,
            depth: &depth,
            near_is_large: true,
            ways: &ways,
        },
        &to,
    )
    .expect("a scaler");
    chip.write(
        &depth,
        &pixels(SMALL, |_, _| 0.1)
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    // as a part of the picture, to have a unit
    let way = [
        half(-step[0] / SMALL[0] as f32),
        half(-step[1] / SMALL[1] as f32),
        half(0.0),
        half(0.0),
    ]
    .concat();
    chip.write(&ways, &way.repeat((SMALL[0] * SMALL[1]) as usize));
    let last = 40;
    for n in 0..=last {
        let at = step.map(|s| s * n as f32);
        let shift = [2, 3].map(|b| halton(n % 32 + 1, b) - 0.5);
        let seen = pixels(SMALL, |x, y| {
            bars(x + shift[0] - at[0], y + shift[1] - at[1])
        });
        chip.write(
            &color,
            &seen
                .iter()
                .flat_map(|v| [half(*v), half(*v), half(*v), half(1.0)].concat())
                .collect::<Vec<_>>(),
        );
        let mut e = chip.device.create_command_encoder(&Default::default());
        let shot = Shot {
            shift: shift.map(|s| s * signs[0]),
            way: SMALL.map(|n| n as f32 * signs[1]),
            fresh: n == 0,
        };
        scaler.run(&chip.device, &chip.queue, &mut e, shot);
        chip.queue.submit([e.finish()]);
    }
    let at = step.map(|s| s * last as f32);
    apart(
        &chip.read(&to),
        &pixels(LARGE, |x, y| bars(x / 2.0 - at[0], y / 2.0 - at[1])),
    )
}

#[test]
fn many_pictures_show_what_one_cannot() {
    let Some(chip) = Chip::open() else { return };
    for step in [[0.0, 0.0], [0.7, 0.3]] {
        let all = [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]]
            .map(|signs| temporal(&chip, step, signs));
        println!(
            "{step:?}: right {:.4}, shift turned round {:.4}, way turned round {:.4}, both {:.4}",
            all[0], all[1], all[2], all[3]
        );
        assert!(all[0] < all[1] * 0.8, "shift");
        if step != [0.0; 2] {
            assert!(all[0] < all[2] * 0.8, "way");
        }
    }
}

#[test]
fn one_picture_is_enlarged_in_its_place() {
    let Some(chip) = Chip::open() else { return };
    let (from, to) = (
        chip.read_by_passes(TextureFormat::Rgba16Float),
        chip.output(),
    );
    // coarse enough for the small picture; brighter than white at its best
    let wave = |x: f32, y: f32| 1.2 + (x * 0.2 + y * 0.1).sin();
    for (light, much) in [(Light::Open, 1.0), (Light::Shown, 0.4)] {
        chip.write(
            &from,
            &pixels(SMALL, |x, y| wave(x, y) * much)
                .iter()
                .flat_map(|v| [half(*v), half(*v), half(*v), half(1.0)].concat())
                .collect::<Vec<_>>(),
        );
        let scaler = Spatial::new(&chip.device, &chip.queue, &from, &to, light).expect("a scaler");
        let mut e = chip.device.create_command_encoder(&Default::default());
        scaler.run(&chip.device, &chip.queue, &mut e);
        chip.queue.submit([e.finish()]);
        let far = apart(
            &chip.read(&to),
            &pixels(LARGE, |x, y| wave(x / 2.0, y / 2.0) * much),
        );
        println!("{light:?}: {far:.4}");
        assert!(far < 0.03, "{light:?}: {far}");
    }
}

#[test]
fn what_it_cannot_do_is_refused() {
    let Some(chip) = Chip::open() else { return };
    let (from, to) = (
        chip.read_by_passes(TextureFormat::Rgba16Float),
        chip.output(),
    );
    assert!(Spatial::new(&chip.device, &chip.queue, &to, &from, Light::Shown).is_none());
}
