//! Facades that are mostly wall, with windows in it.

use super::{ABOVE_WINDOW, BELOW_WINDOW, Grid, Style, panels, parts, pier};
use crate::builder::{Builder, HOLE, Hole, M, SKIN, Skin, Wall, flag};
use crate::math::{Rng, round};

pub fn punched(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let bay = style.bay.unwrap_or_else(|| rng.range(3., 4.2));
    let grid = Grid::new(wall, bay, style.story);
    let (w, h) = (grid.w, grid.h);
    let window_w = w * rng.range(0.42, 0.62);
    let window_h = h * rng.range(0.45, 0.6);
    let depth = rng.range(0.5, 0.95);
    for [u, v] in grid.fields() {
        let u0 = u + (w - window_w) / 2.;
        let u1 = u0 + window_w;
        let v0 = v + h * 0.26;
        let v1 = v0 + window_h;
        let seed = rng.unit();
        b.rect(wall, [u0, u1, v, v0], 0., style.mat, seed, BELOW_WINDOW);
        b.rect(wall, [u0, u1, v1, v + h], 0., style.mat, seed + 0.3, ABOVE_WINDOW);
        b.rect(wall, [u, u0, v, v + h], 0., style.mat, seed + 0.5, SKIN);
        b.rect(wall, [u1, u + w, v, v + h], 0., style.mat, seed + 0.7, SKIN);
        b.window(wall, [u0, u1, v0, v1], depth, rng.unit(), style.window(rng), HOLE);
    }
}

pub fn cluster(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let grid = Grid::new(wall, 2.1, style.story);
    let (w, h) = (grid.w, grid.h);
    let glazed = scatter(rng, &grid);
    for (j, row) in glazed.chunks(grid.bays as usize).enumerate() {
        let v = j as f64 * h;
        let mut first = 0;
        for run in row.chunk_by(|a, b| a == b) {
            let next = first + run.len();
            let (u0, u1) = (first as f64 * w, next as f64 * w);
            if run[0] {
                b.rect(wall, [u0, u1, v, v + h * 0.24], 0., style.mat, rng.unit(), BELOW_WINDOW);
                b.rect(wall, [u0, u1, v + h * 0.84, v + h], 0., style.mat, rng.unit(), ABOVE_WINDOW);
                for i in first..next {
                    small_window(b, rng, wall, style, [i as f64 * w, (i + 1) as f64 * w], [v + h * 0.24, v + h * 0.84]);
                }
            } else {
                b.rect(wall, [u0, u1, v, v + h], 0., style.mat, rng.unit(), panels(w * 2., h));
            }
            first = next;
        }
    }
}

/// Which fields of the grid get a window. They come in groups, some wide and some tall.
fn scatter(rng: &mut Rng, grid: &Grid) -> Vec<bool> {
    let (bays, floors) = (grid.bays, grid.floors);
    let mut glazed = vec![false; (bays * floors) as usize];
    let groups = (round(f64::from(bays * floors) / 46.) as i32).max(2);
    for _ in 0..groups {
        let (left, bottom) = (rng.int(0, bays - 1), rng.int(0, floors - 1));
        let wide = if rng.chance(0.5) { rng.int(1, 2) } else { rng.int(3, 9) };
        let tall = if rng.chance(0.5) { rng.int(2, 6) } else { rng.int(1, 2) };
        for j in bottom..floors.min(bottom + tall) {
            for i in left..bays.min(left + wide) {
                glazed[(j * bays + i) as usize] = true;
            }
        }
    }
    glazed
}

fn small_window(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) {
    const JAMB: f64 = 0.28;
    b.rect(wall, [u0, u0 + JAMB, v0, v1], 0., style.mat, rng.unit(), SKIN);
    b.rect(wall, [u1 - JAMB, u1, v0, v1], 0., style.mat, rng.unit(), SKIN);
    // a little smaller at the back: two that meet at a corner cut each other off
    let hole = Hole { sill: 0.01, brow: 0.01, ..HOLE };
    b.window(wall, [u0 + JAMB, u1 - JAMB, v0, v1], 0.7, rng.unit(), style.window(rng), hole);
}

pub fn ribbon(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let (floors, h) = parts(wall.h, style.story * 1.08, 1);
    let glass_h = h * rng.range(0.38, 0.52);
    let end = (wall.len * 0.1).min(1.6);
    let depth = rng.range(0.7, 1.3);
    // the mullions stand proud of the wall or end just behind it
    let mullion = if rng.chance(0.5) { 0.35 } else { -0.12 };
    let (panes, w) = parts(wall.len - end * 2., 6.4, 1);
    for j in 0..floors {
        let v = f64::from(j) * h;
        let v0 = v + h - glass_h;
        let seed = rng.unit();
        let below = Skin { flags: Some(flag::SILL), ..panels(w, h - glass_h) };
        b.rect(wall, [0., wall.len, v, v0], 0., style.mat, seed, below);
        b.rect(wall, [0., end, v0, v + h], 0., style.mat, seed + 0.2, SKIN);
        b.rect(wall, [wall.len - end, wall.len, v0, v + h], 0., style.mat, seed + 0.4, SKIN);
        // the head falls a little towards the glass: the underside of what juts out above is level with its edge
        let hole = Hole { seed, mat: style.mat, head: Some(M::Soffit), brow: 0.02, ..HOLE };
        let ([u0, _, v0, v1], d) = b.hole(wall, [end, wall.len - end, v0, v + h], depth, hole);
        for i in 0..panes {
            let u = u0 + f64::from(i) * w;
            let kind = style.window_or_red(rng);
            b.glass(wall, [u, u + w, v0, v1], d, rng.unit(), kind);
            if i > 0 {
                pier(b, wall, [u - 0.22, u + 0.22, v0, v + h], [d, mullion], style.mat, seed, false);
            }
        }
    }
}

pub fn slots(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let (bays, w) = parts(wall.len, rng.range(4.4, 7.), 1);
    let mut v = 0.;
    while v < wall.h - 0.1 {
        let mut h = style.story * f64::from(rng.int(3, 6));
        // what would be left over for the last row goes to this one
        if wall.h - v - h < style.story * 2. {
            h = wall.h - v;
        }
        row_of_slots(b, rng, wall, style, [v, v + h], (bays, w));
        v += h;
    }
}

fn row_of_slots(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style, [v0, v1]: [f64; 2], (bays, w): (i32, f64)) {
    /// The bands of wall below and above the slits, and half the width of a slit.
    const BAND: f64 = 1.2;
    const HALF: f64 = 0.45;
    b.rect(wall, [0., wall.len, v0, v0 + BAND], 0., style.mat, rng.unit(), panels(w, BAND));
    b.rect(wall, [0., wall.len, v1 - BAND, v1], 0., style.mat, rng.unit(), panels(w, BAND));
    let (v0, v1) = (v0 + BAND, v1 - BAND);
    for i in 0..bays {
        let u = f64::from(i) * w;
        let middle = u + w * 0.5;
        if rng.chance(0.72) {
            b.rect(wall, [u, middle - HALF, v0, v1], 0., style.mat, rng.unit(), panels(w / 2., 3.3));
            b.rect(wall, [middle + HALF, u + w, v0, v1], 0., style.mat, rng.unit(), panels(w / 2., 3.3));
            b.window(wall, [middle - HALF, middle + HALF, v0, v1], 1., rng.unit(), style.window_or_flat(rng), HOLE);
        } else {
            b.rect(wall, [u, u + w, v0, v1], 0., style.mat, rng.unit(), panels(w, 3.3));
        }
    }
}
