//! Everything about the islands that is worked out on the CPU: their layout, the rivers, and where things grow.
use crate::programs::Islands;

pub const TP: f64 = 56.0; // terrain period, km
pub const RN: usize = 1024;
pub const PN: usize = 1280;
const CH: usize = 8;

/// Seeded island layout: a few arcs of islands plus strays and atolls.
pub fn islands(seed: u32) -> Islands {
    let mut a = seed.wrapping_mul(2654435761);
    let mut r = move || -> f64 {
        a = a.wrapping_add(0x6D2B79F5);
        let mut t = (a ^ a >> 15).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ t >> 7).wrapping_mul(61 | t)) ^ t;
        (t ^ t >> 14) as f64 / 4294967296.0
    };
    let (mut i, mut j): (Vec<[f64; 4]>, Vec<[f64; 4]>) = (vec![], vec![]);
    i.push([1.0, -8.6, 2.3, 0.60]); // one hero island ahead of the starting camera
    j.push([0.5 + r() * 0.8, 1.5, 0.0, 0.22]);
    for _ in 0..4 {
        let (mut x, mut y, mut d) = (r() * TP, r() * TP, r() * 6.28);
        let b = (r() - 0.5) * 0.5;
        let n = (5.0 + r() * 3.0) as i32;
        for _ in 0..n {
            let q = 0.6 + r() * r() * 2.9;
            let at = r() < 0.17 && q > 0.9;
            let h = if at { 0.0 } else { 0.12 + q * 0.24 * (0.5 + r()) };
            let ang = d + (r() - 0.5) * 0.9;
            let el = if at { 1.0 + r() * 0.4 } else { 1.1 + r() * 1.1 };
            let bend = (r() - 0.5) * 0.7;
            i.push([x, y, if at { q * 1.05 } else { q }, h]);
            j.push([ang, el, at as i32 as f64, bend]);
            d += b;
            let s = q + 2.2 + r() * 2.6;
            x += d.cos() * s;
            y += d.sin() * s;
        }
    }
    while i.len() < 40 {
        let q = 0.18 + r() * 0.75;
        let (x, y) = (r() * TP, r() * TP);
        let h = 0.05 + q * 0.3 * r();
        let ang = r() * 6.28;
        i.push([x, y, q, h]);
        j.push([ang, 1.0 + r(), 0.0, 0.0]);
    }
    let mut o: Islands = bytemuck::Zeroable::zeroed();
    for k in 0..40 {
        o.uI[k] = i[k].map(|v| v as f32);
        o.uJ[k] = j[k].map(|v| v as f32);
    }
    o
}

/// Rivers: flood inland from the sea, lowest ground first, so every cell learns its way down; then add up the rain
/// that passes through it. Returns a 2048 x 2048 mask.
pub fn rivers(px: &[u8]) -> Vec<u8> {
    let (n, nn, m) = (RN, RN * RN, RN - 1);
    let h: Vec<f32> = (0..nn).map(|i| ((px[i * 4] as f64 + px[i * 4 + 1] as f64 / 255.0) / 255.0 * 1.8 - 0.3) as f32).collect();
    let sea = |i: usize| h[i] as f64 <= 0.001;
    let (mut par, mut done, mut acc) = (vec![-1i32; nn], vec![false; nn], vec![0u16; nn]);
    let mut order: Vec<u32> = Vec::new();
    let mut out = vec![0u8; 2048 * 2048];
    let mut b: Vec<Vec<u32>> = vec![vec![]; 1024];
    let nb = |i: usize| -> [usize; 8] {
        let (x, y) = (i & m, i >> 10);
        let (e, w, d, u) = (x + 1 & m, x.wrapping_sub(1) & m, y + 1 & m, y.wrapping_sub(1) & m);
        [y << 10 | e, y << 10 | w, d << 10 | x, u << 10 | x, d << 10 | e, u << 10 | w, d << 10 | w, u << 10 | e]
    };
    let key = |v: f32| ((v as f64 * 820.0) as i32).clamp(0, 1023) as usize;
    for i in 0..nn {
        if sea(i) {
            done[i] = true;
            if nb(i).iter().any(|&j| !sea(j)) { b[0].push(i as u32); }
        }
    }
    for k in 0..1024 {
        let mut q = 0;
        while q < b[k].len() {
            let i = b[k][q] as usize;
            q += 1;
            if !sea(i) { order.push(i as u32); }
            let mut w = nb(i);
            if ((i as i64 * 7919) as i32 >> 3) & 1 == 1 { w.reverse(); }
            for j in w {
                if !done[j] {
                    done[j] = true;
                    par[j] = i as i32;
                    b[k.max(key(h[j]))].push(j as u32);
                }
            }
        }
    }
    for &i in order.iter().rev() {
        let i = i as usize;
        acc[i] = acc[i].wrapping_add(1);
        if par[i] >= 0 { let p = par[i] as usize; acc[p] = acc[p].saturating_add(acc[i]); }
    }
    const MIN: u16 = 70;
    let (mut fed, mut used) = (vec![false; nn], vec![false; nn]);
    for &i in &order { let i = i as usize; if acc[i] >= MIN && par[i] >= 0 { fed[par[i] as usize] = true; } }
    let mut stamp = |x: f64, y: f64, w: f64| {
        let e = w + 2.0;
        let mut v = (y - e).ceil();
        while v <= y + e {
            let mut u = (x - e).ceil();
            while u <= x + e {
                let d = ((u - x) * (u - x) + (v - y) * (v - y)).sqrt();
                let k = ((v as i32 & 2047) << 11 | (u as i32 & 2047)) as usize;
                let f = ((0.5 + (w - d) / 4.0) * 255.0).clamp(0.0, 255.0);
                if f > out[k] as f64 { out[k] = f as u8; }
                u += 1.0;
            }
            v += 1.0;
        }
    };
    for &i in order.iter().rev() {
        let mut i = i as usize;
        if acc[i] < MIN || fed[i] { continue; } // a spring
        let (mut p, mut x, mut y): (Vec<[f64; 3]>, i32, i32) = (vec![], (i & m) as i32, (i >> 10) as i32);
        loop {
            p.push([x as f64 * 2.0 + 0.5, y as f64 * 2.0 + 0.5, acc[i] as f64]);
            if used[i] || par[i] < 0 { break; }
            used[i] = true;
            let j = par[i] as usize;
            let unwrap = |d: i32| if d > 1 { d - n as i32 } else if d < -1 { d + n as i32 } else { d };
            x += unwrap((j & m) as i32 - (i & m) as i32);
            y += unwrap((j >> 10) as i32 - (i >> 10) as i32);
            i = j;
        }
        if p.len() < 7 { continue; }
        let last = p.len() - 1;
        p = p.iter().enumerate().map(|(k, q)| if k > 0 && k < last {
            [q[0] + (q[1] * 0.45 + q[0] * 0.2).sin() * 0.9, q[1] + (q[0] * 0.5 - q[1] * 0.23).sin() * 0.9, q[2]] // loosen the grid into meanders
        } else { *q }).collect();
        for _ in 0..3 {
            let mut z = Vec::with_capacity(p.len() * 2);
            z.push(p[0]);
            for w in p.windows(2) {
                z.push([0, 1, 2].map(|k| w[0][k] * 0.75 + w[1][k] * 0.25));
                z.push([0, 1, 2].map(|k| w[0][k] * 0.25 + w[1][k] * 0.75));
            }
            z.push(p[p.len() - 1]);
            p = z;
        }
        for (k, q) in p.iter().enumerate() {
            stamp(q[0], q[1], (0.35 + k as f64 / 50.0).min(1.0) * (0.24 + q[2].sqrt() * 0.030).min(1.25));
        }
    }
    out
}

/// A square of land holding a run of plants and houses, for culling.
pub struct Chunk { pub at: u32, pub layer: usize, pub n: u32, pub x: f64, pub z: f64, pub r: f64 }

pub struct Planting { pub trees: Vec<[f32; 4]>, pub lights: Vec<[f32; 4]>, pub chunks: Vec<Chunk>, pub houses: Vec<[f64; 3]> }

/// Turns the two planting maps into lists. Layer 0: everything seen from afar; layer 1: undergrowth, near the camera only.
pub fn plant(maps: [Vec<u8>; 2], height: &[u8]) -> Planting {
    let pos = |px: &[u8], i: usize| [((i % PN) as f64 + px[i * 4] as f64 / 255.0) * TP / PN as f64, ((i / PN) as f64 + px[i * 4 + 1] as f64 / 255.0) * TP / PN as f64];
    let kind = |px: &[u8], i: usize| px[i * 4 + 3] >> 5;
    let mut lists: Vec<Vec<Vec<usize>>> = maps.iter().map(|px| {
        let mut l = vec![vec![]; CH * CH];
        for i in 0..PN * PN { if px[i * 4 + 2] != 0 { l[(i / PN) * CH / PN * CH + (i % PN) * CH / PN].push(i); } }
        l
    }).collect();
    // lighthouses stand on the most exposed headlands, well apart
    let px = &maps[0];
    let k = RN as f64 / TP;
    let mut c: Vec<(i32, usize, f64, f64)> = vec![];
    for &i in lists[0].iter().flatten() {
        if kind(px, i) != 5 { continue; }
        let [x, z] = pos(px, i);
        let mut sea = 0;
        for q in 0..24 {
            let (a, r) = (q as f64 * 0.2618, if q & 1 == 1 { 0.45 } else { 0.9 });
            let u = ((x + a.cos() * r) * k).floor() as i32 & (RN as i32 - 1);
            let v = ((z + a.sin() * r) * k).floor() as i32 & (RN as i32 - 1);
            if height[(v as usize * RN + u as usize) * 4] < 43 { sea += 1; }
        }
        c.push((sea, i, x, z));
    }
    c.sort_by(|a, b| b.0.cmp(&a.0));
    let near = |d: f64| { let d = d.abs() % TP; d.min(TP - d) };
    let mut keep: Vec<(i32, usize, f64, f64)> = vec![];
    for q in c {
        if q.0 > 13 && keep.len() < 26 && keep.iter().all(|h| near(h.2 - q.2).hypot(near(h.3 - q.3)) > 4.2) { keep.push(q); }
    }
    for l in &mut lists[0] { l.retain(|&i| kind(px, i) != 5 || keep.iter().any(|h| h.1 == i)); }
    let houses = keep.iter().map(|h| [h.2, h.3, h.2 * 91.7 + h.3 * 37.3]).collect();
    // windows, street lamps and lighthouses
    let item = |px: &[u8], i: usize| -> [f32; 4] {
        let (p, a) = (pos(px, i), px[i * 4 + 3]);
        [p[0] as f32, p[1] as f32, (px[i * 4 + 2] as f64 / 255.0) as f32, (a >> 5) as f32 + (a & 31) as f32 / 32.0]
    };
    let mut lights = vec![];
    for (px, l) in maps.iter().zip(&lists) {
        for &i in l.iter().flatten() { if kind(px, i) == 3 || kind(px, i) > 4 { lights.push(item(px, i)); } }
    }
    for l in &mut lists[1] { l.retain(|&i| kind(&maps[1], i) < 6); }
    let (mut trees, mut chunks) = (vec![], vec![]);
    for (layer, (px, ls)) in maps.iter().zip(&mut lists).enumerate() {
        for l in ls {
            if l.is_empty() { continue; }
            let at = trees.len() as u32;
            for i in (1..l.len()).rev() { let j = (i as u32 + 1).wrapping_mul(2654435761) as usize % (i + 1); l.swap(i, j); } // shuffled, so thinning is even
            let (mut lo, mut hi) = ([1e9f64; 2], [-1e9f64; 2]);
            for &i in l.iter() {
                let p = pos(px, i);
                for k in 0..2 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); }
                trees.push(item(px, i));
            }
            chunks.push(Chunk { at, layer, n: l.len() as u32, x: (lo[0] + hi[0]) / 2.0, z: (lo[1] + hi[1]) / 2.0, r: (hi[0] - lo[0]).hypot(hi[1] - lo[1]) / 2.0 + 0.3 });
        }
    }
    Planting { trees, lights, chunks, houses }
}
