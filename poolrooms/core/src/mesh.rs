//! Turns the sheets of a chunk into what the graphics card draws, and says where on them light is to be measured.

use crate::finish::{GLOWS, LAYOUTS, SMOOTH};
use crate::math::*;
use crate::sheet::{Form, Point, Sheet, BENT, GLOW};
use crate::site::{Lamp, PROUD};
use crate::tiles::CHUNK;

/// A corner of a triangle, as `scene.wgsl` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Corner {
    /// From the corner of the chunk, in 256ths of a tile.
    pub at: [i16; 4],
    /// Where the surface points. For a light: how many tiles wide it is.
    pub up: [i8; 4],
    /// Along the first side of the tiles. For a light: how many tiles high it is.
    pub along: [i8; 4],
    /// Which tile this is, in 128ths of one.
    pub tile: [i16; 2],
    /// Where in the pictures of light, in 128ths of a pixel. For a light: how far from its corner, in 128ths of a tile.
    pub light: [u16; 2],
    pub marks: [u8; 4],
}

/// A place where light is measured, and the pixel it goes to, as `bake.wgsl` reads it.
pub type Sample = [u32; 4];

/// A flat light: its middle, half of either side, and which one it is in `finish::GLOWS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glowing {
    pub at: V3,
    pub u: V3,
    pub v: V3,
    pub up: V3,
    pub glow: u8,
}

#[derive(Default)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    /// Three for each triangle: of all that is above the water, and of what is under it.
    pub above: Vec<u32>,
    pub under: Vec<u32>,
    pub samples: Vec<Sample>,
    pub lights: Vec<Glowing>,
    /// How far apart light is measured, in tiles.
    pub spacing: f64,
}

/// Light is measured this far inside the edge of a sheet, so that it is clear on which side of a corner it is.
const INSIDE: f64 = 0.03;
/// Rays know what is bent only tile by tile, and those tiles stand out from it by up to this much. So its light is measured in front
/// of them, and that of a ring as far from the wall it may end at.
const CLEAR: f64 = 0.72;
/// Flat sheets reach this much farther than they should, so that nothing shines through where many small ones end at a large one.
const LAP: f64 = 1. / 256.;
/// Water bends what is under it, so there sheets are made of pieces no larger than this.
const PIECE: f64 = 4.;

/// `side`: how many pixels wide and high the pictures of light are. `spacing`: how far apart to measure it, or farther if there is
/// not enough room.
pub fn mesh(at: [i32; 2], sheets: &[Sheet], lamps: &[Lamp], side: u32, spacing: f64) -> Mesh {
    let mut lit: Vec<&Sheet> = sheets.iter().filter(|s| s.marks[3] & GLOW == 0).collect();
    let mut spacing = spacing;
    let places = loop {
        // the highest first, so that rows waste little
        lit.sort_by_key(|s| {
            let [w, h] = grid(s, spacing);
            (std::cmp::Reverse(w.min(h)), std::cmp::Reverse(w.max(h)))
        });
        if let Some(places) = pack(lit.iter().map(|s| grid(s, spacing)), side) {
            break places;
        }
        assert!(spacing < 1e3, "{} sheets do not fit into a picture {side} pixels wide", lit.len());
        spacing += 1.;
    };
    let mut mesh = Mesh { spacing, ..Mesh::default() };
    let corner = [f64::from(at[0]), 0., f64::from(at[1])];
    for (sheet, place) in lit.into_iter().zip(places) {
        measure(&mut mesh, corner, sheet, marks_on(sheet, spacing), place);
    }
    for sheet in sheets.iter().filter(|s| s.marks[3] & GLOW != 0) {
        glow(&mut mesh, corner, sheet);
    }
    for lamp in lamps {
        disc(&mut mesh, corner, lamp);
    }
    mesh
}

/// Where to measure light along either side of a sheet. The places on flat ones lie on a grid that all of them share, and at their
/// ends: where two of them meet both find the same light, and no edge shows on a smooth ceiling. Where one that is bent is narrow,
/// its middle is enough.
fn marks_on(sheet: &Sheet, spacing: f64) -> [Vec<f64>; 2] {
    if let Form::Flat { at, u, v, .. } | Form::Cut { at, u, v, .. } = sheet.form {
        return [(u, 0), (v, 1)].map(|(way, i)| {
            let long = sheet.size[i];
            // how far it is from its beginning to the first line of the grid
            let first = (-dot(at, way)).rem_euclid(spacing);
            let lines = (0..).map(|k| first + f64::from(k) * spacing).take_while(|s| *s < long - 1e-6);
            std::iter::once(0.).chain(lines.filter(|s| *s > 1e-6)).chain([long]).collect()
        });
    }
    sheet.size.map(|long| {
        let parts = if long < spacing * 0.75 { 0 } else { (long / spacing - 1e-6).ceil().max(1.) as u32 };
        match parts {
            0 => vec![long / 2.],
            _ => (0..=parts).map(|k| long * f64::from(k) / f64::from(parts)).collect(),
        }
    })
}
fn grid(sheet: &Sheet, spacing: f64) -> [u32; 2] {
    marks_on(sheet, spacing).map(|m| m.len() as u32)
}
/// Which of these places is at `s`, counted from 0, or how far it is on the way from one to the next.
fn number_of(places: &[f64], s: f64) -> f64 {
    let Some(last) = places.len().checked_sub(1).filter(|last| *last > 0) else { return 0. };
    let i = places.partition_point(|p| *p <= s).clamp(1, last);
    (i - 1) as f64 + (s - places[i - 1]) / (places[i] - places[i - 1])
}

/// Where a sheet's light goes in the picture. `turned`: the first side runs downwards.
#[derive(Clone, Copy)]
struct Place {
    at: [u32; 2],
    turned: bool,
}
/// Puts rectangles into a square, row by row. They come with the highest first. None if there is not enough room.
fn pack(sizes: impl Iterator<Item = [u32; 2]>, side: u32) -> Option<Vec<Place>> {
    let (mut x, mut y, mut high) = (0, 0, 0);
    sizes
        .map(|[a, b]| {
            let (w, h) = (a.max(b), a.min(b));
            if x + w > side {
                (x, y, high) = (0, y + high, 0);
            }
            high = high.max(h);
            let place = Place { at: [x, y], turned: b > a };
            x += w;
            (w <= side && y + h <= side).then_some(place)
        })
        .collect()
}

fn small(v: V3) -> [i8; 3] {
    v.map(|v| (v * 127.).round() as i8)
}
fn corner(from: V3, p: &Point, tile: [f64; 2], light: [f64; 2], marks: [u8; 4], size: [i8; 2]) -> Corner {
    let at = sub(p.at, from).map(|v| (v * 256.).round() as i16);
    let ([a, b, c], [d, e, f]) = (small(p.up), small(p.along));
    Corner {
        at: [at[0], at[1], at[2], 0],
        up: [a, b, c, size[0]],
        along: [d, e, f, size[1]],
        tile: tile.map(|v| (v * 128.).round() as i16),
        light: light.map(|v| (v * 128.).round() as u16),
        marks,
    }
}

/// Where a sheet is cut into pieces: along `u` a bent one at every tile of its format, for each of them is flat. What has no tiles
/// bends smoothly. `places`: where light is measured, for the picture of it has to be stretched evenly over each piece.
fn cuts(sheet: &Sheet, places: &[Vec<f64>; 2]) -> [Vec<f64>; 2] {
    let bend = match sheet.form {
        Form::Flat { .. } | Form::Cut { .. } => None,
        Form::Bent { step, .. } | Form::Ring { step, .. } | Form::Pipe { step, .. } => Some(step.abs()),
    };
    let winds = matches!(sheet.form, Form::Pipe { .. });
    let facets = |step: f64| match sheet.marks[1] {
        SMOOTH => (step / 0.16).ceil(),
        layout => (1. / f64::from(LAYOUTS[layout as usize][0])).round().min((step / 0.06).ceil()),
    };
    [0, 1].map(|i| {
        let long = sheet.size[i];
        let piece = match (bend, i) {
            (Some(step), 0) => 1. / facets(step),
            (_, 1) if winds => 2.,
            _ if sheet.under => PIECE,
            _ => long,
        };
        let count = (long / piece - 1e-6).ceil().max(1.) as usize;
        let mut all: Vec<f64> = (0..=count).map(|k| (k as f64 * piece).min(long)).collect();
        let uneven = places[i].windows(3).filter(|p| (p[2] - 2. * p[1] + p[0]).abs() > 1e-6);
        all.extend(uneven.map(|p| p[1]));
        all.sort_by(f64::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        all
    })
}

/// Two triangles for each piece, going round the right way for whoever sees the front: nobody else sees them.
fn weave(to: &mut Vec<u32>, corners: &[Corner], first: usize, [w, h]: [usize; 2]) {
    let id = |i: usize, j: usize| (first + j * w + i) as u32;
    for j in 1..h {
        for i in 1..w {
            let four = [id(i - 1, j - 1), id(i, j - 1), id(i, j), id(i - 1, j)];
            let at = four.map(|c| corners[c as usize].at.map(f64::from));
            let side = |a: usize, b: usize| -> V3 { std::array::from_fn(|k| at[b][k] - at[a][k]) };
            let up: V3 = std::array::from_fn(|k| f64::from(corners[four[0] as usize].up[k]));
            let [a, b, c, d] = four;
            // in the middle of a ring without a hole two corners are at the same place
            to.extend(if dot(cross(side(0, 2), side(1, 3)), up) > 0. {
                [a, b, c, a, c, d]
            } else {
                [a, c, b, a, d, c]
            });
        }
    }
}

/// How much farther a sheet reaches than it should at each end, along `u` and `v`, so that no gap is left to look through.
fn laps(sheet: &Sheet) -> [[f64; 2]; 2] {
    match sheet.form {
        Form::Flat { .. } | Form::Cut { .. } => [[LAP; 2]; 2],
        // rings lie a little in front of the end of what is bent
        Form::Bent { .. } => [[0.; 2], [PROUD + LAP; 2]],
        Form::Pipe { .. } => [[0.; 2]; 2],
        // and what they begin at may be cut into larger pieces, which come nearer to the middle. Below the feet of an arch one must not
        // look behind it, as it stands out from the wall
        Form::Ring { up, radius, step, row, .. } => {
            let whole = up[1] != 0. || (sheet.size[0] * step).abs() > TAU - 1e-6;
            let feet = if whole { 0. } else { 0.04 / (radius * step.abs()) };
            [[feet; 2], [(radius * (1. - (step / 2.).cos()) + PROUD) / row, 0.]]
        }
    }
}

fn measure(mesh: &mut Mesh, from: V3, sheet: &Sheet, places: [Vec<f64>; 2], place: Place) {
    let pixel = |s: f64, t: f64| {
        let p = [number_of(&places[0], s), number_of(&places[1], t)];
        let p = if place.turned { [p[1], p[0]] } else { p };
        [p[0] + f64::from(place.at[0]) + 0.5, p[1] + f64::from(place.at[1]) + 0.5]
    };
    let [us, vs] = cuts(sheet, &places);
    let mut marks = sheet.marks;
    if matches!(sheet.form, Form::Bent { .. } | Form::Pipe { .. }) {
        marks[3] |= BENT;
    }
    // along a bend every tile is flat and looks its own way, unless there are none
    let flat = matches!(sheet.form, Form::Bent { .. }) && marks[1] != SMOOTH;
    let parts: Vec<&[f64]> = if flat { us.windows(2).collect() } else { vec![&us] };
    let end = |s: f64, all: &[f64], [before, after]: [f64; 2]| match s {
        s if s == all[0] => s - before,
        s if s == all[all.len() - 1] => s + after,
        _ => s,
    };
    let [across, along] = laps(sheet);
    // what a ring laps over shows as a joint
    let ring = matches!(sheet.form, Form::Ring { .. });
    if let Form::Cut { line, .. } = sheet.form {
        let whole = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]].map(|p| p.map(|v| v * (1. + 2. * LAP) - LAP));
        let first = mesh.corners.len() as u32;
        let part = beyond(&whole, line);
        for &[s, t] in &part {
            let tile = [sheet.first[0] + s, sheet.first[1] + t];
            mesh.corners.push(corner(from, &sheet.point(s, t), tile, pixel(s, t), marks, [0; 2]));
        }
        let to = if sheet.under { &mut mesh.under } else { &mut mesh.above };
        let front = dot(cross(sheet.point(1., 0.).along, [0., 1., 0.]), sheet.point(0., 0.).up) > 0.;
        for i in 2..part.len() as u32 {
            to.extend([first, first + if front { i - 1 } else { i }, first + if front { i } else { i - 1 }]);
        }
    }
    for part in parts.into_iter().filter(|_| !matches!(sheet.form, Form::Cut { .. })) {
        let first = mesh.corners.len();
        let way = flat.then(|| sheet.point((part[0] + part[1]) / 2., 0.));
        for &t in &vs {
            for &s in part {
                let (u, v) = (end(s, &us, across), end(t, &vs, along));
                let tile = [sheet.first[0] + u, sheet.first[1] + if ring { t } else { v }];
                let mut p = sheet.point(u, v);
                if let Some(way) = way {
                    (p.up, p.along) = (way.up, way.along);
                }
                mesh.corners.push(corner(from, &p, tile, pixel(s, t), marks, [0; 2]));
            }
        }
        let to = if sheet.under { &mut mesh.under } else { &mut mesh.above };
        weave(to, &mesh.corners, first, [part.len(), vs.len()]);
    }

    let [w, h] = [0, 1].map(|i| places[i].len() as u32);
    let (ahead, end) = match sheet.form {
        Form::Flat { .. } | Form::Cut { .. } => (0., INSIDE),
        Form::Bent { .. } | Form::Pipe { .. } => (CLEAR, INSIDE),
        Form::Ring { row, .. } => (0., if sheet.size[1] > 1. { CLEAR / row } else { INSIDE }),
    };
    for j in 0..h {
        for i in 0..w {
            let [s, t] = [places[0][i as usize], places[1][j as usize]];
            let inside = |v: f64, long: f64, end: f64| clamp(v, INSIDE.min(long / 2.), long - end.min(long / 2.));
            let p = sheet.point(inside(s, sheet.size[0], INSIDE), inside(t, sheet.size[1], end));
            let [x, y, z] = sub(add(p.at, mul(p.up, ahead)), from).map(|v| ((v + 64.) * 256.).round() as u32 & 0xffff);
            let [a, b] = if place.turned { [j, i] } else { [i, j] };
            let [px, py] = [place.at[0] + a, place.at[1] + b];
            let last = if place.turned { [h - 1, w - 1] } else { [w - 1, h - 1] };
            // which of the pixels beside it belong to the same sheet: left, right, above, below
            let beside =
                u32::from(a > 0) | u32::from(a < last[0]) << 1 | u32::from(b > 0) << 2 | u32::from(b < last[1]) << 3;
            let up = small(p.up).map(|v| u32::from(v as u8));
            let whole = sheet.point(s, t).at;
            mesh.samples.push([
                x | y << 16,
                z | px << 16 | py << 24,
                up[0] | up[1] << 8 | up[2] << 16 | beside << 24,
                turn(whole, p.up),
            ]);
        }
    }
}

/// What is left of a figure without corners that point inwards where `line[0] * s + line[1] * t > line[2]`.
fn beyond(figure: &[[f64; 2]], line: V3) -> Vec<[f64; 2]> {
    let off = |p: [f64; 2]| line[0] * p[0] + line[1] * p[1] - line[2];
    let next = figure.iter().cycle().skip(1);
    let mut left = Vec::new();
    for (&a, &b) in figure.iter().zip(next) {
        let (da, db) = (off(a), off(b));
        if da > 0. {
            left.push(a);
        }
        if (da > 0.) != (db > 0.) {
            left.push([0, 1].map(|i| mix(a[i], b[i], da / (da - db))));
        }
    }
    left
}

/// How far the rays of a sample are turned, in 65536ths. Neighbours get turns far apart, and sheets that meet in a line the same.
fn turn(at: V3, up: V3) -> u32 {
    let tall = up[1].abs() > 0.7;
    let [a, b] = if tall { [at[0], at[2]] } else { [at[0] + at[2], at[1]] };
    ((a * 0.754_877_666 + b * 0.569_840_291).rem_euclid(1.) * 65536.) as u32 & 0xffff
}

fn glow(mesh: &mut Mesh, from: V3, sheet: &Sheet) {
    let first = mesh.corners.len();
    let [us, vs] = cuts(sheet, &[vec![], vec![]]);
    let size = sheet.size.map(|n| n.min(127.) as i8);
    for &t in &vs {
        for &s in &us {
            let tile = [sheet.first[0] + s, sheet.first[1] + t];
            mesh.corners.push(corner(from, &sheet.point(s, t), tile, [s, t], sheet.marks, size));
        }
    }
    let to = if sheet.under { &mut mesh.under } else { &mut mesh.above };
    weave(to, &mesh.corners, first, [us.len(), vs.len()]);
    let half = |a: [f64; 2], b: [f64; 2]| mul(sub(sheet.point(b[0], b[1]).at, sheet.point(a[0], a[1]).at), 0.5);
    let [w, h] = sheet.size;
    let glow = sheet.marks[0];
    debug_assert!(usize::from(glow) < GLOWS.len());
    mesh.lights.push(Glowing {
        at: sheet.middle(),
        u: half([0., h / 2.], [w, h / 2.]),
        v: half([w / 2., 0.], [w / 2., h]),
        up: sheet.point(w / 2., h / 2.).up,
        glow,
    });
}

/// The glass of a lamp and the ring around it. Where it is on it goes into `light`, from 0 to 2 across.
fn disc(mesh: &mut Mesh, from: V3, lamp: &Lamp) {
    let u = norm(if lamp.up[1].abs() > 0.9 { [1., 0., 0.] } else { cross(lamp.up, [0., 1., 0.]) });
    let v = cross(lamp.up, u);
    let marks = [lamp.glow, 0, 0, GLOW];
    let first = mesh.corners.len() as u32;
    let mut put = |a: f64, b: f64| {
        let at = add(lamp.at, add(mul(lamp.up, 0.04), mul(add(mul(u, a), mul(v, b)), lamp.radius * 1.25)));
        let point = Point { at, up: lamp.up, along: u };
        mesh.corners.push(corner(from, &point, [0.; 2], [a + 1., b + 1.], marks, [1; 2]));
    };
    put(0., 0.);
    for i in 0..ROUND {
        let (sin, cos) = (TAU * f64::from(i) / f64::from(ROUND)).sin_cos();
        put(cos, sin);
    }
    let to = if lamp.at[1] < 0. { &mut mesh.under } else { &mut mesh.above };
    to.extend((0..ROUND).flat_map(|i| [first, first + 1 + i, first + 1 + (i + 1) % ROUND]));
}
/// Corners around a lamp.
const ROUND: u32 = 20;

/// Whether the chunk with its corner at `at` is the one that has to draw something with its middle there.
pub fn owns(at: [i32; 2], middle: V3) -> bool {
    let within = |v: f64, from: i32| (from..from + CHUNK).contains(&(v.floor() as i32));
    within(middle[0], at[0]) && within(middle[2], at[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces::faces;
    use crate::finish::{light, paints, DAY};
    use crate::maze::{Kind, Level, Maze};
    use crate::near::Maze as _;
    use crate::solid::{cuboid, Solid};

    fn room() -> Mesh {
        let mut s = Solid::new([64, 128]);
        s.carve(cuboid([68, 1, 132], [120, 20, 180]), 0);
        s.carve(cuboid([80, -8, 140], [100, 1, 164]), 0);
        s.cover(cuboid([80, 20, 140], [100, 21, 164]), light(DAY));
        mesh(s.at, &faces(&s, &paints()), &[], 192, 1.)
    }

    #[test]
    fn each_place_has_a_pixel_of_its_own() {
        let m = room();
        assert_eq!(m.spacing, 1.);
        let mut seen = std::collections::HashSet::new();
        for [_, b, _, _] in &m.samples {
            assert!(seen.insert(b >> 16), "two samples go to {}", b >> 16);
        }
        assert_eq!(m.lights.len(), 1);
        let l = m.lights[0];
        assert_eq!((l.at, l.up), ([90., 20., 152.], [0., -1., 0.]));
        assert_eq!((len(l.u), len(l.v)), (10., 12.));
    }

    /// Only the front of a triangle is drawn, and which side that is the card knows from the way its corners go round.
    #[test]
    fn corners_go_round_the_front() {
        let maze = Maze::new(Level { seed: 7, deep: 0 });
        let block = (0..).map(|x| [x, 0]).find(|b| maze.level.landmark(*b) == Kind::Slides).unwrap();
        for i in 0..16 {
            let works = maze.build([block[0] * 4 + i % 4, block[1] * 4 + i / 4]);
            let mut sheets = faces(&works.solid, &works.paints);
            sheets.extend(works.sheets);
            let m = mesh(works.solid.at, &sheets, &works.lamps, 192, 1.);
            for three in m.above.chunks(3).chain(m.under.chunks(3)) {
                let corners = [0, 1, 2].map(|k| m.corners[three[k] as usize]);
                let [a, b, c] = corners.map(|c| [0, 1, 2].map(|k| f64::from(c.at[k]) / 256.));
                let front = cross(sub(b, a), sub(c, a));
                let up = corners.iter().fold([0.; 3], |sum, c| add(sum, [0, 1, 2].map(|k| f64::from(c.up[k]))));
                assert!(len(front) < 1e-3 || dot(front, up) > 0., "{a:?} {b:?} {c:?} shows its back, up is {up:?}");
            }
        }
    }

    /// However the walls of a room are cut into sheets, light is measured at the same places on both sides of a cut.
    #[test]
    fn sheets_that_meet_measure_at_the_same_places() {
        let flat = |x: f64, z: f64, size: [f64; 2]| {
            let form = Form::Flat { at: [x, 9., z], u: [-1., 0., 0.], v: [0., 0., 1.], up: [0., -1., 0.] };
            Sheet { form, size, first: [0.; 2], marks: [0; 4], under: false }
        };
        let along = |s: &Sheet, i: usize, at: f64| -> Vec<f64> {
            marks_on(s, 2.)[i].iter().map(|n| at + if i == 0 { -n } else { *n }).collect()
        };
        // one from -3 to 10, and one beside it from 3 to 8
        let [a, b] = [along(&flat(10., 1., [13., 4.]), 0, 10.), along(&flat(8., 5., [5., 1.]), 0, 8.)];
        assert_eq!(a, [10., 8., 6., 4., 2., 0., -2., -3.]);
        assert_eq!(b, [8., 6., 4., 3.]);
        assert_eq!(along(&flat(8., 5., [5., 1.]), 1, 5.), [5., 6.]);
        // and the picture of the light is stretched evenly between them
        let places = marks_on(&flat(8., 5., [5., 1.]), 2.);
        assert_eq!([0., 1., 2., 4., 4.5, 5.].map(|s| number_of(&places[0], s)), [0., 0.5, 1., 2., 2.5, 3.]);
        assert_eq!(cuts(&flat(8., 5., [5., 1.]), &places), [vec![0., 4., 5.], vec![0., 1.]]);
    }

    #[test]
    fn triangles_show_their_fronts() {
        let m = room();
        for three in m.above.chunks(3).chain(m.under.chunks(3)) {
            let c = [0, 1, 2].map(|i| m.corners[three[i] as usize]);
            let at = c.map(|c| [0, 1, 2].map(|i| f64::from(c.at[i])));
            let up = [0, 1, 2].map(|i| f64::from(c[0].up[i]));
            assert!(dot(cross(sub(at[1], at[0]), sub(at[2], at[0])), up) > 0.);
        }
        assert!(!m.under.is_empty());
    }

    #[test]
    fn a_crowded_chunk_gets_fewer_measurements() {
        let mut s = Solid::new([0, 0]);
        for x in 0..16 {
            for z in 0..16 {
                s.carve(cuboid([x * 4, 0, z * 4], [x * 4 + 2, 90, z * 4 + 2]), 0);
            }
        }
        let m = mesh(s.at, &faces(&s, &paints()), &[], 128, 1.);
        assert!(m.spacing > 1.);
        assert!(m.samples.iter().all(|s| s[1] >> 16 & 0xff < 128 && s[1] >> 24 < 128));
    }
}
