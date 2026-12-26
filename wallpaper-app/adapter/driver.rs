//! Sits between wgpu and the graphics driver, for what wgpu leaves out:
//! - Compiled shaders are kept in a file, so that the next start need not compile them again. wgpu can do that too, but every core would have to ask for it.
//! - A driver that refuses a shader is asked once more, without optimizing it. If it refuses again, what the shader draws is left out, instead of the whole scene.
//! - What went wrong is kept in words, down to which shader it was.
use ash::vk::{self, Handle};
use std::ffi::{c_char, CStr};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

// ---- words ----

static NOTES: Mutex<String> = Mutex::new(String::new());
const MOST_NOTES: usize = 1500;
/// To the phone's log.
pub fn log(s: &str) {
    #[cfg(target_os = "android")]
    {
        #[link(name = "log")]
        extern "C" { fn __android_log_write(priority: i32, tag: *const c_char, text: *const c_char) -> i32; }
        if let Ok(s) = std::ffi::CString::new(s) { unsafe { __android_log_write(5, c"scenes".as_ptr(), s.as_ptr()); } }
    }
    #[cfg(not(target_os = "android"))]
    eprintln!("{s}");
}
/// To the log, and into what `why` tells. The first reasons are kept, as the rest mostly follows from them.
pub fn note(s: &str) {
    log(s);
    let mut n = lock(&NOTES);
    if n.len() + s.len() < MOST_NOTES && !n.contains(s) { if !n.is_empty() { n.push('\n'); } n.push_str(s); }
}
/// Everything noted since the last `begin`.
pub fn why() -> String { lock(&NOTES).clone() }
/// The scene runs all the same: only what is missing from it is worth telling.
pub fn runs() { let mut n = lock(&NOTES); *n = n.lines().filter(|l| l.starts_with(REFUSED)).collect::<Vec<_>>().join("\n"); }
const REFUSED: &str = "The graphics driver refused the shader";
pub fn begin() {
    struct Listen;
    impl ::log::Log for Listen {
        fn enabled(&self, m: &::log::Metadata) -> bool { m.level() <= ::log::Level::Warn }
        fn log(&self, r: &::log::Record) {
            if !self.enabled(r.metadata()) { return; }
            let s = r.args().to_string();
            if r.level() == ::log::Level::Error { note(&s) } else { log(&s) }
        }
        fn flush(&self) {}
    }
    if ::log::set_logger(&Listen).is_ok() { ::log::set_max_level(::log::LevelFilter::Warn); }
    lock(&NOTES).clear();
}

// ---- in between ----

struct Driver { device: u64, graphics: vk::PFN_vkCreateGraphicsPipelines, compute: Option<vk::PFN_vkCreateComputePipelines>, cache: vk::PipelineCache }
static DRIVERS: Mutex<Vec<Driver>> = Mutex::new(Vec::new());
static ENTRY: OnceLock<Option<ash::Entry>> = OnceLock::new();
static DEVICE_PROC: OnceLock<vk::PFN_vkGetDeviceProcAddr> = OnceLock::new();
fn driver<T>(device: vk::Device, f: impl FnOnce(&mut Driver) -> T) -> Option<T> { lock(&DRIVERS).iter_mut().find(|d| d.device == device.as_raw()).map(f) }

// Safety of the casts here: Vulkan hands out all functions as one type, and the name says which it really is.
unsafe extern "system" fn instance_proc(instance: vk::Instance, name: *const c_char) -> vk::PFN_vkVoidFunction {
    let real = (ENTRY.get()?.as_ref()?.static_fn().get_instance_proc_addr)(instance, name)?;
    if CStr::from_ptr(name) != c"vkGetDeviceProcAddr" { return Some(real); }
    let _ = DEVICE_PROC.set(std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkGetDeviceProcAddr>(real));
    Some(std::mem::transmute::<vk::PFN_vkGetDeviceProcAddr, unsafe extern "system" fn()>(device_proc))
}
unsafe extern "system" fn device_proc(device: vk::Device, name: *const c_char) -> vk::PFN_vkVoidFunction {
    let real = (DEVICE_PROC.get()?)(device, name)?;
    match CStr::from_ptr(name).to_bytes() {
        b"vkCreateGraphicsPipelines" => { // asked for once for each device, before the other; a number may have belonged to an older one
            let mut all = lock(&DRIVERS);
            all.retain(|d| d.device != device.as_raw());
            all.push(Driver { device: device.as_raw(), graphics: std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkCreateGraphicsPipelines>(real), compute: None, cache: vk::PipelineCache::null() });
            Some(std::mem::transmute::<vk::PFN_vkCreateGraphicsPipelines, unsafe extern "system" fn()>(graphics))
        }
        b"vkCreateComputePipelines" => {
            let known = driver(device, |d| d.compute = Some(std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkCreateComputePipelines>(real))).is_some();
            Some(if known { std::mem::transmute::<vk::PFN_vkCreateComputePipelines, unsafe extern "system" fn()>(compute) } else { real })
        }
        _ => Some(real),
    }
}
unsafe extern "system" fn graphics(device: vk::Device, cache: vk::PipelineCache, n: u32, infos: *const vk::GraphicsPipelineCreateInfo<'_>, a: *const vk::AllocationCallbacks<'_>, out: *mut vk::Pipeline) -> vk::Result {
    let Some((real, own)) = driver(device, |d| (d.graphics, d.cache)) else { return vk::Result::ERROR_UNKNOWN };
    let infos = std::slice::from_raw_parts(infos, n as usize);
    let names = || infos.iter().flat_map(|i| std::slice::from_raw_parts(i.p_stages, i.stage_count as usize)).map(|s| CStr::from_ptr(s.p_name).to_string_lossy()).collect::<Vec<_>>().join(" with ");
    make(names, n, out, |way| {
        if way == Way::Usual { return real(device, if cache.is_null() { own } else { cache }, n, infos.as_ptr(), a, out); }
        if way == Way::Nothing {
            return with_nothing(device, vk::ShaderStageFlags::VERTEX, |stage| {
                let stages = [stage];
                let rasters: Vec<_> = infos.iter().map(|i| (*i.p_rasterization_state).rasterizer_discard_enable(true)).collect();
                let infos: Vec<_> = infos.iter().zip(&rasters).map(|(i, r)| i.stages(&stages).rasterization_state(r)).collect();
                real(device, vk::PipelineCache::null(), n, infos.as_ptr(), a, out)
            });
        }
        let infos: Vec<_> = infos.iter().map(|i| i.flags(i.flags | vk::PipelineCreateFlags::DISABLE_OPTIMIZATION)).collect();
        real(device, vk::PipelineCache::null(), n, infos.as_ptr(), a, out)
    })
}
unsafe extern "system" fn compute(device: vk::Device, cache: vk::PipelineCache, n: u32, infos: *const vk::ComputePipelineCreateInfo<'_>, a: *const vk::AllocationCallbacks<'_>, out: *mut vk::Pipeline) -> vk::Result {
    let Some((Some(real), own)) = driver(device, |d| (d.compute, d.cache)) else { return vk::Result::ERROR_UNKNOWN };
    let infos = std::slice::from_raw_parts(infos, n as usize);
    let names = || infos.iter().map(|i| CStr::from_ptr(i.stage.p_name).to_string_lossy()).collect::<Vec<_>>().join(", ");
    make(names, n, out, |way| {
        if way == Way::Usual { return real(device, if cache.is_null() { own } else { cache }, n, infos.as_ptr(), a, out); }
        if way == Way::Nothing {
            return with_nothing(device, vk::ShaderStageFlags::COMPUTE, |stage| {
                let infos: Vec<_> = infos.iter().map(|i| i.stage(stage)).collect();
                real(device, vk::PipelineCache::null(), n, infos.as_ptr(), a, out)
            });
        }
        let infos: Vec<_> = infos.iter().map(|i| i.flags(i.flags | vk::PipelineCreateFlags::DISABLE_OPTIMIZATION)).collect();
        real(device, vk::PipelineCache::null(), n, infos.as_ptr(), a, out)
    })
}
/// How to ask for a shader: as wgpu does, without optimizing it, or for one that does nothing at all.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way { Usual, Plain, Nothing }
/// Asks a second time, for a plain translation, if the first try fails, and then for one that does nothing. Some drivers report success and leave nothing.
unsafe fn make(names: impl Fn() -> String, n: u32, out: *mut vk::Pipeline, ask: impl Fn(Way) -> vk::Result) -> vk::Result {
    let ask = |way: Way| {
        if refused(&names, way) { return vk::Result::ERROR_UNKNOWN; }
        let r = ask(way);
        let there = (0..n as usize).all(|i| !(*out.add(i)).is_null());
        if r == vk::Result::SUCCESS && !there { vk::Result::ERROR_UNKNOWN } else { r }
    };
    let first = ask(Way::Usual);
    if first == vk::Result::SUCCESS { return first; }
    let again = ask(Way::Plain);
    if again == vk::Result::SUCCESS { log(&format!("The driver would not optimize the shader {} ({first:?}). It runs as it is.", names())); return again; }
    note(&format!("{REFUSED} {} ({first:?}, then {again:?}).", names()));
    if again == vk::Result::ERROR_DEVICE_LOST { return again; }
    ask(Way::Nothing)
}
/// Hands `f` a stage that does nothing: `void main() {}`.
unsafe fn with_nothing(device: vk::Device, stage: vk::ShaderStageFlags, f: impl FnOnce(vk::PipelineShaderStageCreateInfo<'_>) -> vk::Result) -> vk::Result {
    let Some(proc) = DEVICE_PROC.get() else { return vk::Result::ERROR_UNKNOWN };
    let (Some(create), Some(destroy)) = (proc(device, c"vkCreateShaderModule".as_ptr()), proc(device, c"vkDestroyShaderModule".as_ptr())) else { return vk::Result::ERROR_UNKNOWN };
    let create = std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkCreateShaderModule>(create);
    let destroy = std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkDestroyShaderModule>(destroy);
    let (code, mut module) = (nothing(stage == vk::ShaderStageFlags::COMPUTE), vk::ShaderModule::null());
    let r = create(device, &vk::ShaderModuleCreateInfo::default().code(&code), std::ptr::null(), &mut module);
    if r != vk::Result::SUCCESS { return r; }
    let r = f(vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(c"main"));
    destroy(device, module, std::ptr::null());
    r
}
fn nothing(compute: bool) -> Vec<u32> {
    let mut code = vec![0x0723_0203, 0x0001_0000, 0, 5, 0]; // SPIR-V 1.0, with 4 names
    let mut op = |code_of_op: u32, rest: &[u32]| { code.push((rest.len() as u32 + 1) << 16 | code_of_op); code.extend_from_slice(rest); };
    op(17, &[1]); // capability: shader
    op(14, &[0, 1]); // memory model: logical, GLSL450
    op(15, &[if compute { 5 } else { 0 }, 3, u32::from_le_bytes(*b"main"), 0]); // entry point
    if compute { op(16, &[3, 17, 1, 1, 1]); } // groups of one
    op(19, &[1]); // void
    op(33, &[2, 1]); // fn()
    op(54, &[1, 3, 0, 2]); // the function
    op(248, &[4]);
    op(253, &[]);
    op(56, &[]);
    code
}
/// For tests: REFUSE=name plays a driver that will not optimize this shader, REFUSE=name! one that will not take it at all, and REFUSE=name!! one that has given up.
fn refused(names: &impl Fn() -> String, way: Way) -> bool {
    if !cfg!(debug_assertions) { return false; }
    std::env::var("REFUSE").is_ok_and(|r| names().contains(r.trim_end_matches('!')) && way as usize <= r.len() - r.trim_end_matches('!').len())
}

/// wgpu on Vulkan, with the functions above in between. None if there is no Vulkan.
pub fn instance() -> Option<wgpu::Instance> {
    use wgpu::hal::{api::Vulkan, vulkan};
    // Safety: made the way wgpu makes its own, and the library stays loaded for good.
    unsafe {
        ENTRY.get_or_init(|| ash::Entry::load().map_err(|e| note(&format!("No Vulkan: {e}"))).ok()).as_ref()?;
        let entry = ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: instance_proc });
        let version = entry.try_enumerate_instance_version().ok().flatten().unwrap_or(vk::API_VERSION_1_0);
        let flags = wgpu::InstanceFlags::empty();
        let extensions = vulkan::Instance::desired_extensions(&entry, version, flags).map_err(|e| note(&e.to_string())).ok()?;
        let app = vk::ApplicationInfo::default().application_name(c"scenes").engine_name(c"wgpu-hal").engine_version(2)
            .api_version(if version < vk::API_VERSION_1_1 { vk::API_VERSION_1_0 } else { vk::API_VERSION_1_3 }); // the newest that wgpu knows
        let names: Vec<_> = extensions.iter().map(|e| e.as_ptr()).collect();
        let raw = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app).enabled_extension_names(&names), None);
        let raw = raw.map_err(|e| note(&format!("No Vulkan instance: {e:?}"))).ok()?;
        #[cfg(target_os = "android")]
        let sdk = { extern "C" { fn android_get_device_api_level() -> i32; } android_get_device_api_level().max(0) as u32 };
        #[cfg(not(target_os = "android"))]
        let sdk = 0;
        let made = vulkan::Instance::from_raw(entry, raw, version, sdk, None, extensions, flags, Default::default(), false, Default::default(), None, None);
        Some(wgpu::Instance::from_hal::<Vulkan>(made.map_err(|e| note(&e.to_string())).ok()?))
    }
}

// ---- compiled shaders ----

const MAGIC: &[u8; 8] = b"shaders1";
const HEAD: usize = 20; // the magic, the driver's version, and a sum over the rest
const MOST: usize = 64 << 20;
fn sum(data: &[u8]) -> u64 { data.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)) }
/// The driver's own data out of a file, if this very driver wrote it and nothing has happened to it since. A driver may trust it blindly.
fn unpack<'a>(file: &'a [u8], p: &vk::PhysicalDeviceProperties) -> Option<&'a [u8]> {
    let (head, data) = file.split_at_checked(HEAD)?;
    let number = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    let fits = &head[..8] == MAGIC && head[8..12] == p.driver_version.to_le_bytes() && head[12..] == sum(data).to_le_bytes()
        && number(8)? == p.vendor_id && number(12)? == p.device_id && data.get(16..32)? == p.pipeline_cache_uuid;
    fits.then_some(data)
}

/// Compiled shaders of one graphics device, for as long as it is in use, and the file they are kept in.
pub struct Kept { device: ash::Device, cache: vk::PipelineCache, file: PathBuf, version: u32, size: usize, set_aside: bool }
impl Kept {
    /// Starts with what the file holds. It is set aside until all has gone well: should a driver stumble over it, the next start does without.
    pub fn open(device: &wgpu::Device, file: &Path) -> Option<Self> {
        // Safety: the device is alive, and `drop` comes before its end.
        unsafe {
            let d = device.as_hal::<wgpu::hal::api::Vulkan>()?;
            let p = d.shared_instance().raw_instance().get_physical_device_properties(d.raw_physical_device());
            let aside = aside(file);
            let _ = std::fs::remove_file(&aside);
            let old = std::fs::rename(file, &aside).ok().and_then(|_| std::fs::read(&aside).ok()).unwrap_or_default();
            let data = unpack(&old, &p).unwrap_or_default();
            let device = d.raw_device().clone();
            let cache = device.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default().initial_data(data), None).ok()?;
            driver(device.handle(), |d| d.cache = cache);
            Some(Kept { device, cache, file: file.into(), version: p.driver_version, size: data.len(), set_aside: !data.is_empty() })
        }
    }
    /// Puts the file back, with whatever is new.
    pub fn save(&mut self) {
        let aside = aside(&self.file);
        let mut size = 0;
        // Safety: the cache lives until `drop`. Asking for the size only is cheap.
        let asked = unsafe { (self.device.fp_v1_0().get_pipeline_cache_data)(self.device.handle(), self.cache, &mut size, std::ptr::null_mut()) };
        if asked != vk::Result::SUCCESS || size > MOST { return; }
        if size == self.size { if std::mem::take(&mut self.set_aside) { let _ = std::fs::rename(&aside, &self.file); } return; }
        let Ok(data) = (unsafe { self.device.get_pipeline_cache_data(self.cache) }) else { return };
        let mut all = Vec::with_capacity(HEAD + data.len());
        all.extend_from_slice(MAGIC);
        all.extend_from_slice(&self.version.to_le_bytes());
        all.extend_from_slice(&sum(&data).to_le_bytes());
        all.extend_from_slice(&data);
        // a file is either the old one or the new one, never half of one
        if std::fs::write(&aside, all).and_then(|_| std::fs::rename(&aside, &self.file)).is_ok() { (self.size, self.set_aside) = (size, false); }
    }
    /// Forgets the file, as something has gone wrong with what came out of it, or may have.
    pub fn forget(&self) { for f in [&self.file, &aside(&self.file)] { let _ = std::fs::remove_file(f); } }
}
impl Drop for Kept {
    fn drop(&mut self) {
        driver(self.device.handle(), |d| d.cache = vk::PipelineCache::null());
        // Safety: made in `open`, and nothing uses it any more.
        unsafe { self.device.destroy_pipeline_cache(self.cache, None) }
    }
}
fn aside(file: &Path) -> PathBuf { file.with_extension("trying") }

#[cfg(test)]
mod tests {
    use super::*;
    static ASKED: Mutex<Vec<(u64, bool)>> = Mutex::new(Vec::new()); // the cache, and whether without optimizing
    static LIKES: Mutex<[bool; 2]> = Mutex::new([true; 2]); // whether the pretend driver takes a shader as asked for first, and as asked for again
    fn answer(cache: vk::PipelineCache, flags: vk::PipelineCreateFlags, out: *mut vk::Pipeline) -> vk::Result {
        let plain = flags.contains(vk::PipelineCreateFlags::DISABLE_OPTIMIZATION);
        lock(&ASKED).push((cache.as_raw(), plain));
        if lock(&LIKES)[plain as usize] { unsafe { *out = vk::Pipeline::from_raw(5) } }
        vk::Result::SUCCESS // it never admits a failure
    }
    unsafe extern "system" fn real_graphics(_: vk::Device, c: vk::PipelineCache, _: u32, i: *const vk::GraphicsPipelineCreateInfo<'_>, _: *const vk::AllocationCallbacks<'_>, out: *mut vk::Pipeline) -> vk::Result { answer(c, (*i).flags, out) }
    unsafe extern "system" fn real_compute(_: vk::Device, c: vk::PipelineCache, _: u32, i: *const vk::ComputePipelineCreateInfo<'_>, _: *const vk::AllocationCallbacks<'_>, out: *mut vk::Pipeline) -> vk::Result { answer(c, (*i).flags, out) }

    #[test]
    fn the_cache_is_used_and_a_refusal_asked_again() {
        let device = vk::Device::from_raw(77);
        lock(&DRIVERS).push(Driver { device: 77, graphics: real_graphics, compute: Some(real_compute), cache: vk::PipelineCache::from_raw(9) });
        let stages = [vk::PipelineShaderStageCreateInfo::default().name(c"wall")];
        let (g, c) = ([vk::GraphicsPipelineCreateInfo::default().stages(&stages)], [vk::ComputePipelineCreateInfo::default().stage(stages[0])]);
        for likes in [[true, true], [false, true], [false, false]] {
            *lock(&LIKES) = likes;
            for kind in 0..2 { // the last likes leave no way but the one with nothing in it, for which there is no driver here
                lock(&ASKED).clear();
                let mut out = [vk::Pipeline::null()];
                let r = unsafe {
                    if kind == 0 { graphics(device, vk::PipelineCache::null(), 1, g.as_ptr(), std::ptr::null(), out.as_mut_ptr()) }
                    else { compute(device, vk::PipelineCache::null(), 1, c.as_ptr(), std::ptr::null(), out.as_mut_ptr()) }
                };
                assert_eq!(r == vk::Result::SUCCESS, likes[0] || likes[1]);
                assert_eq!(*lock(&ASKED), if likes[0] { vec![(9, false)] } else { vec![(9, false), (0, true)] });
            }
        }
        assert!(why().contains("wall"));
    }
    #[test]
    fn only_its_own_file_is_trusted() {
        let p = vk::PhysicalDeviceProperties { driver_version: 3, vendor_id: 4, device_id: 5, pipeline_cache_uuid: [6; 16], ..Default::default() };
        let mut data = Vec::new();
        for n in [32u32, 1, 4, 5] { data.extend_from_slice(&n.to_le_bytes()); }
        data.extend_from_slice(&[6; 20]);
        let file = [&MAGIC[..], &3u32.to_le_bytes(), &sum(&data).to_le_bytes(), &data].concat();
        assert_eq!(unpack(&file, &p), Some(&data[..]));
        for i in 0..file.len() { let mut f = file.clone(); f[i] ^= 1; assert_eq!(unpack(&f, &p), None, "byte {i}"); assert_eq!(unpack(&file[..i], &p), None); }
        for other in [vk::PhysicalDeviceProperties { driver_version: 9, ..p }, vk::PhysicalDeviceProperties { device_id: 9, ..p }, vk::PhysicalDeviceProperties { pipeline_cache_uuid: [9; 16], ..p }] { assert_eq!(unpack(&file, &other), None); }
    }
}
