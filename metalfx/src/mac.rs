//! The calls into the framework. It has no crate of its own among the dependencies, and what is needed of it is little.
use crate::{Light, Seen, Shot};
use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, ProtocolObject},
};
use objc2_metal::{MTLCommandBuffer, MTLDevice, MTLPixelFormat, MTLTexture};
use wgpu::{hal::api::Metal, CommandBuffer, Device, Queue, Texture};

#[link(name = "MetalFX", kind = "framework")]
extern "C" {}

const TEMPORAL: &std::ffi::CStr = c"MTLFXTemporalScalerDescriptor";
const SPATIAL: &std::ffi::CStr = c"MTLFXSpatialScalerDescriptor";

pub fn can(device: &Device) -> bool {
    // Safety: the device lives through this, and both classes have this call.
    let Some(device) = (unsafe { device.as_hal::<Metal>() }) else {
        return false;
    };
    let raw: &ProtocolObject<dyn MTLDevice> = device.raw_device();
    [TEMPORAL, SPATIAL].into_iter().all(|name| {
        AnyClass::get(name).is_some_and(|c| unsafe { msg_send![c, supportsDevice: raw] })
    })
}

/// Metal's own side of a texture.
fn raw<R>(t: &Texture, f: impl FnOnce(&ProtocolObject<dyn MTLTexture>) -> R) -> Option<R> {
    // Safety: only looked at, or named in a command, while wgpu keeps it.
    unsafe { t.as_hal::<Metal>() }.map(|t| f(t.raw_handle()))
}
fn format(t: &Texture) -> Option<MTLPixelFormat> {
    raw(t, |t| t.pixelFormat())
}

/// Either kind. Metal is told not to keep what its commands use, so this does: the textures, and itself until the chip is done with it.
pub struct Scaler {
    inner: Option<Inner>,
    queue: Queue,
}
struct Inner {
    scaler: Retained<AnyObject>,
    _textures: Vec<Texture>,
}
// Safety: a scaler belongs to no thread. It is used by one at a time, as `run` needs an encoder, and that belongs to one.
unsafe impl Send for Inner {}
unsafe impl Sync for Inner {}

impl Drop for Scaler {
    fn drop(&mut self) {
        let inner = self.inner.take();
        self.queue.on_submitted_work_done(move || drop(inner));
    }
}

/// A descriptor with what both kinds have.
fn describe(name: &std::ffi::CStr, from: &Texture, to: &Texture) -> Option<Retained<AnyObject>> {
    let class = AnyClass::get(name)?;
    let (color, output) = (format(from)?, format(to)?);
    // Safety: all as MetalFX declares it.
    unsafe {
        let d: Retained<AnyObject> = msg_send![class, new];
        let _: () = msg_send![&d, setColorTextureFormat: color];
        let _: () = msg_send![&d, setOutputTextureFormat: output];
        let _: () = msg_send![&d, setInputWidth: from.width() as usize];
        let _: () = msg_send![&d, setInputHeight: from.height() as usize];
        let _: () = msg_send![&d, setOutputWidth: to.width() as usize];
        let _: () = msg_send![&d, setOutputHeight: to.height() as usize];
        Some(d)
    }
}
/// It only enlarges, and ends the program over anything else.
fn fits(from: &Texture, to: &Texture, most: f32) -> bool {
    [(from.width(), to.width()), (from.height(), to.height())]
        .into_iter()
        .all(|(a, b)| a <= b && b as f32 <= a as f32 * most)
}

pub fn spatial(
    device: &Device,
    queue: &Queue,
    from: &Texture,
    to: &Texture,
    light: Light,
) -> Option<Scaler> {
    if !fits(from, to, f32::MAX) {
        return None;
    }
    let d = describe(SPATIAL, from, to)?;
    // Safety: as above. The textures stay as long as the scaler.
    unsafe {
        let _: () = msg_send![&d, setColorProcessingMode: light as isize];
        let scaler: Option<Retained<AnyObject>> = {
            let device = device.as_hal::<Metal>()?;
            let raw: &ProtocolObject<dyn MTLDevice> = device.raw_device();
            msg_send![&d, newSpatialScalerWithDevice: raw]
        };
        let scaler = scaler?;
        raw(from, |t| {
            let _: () = msg_send![&scaler, setColorTexture: t];
        })?;
        raw(to, |t| {
            let _: () = msg_send![&scaler, setOutputTexture: t];
        })?;
        Some(Scaler {
            inner: Some(Inner {
                scaler,
                _textures: vec![from.clone(), to.clone()],
            }),
            queue: queue.clone(),
        })
    }
}

pub fn temporal(device: &Device, queue: &Queue, seen: Seen, to: &Texture) -> Option<Scaler> {
    if !fits(seen.color, to, 3.0) {
        return None;
    }
    let d = describe(TEMPORAL, seen.color, to)?;
    let (depth, ways) = (format(seen.depth)?, format(seen.ways)?);
    // Safety: as above.
    unsafe {
        let _: () = msg_send![&d, setDepthTextureFormat: depth];
        let _: () = msg_send![&d, setMotionTextureFormat: ways];
        // scenes are lit from starlight to noon
        let _: () = msg_send![&d, setAutoExposureEnabled: true];
        // the first pictures count, too
        let _: () = msg_send![&d, setRequiresSynchronousInitialization: true];
        let scaler: Option<Retained<AnyObject>> = {
            let device = device.as_hal::<Metal>()?;
            let raw: &ProtocolObject<dyn MTLDevice> = device.raw_device();
            msg_send![&d, newTemporalScalerWithDevice: raw]
        };
        let scaler = scaler?;
        raw(seen.color, |t| {
            let _: () = msg_send![&scaler, setColorTexture: t];
        })?;
        raw(seen.depth, |t| {
            let _: () = msg_send![&scaler, setDepthTexture: t];
        })?;
        raw(seen.ways, |t| {
            let _: () = msg_send![&scaler, setMotionTexture: t];
        })?;
        raw(to, |t| {
            let _: () = msg_send![&scaler, setOutputTexture: t];
        })?;
        let _: () = msg_send![&scaler, setDepthReversed: seen.near_is_large];
        let _textures = [seen.color, seen.depth, seen.ways, to]
            .map(Texture::clone)
            .into();
        Some(Scaler {
            inner: Some(Inner { scaler, _textures }),
            queue: queue.clone(),
        })
    }
}

impl Scaler {
    /// The commands for one picture, in a buffer of their own: wgpu does not let its commands and others share one.
    pub fn run(&self, device: &Device, shot: Option<Shot>) -> Option<CommandBuffer> {
        let Inner { scaler, .. } = self.inner.as_ref()?;
        let mut encoder = device.create_command_encoder(&Default::default());
        // Safety: nothing else is in this command buffer. Metal itself makes whatever comes after wait for the picture.
        unsafe {
            if let Some(s) = shot {
                // it asks for the way back to the middle
                let _: () = msg_send![scaler, setJitterOffsetX: -s.shift[0]];
                let _: () = msg_send![scaler, setJitterOffsetY: -s.shift[1]];
                let _: () = msg_send![scaler, setMotionVectorScaleX: s.way[0]];
                let _: () = msg_send![scaler, setMotionVectorScaleY: s.way[1]];
                let _: () = msg_send![scaler, setReset: s.fresh];
            }
            encoder.as_hal_mut::<Metal, _, _>(|e| {
                let buffer: &ProtocolObject<dyn MTLCommandBuffer> = e?.raw_command_buffer()?;
                let _: () = msg_send![scaler, encodeToCommandBuffer: buffer];
                Some(())
            })?;
        }
        Some(encoder.finish())
    }
}
