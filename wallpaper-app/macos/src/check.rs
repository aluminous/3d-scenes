//! Scenes out of sight: whether they draw at all, and how fast. Runs in a process of its own for each scene.
use crate::{files, Options, Scene};
use shell::{abi::*, bench::{Bench, Case, NO_RAYS}, player::library};
use std::ffi::{c_char, c_void, CStr};
use std::time::Instant;

fn text(fill: impl FnOnce(*mut c_char, usize)) -> String {
    let mut t = [0 as c_char; 2048];
    fill(t.as_mut_ptr(), t.len());
    // Safety: every such call ends its text with a 0.
    unsafe { CStr::from_ptr(t.as_ptr()) }.to_string_lossy().into_owned()
}

/// The scene at each quality, by night, with every setting at each of its choices or at both ends, and with the extras that it can do.
pub fn check(scene: &Scene, o: &Options) -> bool {
    let api = match library(&scene.library()) { Ok(a) => a, Err(e) => { println!("{:16} {e}", scene.id); return false; } };
    let [w, h] = o.size.unwrap_or([1280, 800]);
    let plain = o.settings(scene);
    let hour = o.hour.unwrap_or(12.0);
    let mut cases: Vec<(String, u32, f32, [f32; MAX_SETTINGS], u32)> = (0..3).map(|q| (format!("quality-{q}"), q, hour, plain, o.extras)).collect();
    cases.push(("night".into(), 2, 22.0, plain, o.extras));
    for (i, s) in scene.settings.iter().enumerate() {
        let values = if s.choices > 0 { (0..s.choices).map(|c| c as f32).collect() } else { vec![s.from, s.to] };
        for v in values.into_iter().filter(|v| *v != plain[i]) {
            let mut all = plain;
            all[i] = v;
            cases.push((format!("{}-{v}", s.name.to_lowercase().replace(' ', "-")), 1, hour, all, o.extras));
        }
    }
    for (name, extras) in [("rays", RAYS), ("gsr2", GSR2), ("both", RAYS | GSR2)].into_iter().filter(|(_, e)| scene.extras & e == *e && o.extras == 0) {
        for (when, quality, hour) in [("0", 0, hour), ("1", 1, hour), ("2", 2, hour), ("night", 2, 22.0)] { cases.push((format!("{name}-{when}"), quality, hour, plain, extras)); }
    }
    let _ = std::fs::create_dir_all("pictures");
    let (mut wrong, mut without) = (0, 0);
    for (name, quality, hour, settings, extras) in &cases {
        let start = Instant::now();
        let result = one(api, [w, h], *quality, o.frames.unwrap_or(40), &Input { hour: *hour, settings: *settings, extras: *extras, ..Default::default() }).and_then(|rgba| {
            let file = format!("pictures/{}-{name}.png", scene.id);
            save(&file, w, h, &rgba).map_err(|e| format!("{file}: {e}"))?;
            // a picture of one color is what a scene leaves when its shaders do nothing
            let (low, high) = rgba.chunks_exact(4).fold((765, 0), |(l, h), p| { let v = p[0] as u32 + p[1] as u32 + p[2] as u32; (v.min(l), v.max(h)) });
            if high - low < 24 { Err("an empty picture".into()) } else { Ok(()) }
        });
        match result {
            Ok(()) => println!("{:16} {name:24} ok  {:4.1} s", scene.id, start.elapsed().as_secs_f32()),
            // no fault of the scene
            Err(e) if e == NO_RAYS => { println!("{:16} {name:24} left out: {e}", scene.id); without += 1; }
            Err(e) => { println!("{:16} {name:24} WRONG: {e}", scene.id); wrong += 1; }
        }
    }
    println!("{:16} {} of {} fine", scene.id, cases.len() - without - wrong, cases.len() - without);
    wrong == 0
}

fn one(api: &Api, [w, h]: [u32; 2], quality: u32, frames: u32, first: &Input) -> Result<Vec<u8>, String> {
    struct Open<'a>(&'a Api, *mut c_void);
    impl Drop for Open<'_> { fn drop(&mut self) { unsafe { (self.0.close)(self.1) } } }
    let why = |what: &str| Err(format!("{what}: {}", text(|t, n| unsafe { (api.why)(t, n) })));
    // Safety: the order that Api asks for, all on this thread, and never a window.
    unsafe {
        let p = (api.open)(c"".as_ptr(), c"".as_ptr(), first.extras);
        if p.is_null() { return why("no graphics device"); }
        let _open = Open(api, p);
        if first.extras & !(api.extras)(p) != 0 { return Err(NO_RAYS.into()); }
        if !(api.load)(p, quality, first) { return why("does not load"); }
        if !(api.attach)(p, std::ptr::null_mut(), w, h, 2.0, quality) { return why("does not attach"); }
        for n in 0..frames {
            let input = Input { dt: if n == 0 { 0.0 } else { 1.0 / 30.0 }, ..*first };
            if (api.frame)(p, &input) != DRAWN { return why(&format!("stops at frame {n}")); }
        }
        (api.wait)(p);
        let mut rgba = vec![0; (w * h * 4) as usize];
        (api.detach)(p);
        // the size of the picture need not be the size that the scene likes to draw at
        if !(api.attach)(p, std::ptr::null_mut(), w, h, 2.0, quality) || !(api.picture)(p, &Input { dt: 1.0 / 30.0, ..*first }, w, h, rgba.as_mut_ptr()) { return why("gives no picture"); }
        let said = text(|t, n| (api.why)(t, n));
        (api.detach)(p);
        if said.is_empty() { Ok(rgba) } else { Err(said) }
    }
}

fn save(file: &str, w: u32, h: u32, rgba: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(file)?), w, h);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    Ok(e.write_header()?.write_image_data(&rgb)?)
}

pub fn bench(scene: &Scene, o: &Options) -> bool {
    let [w, h] = o.size.unwrap_or([2560, 1600]);
    let mut b = match Bench::open(&scene.library(), files(), w, h, 2.0) { Ok(b) => b, Err(e) => { println!("{:16} {e}", scene.id); return false; } };
    let mut well = true;
    for quality in o.quality.map_or(0..3, |q| q..q + 1) {
        match b.measure(&Case { quality, hour: o.hour.unwrap_or(12.0), settings: o.settings(scene), extras: o.extras }, o.seconds.unwrap_or(1.5)) {
            Ok(f) => println!("{:16} {quality:7}  {:>11}  {:9.2}  {:5.0}  {:9.2}  {:>6}", scene.id, format!("{}x{}", f.width, f.height), f.frame, 1e3 / f.frame, f.cpu, if f.load > 0.0 { format!("{:.1}", f.load) } else { "-".into() }),
            Err(e) => { println!("{:16} {quality:7}  {e}", scene.id); well = false; }
        }
    }
    well
}
