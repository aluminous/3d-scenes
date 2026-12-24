//! Facades with depth: fins, sun-breakers, balconies, ribs.

use super::{Grid, Style, UNDER, facing, panels, parts, pier, topside};
use crate::builder::{Builder, Face, HOLE, Hole, M, SKIN, Skin, Wall, flag};
use crate::city::planting::ledge;
use crate::math::{Rng, v2};
use crate::people::leaner;

pub fn fins(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    /// The panes and the panels below them are as wide as this many bays.
    const SPAN: i32 = 4;
    let (bays, w) = parts(wall.len, style.bay.unwrap_or_else(|| rng.range(1.5, 2.6)), 2);
    let (floors, h) = parts(wall.h, style.story, 1);
    let depth = rng.range(0.7, 1.1);
    let parapet = h * rng.range(0.24, 0.4);
    let front = if rng.chance(0.5) { 0.5 } else { 0. };
    // the parapets stand a little in front of the glass
    let shelf = [-depth, -depth + 0.3];
    for j in 0..floors {
        let v = f64::from(j) * h;
        let glass = [v + parapet, v + h];
        let skin = Skin { a: [0.55, 0.6], flags: Some(flag::SILL), ..panels(w * f64::from(SPAN), parapet) };
        b.rect(wall, [0., wall.len, v, glass[0]], shelf[1], M::BoardH, rng.unit(), skin);
        let sill = Face::sized(wall.len, 0.3, M::Cast, 0.2).e([0.6, 0., 0., 0.6]);
        b.quad(topside(wall, [0., wall.len], glass[0], shelf), sill);
        for i in (0..bays).step_by(SPAN as usize) {
            let (u0, u1) = (f64::from(i) * w, f64::from(bays.min(i + SPAN)) * w);
            let kind = style.window_or_red(rng);
            b.glass(wall, [u0, u1, glass[0], glass[1]], -depth, rng.unit(), kind);
        }
    }
    // from below one sees the undersides of the parapets, and of whatever closes the recess at the top. They fall a little
    // towards the glass: two that meet at a corner cut each other off
    let mut below = |v: f64, front: f64| {
        let low = v - 0.01;
        let strip = [
            wall.at(0., low, -depth),
            wall.at(wall.len, low, -depth),
            wall.at(wall.len, v, front),
            wall.at(0., v, front),
        ];
        b.quad(strip, Face::sized(wall.len, front + depth, M::Cast, 0.2).a(UNDER));
    };
    for j in 1..floors {
        below(f64::from(j) * h, shelf[1]);
    }
    if goes_on_above(wall) {
        below(wall.h, 0.);
    }
    for u in uprights(wall, (bays, w), (w * 0.24).min(0.55)) {
        pier(b, wall, [u[0], u[1], 0., wall.h], [-depth, front], M::Board, rng.unit(), true);
    }
}

/// Whether there is a parapet or more wall above. Otherwise another part of the building stands right on top.
fn goes_on_above(wall: &Wall) -> bool {
    wall.top > wall.y0 + wall.h + 0.01
}

/// From where to where bars of the given width reach that stand between the bays and at both ends.
fn uprights(wall: &Wall, (bays, w): (i32, f64), width: f64) -> impl Iterator<Item = [f64; 2]> {
    let half = width / 2.;
    let last = wall.len - half;
    (0..=bays).map(move |i| {
        let u = (f64::from(i) * w).clamp(half, last);
        [u - half, u + half]
    })
}

pub fn ribs(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let (bays, w) = parts(wall.len, style.bay.unwrap_or_else(|| rng.range(1.5, 2.6)), 2);
    let width = w * rng.range(0.3, 0.55);
    let depth = rng.range(0.35, 0.6);
    let ground = Skin { a: [0.75, 0.8], ..panels(w, 6.6) };
    b.blind(wall, [0., wall.len, 0., wall.h], 0., M::Board, rng.unit(), ground);
    for u in uprights(wall, (bays, w), width) {
        pier(b, wall, [u[0], u[1], 0., wall.h], [0., depth], style.mat, rng.unit(), true);
    }
}

pub fn coffer(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    /// The width of the frame round each window.
    const RIM: f64 = 0.2;
    let bay = style.bay.unwrap_or_else(|| rng.range(3.2, 4.6));
    let grid = Grid::new(wall, bay, style.story * 1.05);
    let (w, h) = (grid.w, grid.h);
    let depth = rng.range(0.9, 1.6);
    let side = w * rng.range(0.1, 0.2);
    let sill = h * rng.range(0.12, 0.34);
    let side = if rng.chance(0.4) { side * 0.5 } else { side };
    let splay = Hole { side, sill, brow: h * 0.08, mat: style.mat, ..HOLE };
    for [u, v] in grid.fields() {
        let seed = rng.unit();
        let [u0, u1, v0, v1] = [u + RIM, u + w - RIM, v + RIM, v + h - RIM];
        b.rect(wall, [u, u + w, v, v0], 0., style.mat, seed, SKIN);
        b.rect(wall, [u, u + w, v1, v + h], 0., style.mat, seed, SKIN);
        b.rect(wall, [u, u0, v0, v1], 0., style.mat, seed, SKIN);
        b.rect(wall, [u1, u + w, v0, v1], 0., style.mat, seed, SKIN);
        let (back, d) = b.hole(wall, [u0, u1, v0, v1], depth, Hole { seed, ..splay });
        let kind = style.window(rng);
        if kind < 0 {
            b.rect(wall, back, d, M::Glow, rng.unit(), Skin { e: Some(0.5), ..SKIN });
        } else {
            b.glass(wall, back, d, rng.unit(), kind);
        }
    }
}

pub fn loggia(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let bay = style.bay.unwrap_or_else(|| rng.range(4.6, 6.4));
    let grid = Grid::new(wall, bay, style.story);
    let rail = rng.chance(0.3);
    for [u, v] in grid.fields() {
        balcony(b, rng, wall, style, [u, u + grid.w, v, v + grid.h], rail);
    }
}

fn balcony(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style, [u0, u1, v0, v1]: [f64; 4], rail: bool) {
    const SLAB: f64 = 0.34;
    const SIDE: f64 = 0.3;
    const DEPTH: f64 = 1.7;
    const PARAPET: f64 = 0.95;
    let floor = v0 + SLAB;
    let seed = rng.unit();
    b.rect(wall, [u0, u1, v0, floor], 0., style.mat, seed, SKIN);
    b.rect(wall, [u0, u0 + SIDE, floor, v1], 0., style.mat, seed + 0.2, SKIN);
    b.rect(wall, [u1 - SIDE, u1, floor, v1], 0., style.mat, seed + 0.4, SKIN);

    // the back wall is part panel, part glass
    let kind = style.window_or_flat(rng);
    let hole = Hole { seed, head: Some(M::Soffit), dark: 0.4, lit: Some(kind), ..HOLE };
    let ([u0, u1, _, v1], d) = b.hole(wall, [u0 + SIDE, u1 - SIDE, floor, v1], DEPTH, hole);
    let split = u0 + (u1 - u0) * rng.pick(&[0.35, 0.5, 0.65]);
    let sheltered = Wall { top: wall.y0 + v1, flags: flag::SHELTER, ..*wall };
    let (mat, panel_seed) = style.accent.map_or((style.mat, seed), |paint| (M::Color, paint.seed()));
    b.rect(&sheltered, [u0, split, floor, v1], d, mat, panel_seed, Skin { a: [0.5, 0.4], ..SKIN });
    b.glass(wall, [split, u1, floor + 0.1, v1], d, seed, kind);

    if rng.chance(style.green) {
        ledge(b, rng, wall, [u0, u1], floor + PARAPET, 0.1);
    } else if rng.chance(0.05) {
        let at = wall.at((u0 + u1) / 2., floor, -0.62);
        let yaw = facing(wall) + rng.range(-0.2, 0.2);
        leaner(b, rng, at.into(), yaw);
    }
    if rail {
        let [from, to] = [u0, u1].map(|u| wall.at(u, floor, -0.1));
        b.rail(v2(from.x, from.z), v2(to.x, to.z), from.y, 1.05);
    } else {
        pier(b, wall, [u0, u1, floor, floor + PARAPET], [-0.32, 0.12], M::Board, rng.unit(), true);
    }
}
