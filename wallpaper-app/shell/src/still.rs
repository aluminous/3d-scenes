//! The last picture of a wallpaper, kept in a file. It is shown while the scene loads the next time, in place of one plain color.
use crate::abi::MAX_SETTINGS;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"still  1";
const HEAD: usize = 8 + 8 + 4 + 4 * MAX_SETTINGS;
const MOST: u32 = 1_200_000; // pixels
/// Hours of the day apart at which a picture no longer passes for what is about to come.
const APART: f32 = 2.0;

pub struct Still { pub width: u32, pub height: u32, pub rgba: Vec<u8> }

/// One for each shape of window: a phone that unfolds has two.
fn file(base: &Path, width: u32, height: u32) -> PathBuf {
    let mut name = base.as_os_str().to_owned();
    name.push(format!("_{}.bin", (width as f32 / height.max(1) as f32 * 20.0).round()));
    name.into()
}

/// Keeps a picture, smaller if it is a large one.
pub fn save(base: &Path, width: u32, height: u32, rgba: &[u8], hour: f32, settings: &[f32; MAX_SETTINGS]) -> std::io::Result<()> {
    let by = (1..8u32).find(|n| (width / n) * (height / n) <= MOST).unwrap_or(8);
    let (w, h) = (width / by, height / by);
    if w == 0 || h == 0 || rgba.len() < width as usize * height as usize * 4 { return Ok(()); }
    let mut out = Vec::with_capacity(HEAD + (w * h * 3) as usize);
    out.extend_from_slice(MAGIC);
    for n in [w, h] { out.extend_from_slice(&n.to_le_bytes()); }
    for v in std::iter::once(&hour).chain(settings) { out.extend_from_slice(&v.to_le_bytes()); }
    for y in 0..h { for x in 0..w {
        let mut sum = [0u32; 3];
        for v in y * by..(y + 1) * by { for u in x * by..(x + 1) * by {
            let at = (v as usize * width as usize + u as usize) * 4;
            for (s, c) in sum.iter_mut().zip(&rgba[at..at + 3]) { *s += *c as u32; }
        } }
        out.extend(sum.map(|s| (s / (by * by)) as u8));
    } }
    let to = file(base, width, height);
    let part = to.with_extension("part");
    std::fs::write(&part, out)?;
    std::fs::rename(part, to) // never half a picture
}

/// The picture for a window, if there is one that was made with the same settings at about the same time of day.
pub fn load(base: &Path, width: u32, height: u32, hour: f32, settings: &[f32; MAX_SETTINGS]) -> Option<Still> {
    let all = std::fs::read(file(base, width, height)).ok()?;
    let (head, rgb) = all.split_at_checked(HEAD)?;
    let word = |i: usize| <[u8; 4]>::try_from(&head[8 + i * 4..12 + i * 4]).unwrap();
    let (w, h) = (u32::from_le_bytes(word(0)), u32::from_le_bytes(word(1)));
    let apart = (f32::from_le_bytes(word(2)) - hour).rem_euclid(24.0);
    let fits = &head[..8] == MAGIC && w > 0 && h > 0 && rgb.len() as u64 == w as u64 * h as u64 * 3
        && (apart <= APART || apart >= 24.0 - APART) && settings.iter().enumerate().all(|(i, s)| f32::from_le_bytes(word(3 + i)) == *s);
    fits.then(|| Still { width: w, height: h, rgba: rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_comes_back_only_where_it_fits() {
        let base = std::env::temp_dir().join(format!("still_test_{}", std::process::id()));
        let (w, h) = (1500u32, 1600u32);
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| [(i % w / 8) as u8, 7, 9, 255]).collect();
        let s = [0.5; MAX_SETTINGS];
        save(&base, w, h, &rgba, 23.5, &s).unwrap();
        let p = load(&base, w, h, 0.5, &s).unwrap();
        assert_eq!((p.width, p.height, p.rgba.len()), (750, 800, 750 * 800 * 4));
        assert_eq!(&p.rgba[400..404], &[25, 7, 9, 255]);
        assert!(load(&base, w, h, 12.0, &s).is_none(), "another time of day");
        assert!(load(&base, w, h, 23.5, &[0.4; MAX_SETTINGS]).is_none(), "other settings");
        assert!(load(&base, h * 2, w, 23.5, &s).is_none(), "another window");
        let f = file(&base, w, h);
        std::fs::write(&f, &std::fs::read(&f).unwrap()[..5000]).unwrap();
        assert!(load(&base, w, h, 23.5, &s).is_none(), "half a file");
        std::fs::remove_file(f).unwrap();
    }
}
