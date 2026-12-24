//! The yard itself: where every container, pot and plant stands.
//!
//! +X is east, -Z is north. Visitors start at the south end of an alley and
//! walk north through a courtyard and a low garden to a flooded forecourt in
//! front of the great wall.
use crate::flora::{Flora, Species, species, tree_kinds};
use crate::grow::tree::skeleton;
use crate::hard::{self, *};
use crate::util::*;
use crate::world::*;
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const PAINTS: [[f32; 3]; 14] = [
    [0.030, 0.165, 0.165], // teal
    [0.285, 0.040, 0.022], // red
    [0.360, 0.092, 0.026], // orange
    [0.460, 0.255, 0.026], // mustard
    [0.045, 0.165, 0.050], // green
    [0.255, 0.430, 0.420], // aqua
    [0.018, 0.048, 0.125], // navy
    [0.135, 0.036, 0.026], // maroon
    [0.500, 0.470, 0.390], // cream
    [0.034, 0.105, 0.170], // steel
    [0.100, 0.145, 0.045], // olive
    [0.620, 0.340, 0.024], // yellow
    [0.050, 0.310, 0.350], // turquoise
    [0.090, 0.255, 0.050], // leaf green
];
const TEAL: usize = 0;
const RED: usize = 1;
const ORANGE: usize = 2;
const MUSTARD: usize = 3;
const GREEN: usize = 4;
const AQUA: usize = 5;
const NAVY: usize = 6;
const MAROON: usize = 7;
const CREAM: usize = 8;
const STEEL: usize = 9;
const OLIVE: usize = 10;
const YELLOW: usize = 11;
const TURQUOISE: usize = 12;
const LEAF: usize = 13;

/// A placed container.
#[derive(Clone, Copy)]
pub struct Can {
    pub m: Affine3A,
    pub len: f32,
}

/// Which edge of a container's roof.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Door,
    Back,
    Left,
    Right,
}

impl Can {
    fn top(&self, u: f32, v: f32) -> Vec3 {
        self.m.transform_point3(vec3(u * self.len * 0.5, H, v * W * 0.5))
    }
    /// Frame on a roof edge: +X along the edge, +Z outward. `t` in -1..1.
    fn edge(&self, s: Side, t: f32) -> Affine3A {
        let (hx, hz) = (self.len * 0.5, W * 0.5);
        let (p, a) = match s {
            Side::Right => (vec3(t * hx, H, hz), 0.0),
            Side::Left => (vec3(t * hx, H, -hz), PI),
            Side::Door => (vec3(hx + 0.03, H, t * hz), FRAC_PI_2),
            Side::Back => (vec3(-hx, H, t * hz), -FRAC_PI_2),
        };
        self.m * Affine3A::from_translation(p) * Affine3A::from_rotation_y(a)
    }
}

pub struct Door {
    pub obj: usize,
    /// Hinge frame with the leaf closed.
    base: Affine3A,
    pub sign: f32,
    pub open: f32,
    pub target: f32,
    pub speed: f32,
    /// The leaf as a box, where it is now.
    pub slab: Obb,
}

impl Door {
    fn new(base: Affine3A, sign: f32, open: f32) -> Self {
        let mut d = Door {
            obj: 0,
            base,
            sign,
            open,
            target: open,
            speed: 0.0,
            slab: Obb::new(Vec3::ZERO, vec3(DOOR_W * 0.5 - 0.01, DOOR_H * 0.5, 0.03), 0.0),
        };
        d.swing(open);
        d
    }
    /// Open to this angle. Returns the new frame of the leaf.
    pub fn swing(&mut self, open: f32) -> Affine3A {
        self.open = open;
        let f = self.base * Affine3A::from_rotation_y(self.sign * open);
        self.slab.c = f.transform_point3(vec3(-self.sign * DOOR_W * 0.5, DOOR_H * 0.5, 0.0));
        self.slab.ax = [f.matrix3.x_axis.into(), Vec3::Y, f.matrix3.z_axis.into()];
        f
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Viewpoint {
    pub name: &'static str,
    pub pos: Vec3,
    /// Time of day that suits it best.
    pub hour: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
}

/// Regular grid of ground heights for feet and planting.
#[derive(Default)]
pub struct Heights {
    h: Vec<f32>,
    nx: usize,
    nz: usize,
}

impl Heights {
    pub fn at(&self, x: f32, z: f32) -> f32 {
        if self.h.is_empty() {
            return 0.0;
        }
        let fx = ((x - YARD[0]) / YARD[2] * (self.nx - 1) as f32).clamp(0.0, self.nx as f32 - 1.001);
        let fz = ((z - YARD[1]) / YARD[3] * (self.nz - 1) as f32).clamp(0.0, self.nz as f32 - 1.001);
        let (i, j) = (fx as usize, fz as usize);
        let (a, b) = (fx - i as f32, fz - j as f32);
        let g = |i: usize, j: usize| self.h[j * self.nx + i];
        lerp(lerp(g(i, j), g(i + 1, j), a), lerp(g(i, j + 1), g(i + 1, j + 1), a), b)
    }
}

/// A finished yard, ready to draw and walk in.
pub struct Yard {
    pub world: World,
    pub doors: Vec<Door>,
    pub views: Vec<Viewpoint>,
    pub heights: Heights,
    pub bird_poses: Vec<u32>,
    pub butterfly_poses: Vec<u32>,
    pub leaf_mesh: u32,
    /// The ground-level containers, which can be walked into.
    pub rooms: Vec<Obb>,
}

#[derive(Default)]
struct Kit {
    c20: u32,
    c40: u32,
    dr: u32,
    dl: u32,
    pots: Vec<(u32, f32, f32)>,
    drums: Vec<u32>,
    pallet: u32,
    crates: Vec<u32>,
    tyre: u32,
    can: u32,
    ladder: u32,
    spool: u32,
    bench: u32,
    bollard: u32,
    mounds: Vec<u32>,
    sheets: Vec<u32>,
}

/// Builds the yard in small steps so a page can show progress in between.
pub struct Builder {
    w: World,
    fl: Flora,
    todo: Vec<Species>,
    total: usize,
    stage: usize,
    rng: Rng,
    k: Kit,
    doors: Vec<Door>,
    /// Ground-level containers.
    rooms: Vec<Obb>,
    /// Positions already taken by larger plants and props.
    taken: Vec<(Vec2, f32)>,
    heights: Heights,
    /// Skip the finest plant meshes to save memory.
    light: bool,
}

const PATH: [Vec2; 8] = [
    vec2(0.2, 30.0),
    vec2(0.1, 19.0),
    vec2(0.2, 12.0),
    vec2(-0.5, 6.0),
    vec2(-1.0, 0.0),
    vec2(0.5, -6.0),
    vec2(-0.7, -12.5),
    vec2(-0.2, -19.0),
];
/// Puddles: x, z, radius, depth.
const PUDDLES: [[f32; 4]; 9] = [
    [-4.4, 4.7, 1.7, 0.105],
    [-2.0, 1.0, 1.2, 0.085],
    [0.8, 10.4, 0.85, 0.075],
    [-8.3, 5.6, 1.3, 0.085],
    [1.6, -3.4, 1.4, 0.090],
    [-0.9, 3.5, 1.35, 0.100],
    [-1.8, -10.8, 1.0, 0.080],
    [-6.2, -0.1, 1.55, 0.098],
    [0.7, 6.4, 0.9, 0.085],
];

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (p - a - ab * t).length()
}
fn path_dist(x: f32, z: f32) -> f32 {
    PATH.windows(2).map(|s| seg_dist(vec2(x, z), s[0], s[1])).fold(1e9, f32::min)
}
/// Distance on the plan to the nearest of these boxes, negative within.
fn nearest(boxes: &[Obb], x: f32, z: f32) -> f32 {
    boxes.iter().map(|b| b.beside(x, z)).fold(1e9, f32::min)
}
/// Signed distance to the flooded forecourt's shoreline, negative in water.
fn pool_dist(x: f32, z: f32) -> f32 {
    let d = vec2((x + 1.0).abs() - 12.6, (z + 23.9).abs() - 3.6);
    let r = vec2(d.x.max(0.0), d.y.max(0.0)).length() + d.x.max(d.y).min(0.0);
    if r > 5.2 {
        return r; // more than 3 m from even the raggedest shore
    }
    r + fbm2(x * 0.35, z * 0.35, 0, 3, 21) * 1.5 - 0.6
}
/// Sea around the north-west, land elsewhere, for the country beyond the fence.
fn sea(x: f32, z: f32) -> f32 {
    let a = x.atan2(-z); // azimuth from north, clockwise
    let r = (x * x + z * z).sqrt();
    let k = smoothstep(-2.35, -2.05, a) * (1.0 - smoothstep(0.80, 1.05, a + fbm2(r * 0.01, a * 2.0, 0, 2, 4) * 0.2));
    k * smoothstep(58.0, 74.0, r)
}

impl Builder {
    pub fn new(light: bool) -> Self {
        let mut todo = species();
        let total = todo.len();
        todo.reverse();
        let mut w = World::default();
        Flora::make_room(&mut w.bank, light);
        Self {
            w,
            fl: Flora::default(),
            todo,
            total,
            stage: 0,
            rng: Rng::new(20260),
            k: Kit::default(),
            doors: vec![],
            rooms: vec![],
            taken: vec![],
            heights: Heights::default(),
            light,
        }
    }

    /// What the next slice of work is, in words.
    pub fn label(&self) -> String {
        match self.todo.last() {
            Some(s) => format!("Growing {}", s.words()),
            None => match self.stage {
                0 | 1 => "Stacking containers",
                2 => "Laying the ground",
                3 => "Raising the wall",
                4 | 5 => "Planting the yard",
                6 => "Letting the weeds in",
                _ => "Drawing the shoreline",
            }
            .into(),
        }
    }

    /// Do one slice of work. Returns progress in 0..1, or None when finished.
    pub fn step(&mut self) -> Option<f32> {
        if let Some(s) = self.todo.pop() {
            self.fl.add(&mut self.w.bank, &s, self.light);
            return Some(0.85 * (1.0 - self.todo.len() as f32 / self.total as f32));
        }
        self.stage += 1;
        match self.stage {
            1 => self.kit(),
            2 => self.stacks(),
            3 => self.ground(),
            4 => self.wall(),
            5 => self.gardens(),
            6 => self.courtyard(),
            7 => self.fill(),
            8 => self.surroundings(),
            _ => return None,
        }
        Some(0.85 + 0.15 * self.stage as f32 / 8.0)
    }

    pub fn finish(mut self) -> Yard {
        while self.step().is_some() {}
        let poses = |n: &str| self.fl.all(n).to_vec();
        let leaf_mesh = {
            let mut g = crate::mesh::FMesh::default();
            let l = crate::mesh::Leaf {
                len: 0.075,
                width: 0.034,
                fold: 0.25,
                droop: 0.25,
                twist: 0.3,
                rows: 3,
                shape: crate::mesh::Shape::Oval,
            };
            let w = crate::grow::wind(0.0, 0.0, 0.0, 0.0);
            g.leaf(
                vec3(-0.035, 0.0, 0.0),
                Vec3::X,
                Vec3::Y,
                &l,
                w,
                w,
                crate::grow::tint(0.8, 1.0, crate::grow::m::DRY, 0.0),
                None,
            );
            self.w.bank.leaf(vec![g], 1.0, 0.002)
        };
        self.w.stacks = joined(&self.w.blinds);
        Yard {
            doors: self.doors,
            views: views(),
            heights: self.heights,
            bird_poses: poses("bird"),
            butterfly_poses: poses("butterfly"),
            leaf_mesh,
            rooms: self.rooms,
            world: self.w,
        }
    }

    fn kit(&mut self) {
        let b = &mut self.w.bank;
        let k = &mut self.k;
        k.c20 = b.hard(vec![container_body(L20, 0), container_body(L20, 1)]);
        k.c40 = b.hard(vec![container_body(L40, 0), container_body(L40, 1)]);
        k.dr = b.hard(vec![door_leaf(true, 0), door_leaf(true, 1)]);
        k.dl = b.hard(vec![door_leaf(false, 0), door_leaf(false, 1)]);
        for (r, h, m) in [
            (0.24, 0.40, hm::TERRACOTTA),
            (0.17, 0.27, hm::TERRACOTTA),
            (0.31, 0.46, hm::TERRACOTTA),
            (0.21, 0.34, hm::PLASTIC),
            (0.29, 0.38, hm::PLASTIC),
            (0.12, 0.19, hm::TERRACOTTA),
        ] {
            let id = b.hard(vec![pot(r, h, m)]);
            k.pots.push((id, r, h));
        }
        for (r, o) in [(true, false), (false, false), (true, true)] {
            k.drums.push(b.hard(vec![drum(r, o)]));
        }
        k.pallet = b.hard(vec![pallet()]);
        k.crates = vec![b.hard(vec![crate_box(0.55, 0.32, 0.38)]), b.hard(vec![crate_box(0.80, 0.55, 0.60)])];
        k.tyre = b.hard(vec![tyre()]);
        k.can = b.hard(vec![watering_can()]);
        k.ladder = b.hard(vec![ladder(3.3)]);
        k.spool = b.hard(vec![spool()]);
        k.bench = b.hard(vec![bench()]);
        k.bollard = b.hard(vec![bollard()]);
        for (s, r, h) in [(1, 0.85, 0.20), (2, 1.25, 0.26), (3, 0.55, 0.15)] {
            k.mounds.push(b.hard(vec![mound(s, r, h)]));
        }
        for s in 1..=3 {
            k.sheets.push(b.hard(vec![hard::sheet(s, 2.3, 0.95)]));
        }
        for id in [k.can, k.tyre, k.bollard, k.pallet] {
            b.defs[id as usize].fade = 0.004;
        }
        for (id, _, _) in &k.pots {
            b.defs[*id as usize].fade = 0.004;
        }
    }

    // ------------------------------------------------------------ containers

    /// Place a container. `yaw` in degrees: 0 = doors east, -90 = doors south.
    fn can(&mut self, x: f32, y: f32, z: f32, yaw: f32, long: bool, paint: usize, rust: f32, open: (f32, f32)) -> Can {
        let len = if long { L40 } else { L20 };
        let yaw = yaw.to_radians();
        let m = Affine3A::from_translation(vec3(x, y, z)) * Affine3A::from_rotation_y(yaw);
        let seed = self.rng.f();
        let livery = (self.rng.f() * 7.99).floor();
        let col = Vec3::from(PAINTS[paint]) * self.rng.r(0.86, 1.12);
        let moss = if y > 0.1 { self.rng.r(0.30, 0.55) } else { self.rng.r(0.42, 0.66) };
        let a = [seed, col.x, col.y, col.z];
        self.w.place(if long { self.k.c40 } else { self.k.c20 }, &m, a, [rust, livery, moss, len]);
        for (mesh, side, o) in [(self.k.dr, -1.0f32, open.0), (self.k.dl, 1.0, open.1)] {
            let base = m
                * Affine3A::from_translation(vec3(len * 0.5 - 0.045, DOOR_Y, side * 1.131))
                * Affine3A::from_rotation_y(FRAC_PI_2);
            let mut d = Door::new(base, -side, o);
            d.obj = self.w.place(mesh, &d.swing(o), a, [rust, livery, moss, 0.0]);
            self.doors.push(d);
        }
        let body = Obb {
            c: vec3(x, y + H * 0.5, z),
            h: vec3(len * 0.5, H * 0.5, W * 0.5),
            ax: [Quat::from_rotation_y(yaw) * Vec3::X, Vec3::Y, Quat::from_rotation_y(yaw) * Vec3::Z],
        };
        let gi = {
            let rusty = vec3(0.20, 0.085, 0.040);
            col.lerp(rusty, 0.25 + 0.35 * rust) * 0.85
        };
        // ground-level boxes can be walked into once their doors are open
        if y < 0.5 {
            let t = 0.05;
            let walls = [
                (vec3(0.0, 0.075, 0.0), vec3(len * 0.5, 0.075, W * 0.5)),
                (vec3(0.0, H - 0.05, 0.0), vec3(len * 0.5, 0.05, W * 0.5)),
                (vec3(0.0, H * 0.5, W * 0.5 - t), vec3(len * 0.5, H * 0.5, t)),
                (vec3(0.0, H * 0.5, -W * 0.5 + t), vec3(len * 0.5, H * 0.5, t)),
                (vec3(-len * 0.5 + t, H * 0.5, 0.0), vec3(t, H * 0.5, W * 0.5)),
            ]
            .map(|(c, h)| Obb { c: m.transform_point3(c), h, ax: body.ax });
            self.w.solids.extend(walls);
            if open.0 + open.1 > 0.5 {
                self.w.gi_boxes.extend(walls.each_ref().map(GiBox::wall));
            } else {
                self.w.shut.push(Shut { pair: self.doors.len() / 2 - 1, block: self.w.gi_boxes.len(), walls });
            }
            self.rooms.push(body);
        } else {
            self.w.solids.push(body);
        }
        if open.0 + open.1 < 0.5 {
            // one on the ground hides what lies beneath it, too
            let root = if y < 0.5 { 0.4 } else { 0.0 };
            self.w.blinds.push(Obb { c: body.c - Vec3::Y * root, h: body.h + vec3(-0.05, root - 0.05, -0.05), ..body });
            self.w.gi_boxes.push(GiBox::new(&body, gi));
        }
        Can { m, len }
    }

    fn stack(&mut self, x: f32, z: f32, yaw: f32, long: bool, paints: &[usize]) -> Can {
        let mut last = None;
        for (k, p) in paints.iter().enumerate() {
            let (dx, dz, dy) =
                if k == 0 { (0.0, 0.0, 0.0) } else { (self.rng.s(0.14), self.rng.s(0.20), self.rng.s(1.6)) };
            let rust = self.rng.r(0.30, 0.78);
            last = Some(self.can(x + dx, k as f32 * H, z + dz, yaw + dy, long, *p, rust, (0.0, 0.0)));
        }
        last.unwrap()
    }

    // ------------------------------------------------------------ planting

    fn motion(name: &str) -> (f32, f32) {
        match name {
            "coconut" => (0.45, 1.2),
            "rain" | "fig" => (0.34, 1.0),
            "slim" => (0.40, 1.0),
            "fartree" => (0.10, 0.5),
            "sapling" => (0.14, 1.0),
            "areca" | "banana" | "fanpalm" | "papyrus" | "reeds" => (0.17, 1.0),
            "heliconia" | "taro" | "treefern" => (0.11, 0.9),
            "liana" => (0.30, 0.4),
            "ivy_l" | "ivy_m" => (0.16, 0.6),
            "ivy_s" | "ivy_n" | "pothos" | "pothos_n" | "bougain" | "pinkvine" => (0.11, 0.8),
            "carpet" | "creeper" | "creeper_l" | "climber" => (0.02, 0.4),
            "litter" => (0.0, 0.0),
            "pads" => (0.0, 0.12),
            "monstera" | "nest" | "bromeliad" | "fern" => (0.05, 0.7),
            _ => (0.09, 0.8),
        }
    }

    fn put(&mut self, name: &str, m: Affine3A) -> usize {
        let id = self.fl.pick(name, &mut self.rng);
        self.put_id(name, id, m)
    }
    fn put_id(&mut self, name: &str, id: u32, m: Affine3A) -> usize {
        let (sway, bob) = Self::motion(name);
        let s = m.x_axis.length();
        let r = &mut self.rng;
        let a = [r.f(), sway * s, bob * s, r.r(0.88, 1.12)];
        let b = [r.s(0.13), r.f().powi(3) * 0.16, 0.0, 0.0];
        self.w.place(id, &m, a, b)
    }
    /// Stand a plant upright at a world position with a random heading.
    fn at(&mut self, name: &str, p: Vec3, s: f32) -> usize {
        let y = self.rng.f() * TAU;
        self.turned(name, p, s, y)
    }
    fn turned(&mut self, name: &str, p: Vec3, s: f32, yaw: f32) -> usize {
        self.put(name, Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(yaw), p))
    }
    /// Plant in the ground.
    fn grow(&mut self, name: &str, x: f32, z: f32, s: f32) -> usize {
        let p = vec3(x, self.heights.at(x, z) - 0.015, z);
        self.taken.push((vec2(x, z), 0.35 * s));
        self.at(name, p, s)
    }
    /// Hang a climber from a roof edge.
    fn hang(&mut self, c: &Can, side: Side, t: f32, name: &str, s: f32) {
        let m = c.edge(side, t) * Affine3A::from_scale(vec3(s, s, s));
        self.put(name, m);
    }
    /// Soft volume that dims and tints the light probes behind foliage.
    fn blob(&mut self, c: Vec3, r: f32, dens: f32) {
        if self.w.gi_blobs.len() < 72 {
            self.w.gi_blobs.push(Blob { c: c.extend(r).to_array(), col: [0.045, 0.105, 0.025, dens] });
        }
    }
    /// Bed of soil with a cluster of plants on a roof. u, v in -1..1.
    fn bed(&mut self, c: &Can, u: f32, v: f32, size: f32, names: &[(&str, f32)]) {
        let k = self.rng.n(self.k.mounds.len());
        let p = c.top(u, v);
        let yaw = self.rng.f() * TAU;
        let m = Affine3A::from_scale_rotation_translation(vec3(size, size, size * 0.8), Quat::from_rotation_y(yaw), p);
        let sd = self.rng.f();
        self.w.place(self.k.mounds[k], &m, [sd, 0.1, 0.1, 0.1], [0.5, 0.0, 0.7, 0.0]);
        let n = names.len();
        for (i, (name, s)) in names.iter().enumerate() {
            let a = i as f32 * crate::grow::GOLDEN + yaw;
            let r = if i == 0 { 0.0 } else { (i as f32 / n as f32).sqrt() * size * 0.75 };
            let q = p + vec3(a.cos() * r, 0.10 * size * (1.0 - r / size).max(0.1), a.sin() * r);
            let k = if matches!(*name, "bush" | "loose" | "broad" | "jasmine" | "fern") { 1.32 } else { 1.0 };
            let s = s * k * self.rng.r(0.88, 1.14);
            self.at(name, q, s);
        }
    }

    /// Let a whole roof go wild between its planted beds.
    fn wild(&mut self, c: &Can, n: usize) {
        let k = if c.len > 8.0 { n * 2 } else { n };
        for i in 0..k {
            let u = self.rng.s(0.93);
            let v = (((i as f32 + 0.5) * 0.618).fract() * 2.0 - 1.0) * 0.86;
            let (name, s) = *self.rng.pick(&[
                ("turf", 1.1),
                ("carpet", 1.15),
                ("carpet", 0.95),
                ("fern", 1.0),
                ("turf", 0.9),
                ("weeds", 1.1),
                ("tuft", 0.9),
                ("litter", 0.9),
                ("fern", 1.3),
                ("bush", 0.75),
            ]);
            let s = s * self.rng.r(0.8, 1.2);
            let p = c.top(u, v);
            self.at(name, p - Vec3::Y * 0.01, s);
        }
    }

    fn prop(&mut self, id: u32, p: Vec3, yaw: f32, s: f32, paint: Vec3, rust: f32, moss: f32) -> usize {
        let m = Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(yaw), p);
        let sd = self.rng.f();
        self.w.place(id, &m, [sd, paint.x, paint.y, paint.z], [rust, 0.0, moss, 0.0])
    }
    /// Pot number `k` with something growing in it. Returns the rim height.
    fn potted(&mut self, k: usize, x: f32, z: f32, s: f32, name: &str, ps: f32) -> f32 {
        let y = self.heights.at(x, z).max(WATER_Y);
        self.potted_at(k, vec3(x, y, z), s, name, ps)
    }
    fn potted_at(&mut self, k: usize, p: Vec3, s: f32, name: &str, ps: f32) -> f32 {
        let (id, r, h) = self.k.pots[k];
        let yaw = self.rng.f() * TAU;
        let c = *self.rng.pick(&[
            [0.05, 0.13, 0.09],
            [0.035, 0.045, 0.065],
            [0.12, 0.12, 0.11],
            [0.10, 0.045, 0.03],
            [0.03, 0.07, 0.10],
        ]);
        self.prop(id, p, yaw, s, Vec3::from(c), 0.2, 0.35);
        self.taken.push((vec2(p.x, p.z), r * s + 0.05));
        if !name.is_empty() {
            self.at(name, p + Vec3::Y * (h * s - 0.035), ps);
        }
        self.w.solids.push(Obb::new(p + Vec3::Y * h * s * 0.5, vec3(r * 0.75, h * 0.5, r * 0.75) * s, 0.0));
        p.y + h * s
    }

    fn wall_dist(&self, x: f32, z: f32) -> f32 {
        nearest(&self.rooms, x, z)
    }
    fn free(&self, x: f32, z: f32, r: f32) -> bool {
        self.taken.iter().all(|(p, q)| (*p - vec2(x, z)).length_squared() > (r + q) * (r + q))
    }

    /// Canopy tree with lianas and climbers.
    fn tree(&mut self, name: &str, k: usize, x: f32, z: f32, s: f32, yaw: f32, hang: usize) {
        let id = self.fl.nth(name, k);
        let y = self.heights.at(x, z);
        let m =
            Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(yaw), vec3(x, y - 0.05, z));
        self.put_id(name, id, m);
        self.taken.push((vec2(x, z), 0.9 * s));
        let (_, seed, t) = tree_kinds().into_iter().filter(|q| q.0 == name).nth(k).unwrap();
        let sk = skeleton(seed, &t);
        self.w.solids.push(Obb::new(vec3(x, y + 2.0, z), vec3(t.trunk_r * 0.9 * s, 2.0, t.trunk_r * 0.9 * s), yaw));
        for i in 0..hang {
            let a = sk.anchors[(i * 7 + 3) % sk.anchors.len()];
            let p = m.transform_point3(a);
            let yaw = self.rng.f() * TAU;
            let q = self.rng.r(0.7, 1.15);
            self.put("liana", Affine3A::from_scale_rotation_translation(Vec3::splat(q), Quat::from_rotation_y(yaw), p));
        }
        let ty = lerp(t.fork, t.height, 0.62) * s;
        for i in 0..4 {
            let a = i as f32 / 4.0 * TAU + yaw;
            let r = t.spread * 0.45 * s;
            self.blob(vec3(x + a.cos() * r, y + ty, z + a.sin() * r), t.spread * 0.52 * s, 0.34);
        }
    }

    // ------------------------------------------------------------ the layout

    fn stacks(&mut self) {
        // the alley, west side
        let a1 = self.can(-4.35, 0.0, 15.2, -90.0, false, TEAL, 0.52, (0.0, 0.0));
        let a2 = self.can(-4.52, H, 14.5, -87.0, false, RED, 0.62, (0.0, 0.0));
        self.stack(-7.05, 15.6, -90.0, false, &[OLIVE, MAROON]);
        self.stack(-7.4, 22.4, -82.0, false, &[GREEN]);
        // east side: long boxes
        let b1 = self.can(4.25, 0.0, 12.6, -90.0, true, ORANGE, 0.60, (0.0, 0.0));
        let b2 = self.can(4.36, H, 12.15, -88.9, true, TEAL, 0.58, (0.0, 0.0));
        self.stack(7.2, 14.6, -90.0, true, &[MUSTARD, MAROON]);
        self.stack(5.2, 22.9, -96.0, false, &[STEEL]);
        // white box with doors to the court, a red one skewed on top
        let b4 = self.can(5.95, 0.0, 2.45, 180.0, false, CREAM, 0.50, (0.0, 0.0));
        let b5 = self.can(5.72, H, 2.30, 184.5, false, MAROON, 0.66, (0.0, 0.0));

        // courtyard, south side
        let c1 = self.can(-8.3, 0.0, 10.75, 0.0, false, NAVY, 0.45, (0.0, 0.0));
        let c1b = self.can(-8.55, H, 10.80, 1.5, false, AQUA, 0.42, (0.0, 0.0));
        // west side: a row of ends, one of them open
        let d1 = self.can(-15.75, 0.0, 7.45, 0.0, false, GREEN, 0.50, (0.0, 0.0));
        let d2 = self.can(-15.95, 0.0, 4.60, 0.0, false, STEEL, 0.55, (3.75, 2.05));
        let d3 = self.can(-15.70, 0.0, 1.85, 0.0, false, ORANGE, 0.64, (0.0, 0.0));
        let d4 = self.can(-15.85, 0.0, -0.80, 0.0, false, TEAL, 0.60, (0.0, 0.0));
        let d5 = self.can(-15.60, H, 6.30, -1.0, false, MAROON, 0.55, (0.0, 0.0));
        let d6 = self.can(-15.30, H, 0.70, 2.5, false, MUSTARD, 0.60, (0.0, 0.0));
        // north side, with the askew box of the picture
        let e1 = self.can(-10.4, 0.0, -5.6, 0.0, false, MAROON, 0.70, (0.0, 0.0));
        let e2 = self.can(-5.1, 0.0, -6.9, -90.0, false, GREEN, 0.40, (0.0, 0.0));
        let e3 = self.can(-7.0, H, -5.5, -28.0, false, OLIVE, 0.56, (0.0, 0.0));

        // low garden
        let g1 = self.can(3.75, 0.0, -8.9, -84.0, false, ORANGE, 0.55, (0.0, 0.0));
        let g2 = self.can(-5.2, 0.0, -16.4, -96.0, false, RED, 0.60, (0.0, 0.0));
        let g3 = self.can(7.6, 0.0, -12.6, -90.0, false, MAROON, 0.60, (0.0, 0.0));
        let g3b = self.can(7.5, H, -12.2, -87.5, false, RED, 0.52, (0.0, 0.0));
        let g4 = self.can(-11.4, 0.0, -15.2, -52.0, false, ORANGE, 0.66, (0.0, 0.0));
        let g5 = self.can(5.1, 0.0, -17.6, 28.0, false, ORANGE, 0.62, (0.0, 0.0));
        let g6 = self.can(11.9, 0.0, -7.4, -90.0, false, STEEL, 0.55, (0.0, 0.0));

        // the edges of the yard
        for (x, z, yaw, long, p) in [
            (-23.5, 11.0, -90.0, true, &[RED, STEEL, GREEN][..]),
            (-23.8, -2.5, -88.0, true, &[MUSTARD, TEAL]),
            (-22.6, -15.5, -90.0, true, &[MAROON, ORANGE, NAVY]),
            (-13.6, 14.6, 0.0, false, &[RED, TEAL]),
            (-14.2, 19.0, 4.0, false, &[MUSTARD, GREEN]),
            (12.2, 15.6, -90.0, true, &[STEEL, RED, TEAL]),
            (13.4, 2.4, -90.0, true, &[GREEN, ORANGE]),
            (16.4, -9.8, -90.0, true, &[NAVY, MUSTARD, RED]),
            (17.2, -23.6, -92.0, true, &[ORANGE, TEAL]),
            (-19.6, -27.8, -40.0, false, &[TEAL]),
            (-4.6, 29.6, 2.0, true, &[MAROON, GREEN]),
            (8.0, 29.2, -3.0, true, &[TEAL, ORANGE]),
        ] {
            let c = self.stack(x, z, yaw, long, p);
            self.crown(&c, long);
        }

        let hold = [a1, a2, b1, b2, b4, b5, c1, c1b, d1, d2, d3, d4, d5, d6, e1, e2, e3, g1, g2, g3, g3b, g4, g5, g6];
        self.dress(&hold);
    }

    /// Loose growth along the top of a background stack.
    fn crown(&mut self, c: &Can, long: bool) {
        let n = if long { 4 } else { 2 };
        for i in 0..n {
            let u = lerp(-0.85, 0.85, (i as f32 + self.rng.f()) / n as f32);
            let v = self.rng.s(0.5);
            let big = *self.rng.pick(&["bush", "loose", "pygmy", "sapling", "broad", "fanclump", "tuft"]);
            let s = self.rng.r(1.0, 1.5);
            self.bed(c, u, v, 0.9, &[(big, s), ("fern", 1.2), ("tuft", 1.0)]);
        }
        for (side, t) in [(Side::Door, 0.0), (Side::Right, self.rng.s(0.6)), (Side::Left, self.rng.s(0.6))] {
            if self.rng.chance(0.75) {
                let n = *self.rng.pick(&["ivy_s", "ivy_m", "ivy_s", "pothos"]);
                self.hang(c, side, t, n, 1.0);
            }
        }
    }

    /// Plants on and over the containers seen up close.
    fn dress(&mut self, c: &[Can]) {
        let [a1, a2, b1, b2, b4, b5, c1, c1b, d1, d2, d3, d4, d5, d6, e1, e2, e3, g1, g2, g3, g3b, g4, g5, g6] = *c
        else {
            unreachable!()
        };
        use Side::*;
        for (c, n) in [
            (&a2, 9),
            (&b2, 9),
            (&b5, 10),
            (&c1b, 8),
            (&d5, 8),
            (&d6, 8),
            (&d4, 7),
            (&e1, 9),
            (&e2, 11),
            (&e3, 12),
            (&g1, 14),
            (&g2, 14),
            (&g3b, 13),
            (&g4, 14),
            (&g5, 14),
            (&g6, 12),
            (&d3, 5),
        ] {
            self.wild(c, n);
        }
        // alley west: fronds and ivy spilling over the red box
        self.bed(&a2, 0.35, -0.1, 1.0, &[("pygmy", 1.15), ("fern", 1.3), ("fern", 1.1), ("tuft", 0.9)]);
        self.bed(&a2, -0.55, 0.1, 1.1, &[("loose", 1.2), ("bush", 1.0), ("fern", 1.2)]);
        self.hang(&a2, Left, -0.35, "ivy_s", 1.0);
        self.hang(&a2, Left, 0.55, "ivy_n", 1.0);
        self.hang(&a2, Door, -0.35, "pothos", 0.8);
        self.hang(&a1, Left, -0.75, "ivy_s", 0.9);
        // alley east
        self.bed(&b2, 0.72, 0.0, 1.0, &[("bush", 1.0), ("fern", 1.2), ("tuft", 0.8)]);
        self.bed(&b2, 0.10, 0.2, 1.1, &[("broad", 1.1), ("fern", 1.3), ("cordyline", 1.0)]);
        self.bed(&b2, -0.55, -0.1, 1.2, &[("fanclump", 1.0), ("loose", 1.0), ("fern", 1.2)]);
        self.hang(&b2, Right, 0.30, "ivy_m", 1.0);
        self.hang(&b2, Right, -0.42, "ivy_s", 1.05);
        self.hang(&b2, Right, -0.80, "ivy_m", 0.9);
        self.hang(&b2, Door, 0.55, "ivy_n", 0.9);
        self.hang(&b1, Back, 0.0, "ivy_s", 1.0);
        // white and red boxes: the flowering corner
        self.bed(&b5, 0.55, 0.45, 0.9, &[("jasmine", 1.1), ("fern", 1.0)]);
        self.bed(&b5, -0.35, -0.1, 1.2, &[("sapling", 1.1), ("loose", 1.1), ("fern", 1.2), ("croton", 1.0)]);
        self.hang(&b5, Door, 0.15, "bougain", 1.0);
        self.hang(&b5, Left, 0.78, "pinkvine", 1.15);
        self.hang(&b5, Right, 0.52, "bougain", 1.05);
        self.hang(&b5, Left, -0.10, "ivy_m", 0.9);
        self.hang(&b4, Door, -0.55, "pinkvine", 0.72);
        // courtyard south and west
        self.bed(&c1b, 0.45, 0.0, 1.0, &[("areca", 0.75), ("fern", 1.2), ("tuft", 0.9)]);
        self.bed(&c1b, -0.45, 0.0, 1.0, &[("bush", 1.1), ("fern", 1.2)]);
        self.hang(&c1, Back, 0.2, "ivy_n", 0.9);
        self.hang(&c1b, Left, 0.40, "ivy_m", 0.95);
        self.hang(&c1b, Left, -0.40, "ivy_s", 1.0);
        self.hang(&c1b, Door, 0.1, "ivy_m", 0.8);
        self.hang(&d5, Door, 0.2, "ivy_s", 1.0);
        self.hang(&d6, Door, -0.2, "ivy_m", 0.9);
        self.hang(&d6, Door, 0.6, "pothos_n", 1.2);
        self.bed(&d5, 0.55, 0.0, 1.1, &[("pygmy", 1.2), ("bush", 0.9), ("fern", 1.2)]);
        self.bed(&d6, 0.50, 0.1, 1.1, &[("loose", 1.3), ("fern", 1.2), ("tuft", 1.0)]);
        self.bed(&d6, -0.4, 0.0, 1.2, &[("sapling", 1.2), ("bush", 1.0)]);
        self.hang(&d1, Door, 0.0, "pothos", 0.9);
        self.bed(&d4, 0.35, -0.5, 0.8, &[("fern", 1.3), ("tuft", 1.0)]);
        self.hang(&d4, Left, 0.4, "ivy_s", 0.9);
        let _ = d2;
        // courtyard north: ivy over the corner of the askew box
        self.bed(&e3, 0.40, 0.25, 0.9, &[("fern", 1.4), ("bush", 0.9), ("tuft", 0.9)]);
        self.bed(&e3, -0.55, 0.0, 1.2, &[("sapling", 1.1), ("loose", 1.0), ("fern", 1.3)]);
        self.hang(&e3, Right, 0.72, "ivy_n", 0.85);
        self.hang(&e3, Right, -0.55, "ivy_m", 0.80);
        self.hang(&e3, Door, -0.7, "pothos_n", 1.3);
        self.bed(&e1, -0.65, 0.2, 0.9, &[("monstera", 1.0), ("fern", 1.2)]);
        self.hang(&e1, Right, -0.7, "ivy_s", 0.9);
        self.hang(&e1, Right, 0.05, "pothos", 1.0);
        self.hang(&e1, Door, 0.4, "ivy_n", 0.7);
        self.hang(&e2, Right, 0.62, "ivy_n", 0.75);
        self.hang(&d3, Door, -0.6, "ivy_n", 0.7);
        self.hang(&d4, Door, 0.3, "ivy_s", 0.9);
        self.hang(&d5, Door, -0.7, "pothos_n", 1.3);
        self.hang(&c1, Left, 0.75, "ivy_n", 0.75);
        self.bed(&e2, 0.62, 0.3, 0.7, &[("nest", 1.0), ("fern", 1.0)]);
        // low garden roofs: the heart of the high view
        self.bed(&g1, 0.52, 0.1, 1.15, &[("pygmy", 1.55), ("fern", 1.3), ("bush", 0.8), ("tuft", 0.9)]);
        self.bed(&g1, -0.45, -0.1, 1.0, &[("monstera", 1.1), ("fern", 1.2), ("carpet", 1.2)]);
        self.hang(&g1, Door, 0.15, "pothos", 0.95);
        self.hang(&g1, Left, 0.45, "ivy_s", 0.95);
        self.hang(&g1, Door, -0.8, "ivy_n", 0.7);
        self.bed(&g2, 0.45, 0.0, 1.25, &[("bush", 1.55), ("fern", 1.2), ("carpet", 1.3)]);
        self.bed(&g2, -0.35, 0.2, 1.15, &[("pygmy", 1.7), ("fern", 1.3), ("croton", 0.9)]);
        self.hang(&g2, Door, 0.5, "ivy_s", 0.9);
        self.hang(&g2, Right, 0.35, "ivy_s", 1.0);
        self.hang(&g2, Left, 0.1, "pothos", 1.0);
        self.bed(&g3b, 0.5, 0.0, 1.0, &[("loose", 1.3), ("fern", 1.2), ("tuft", 1.0)]);
        self.bed(&g3b, -0.5, 0.0, 1.1, &[("pygmy", 1.3), ("bush", 1.0)]);
        self.hang(&g3b, Right, 0.35, "ivy_m", 1.0);
        self.hang(&g3b, Door, 0.4, "ivy_s", 0.9);
        self.hang(&g3, Right, -0.6, "ivy_s", 0.9);
        self.bed(&g4, 0.35, 0.0, 1.3, &[("taro", 1.3), ("monstera", 1.2), ("fern", 1.2)]);
        self.bed(&g4, -0.45, 0.1, 1.1, &[("bush", 1.3), ("fern", 1.3)]);
        self.hang(&g4, Right, 0.3, "ivy_s", 1.0);
        self.hang(&g4, Door, 0.0, "pothos", 0.9);
        self.bed(&g5, 0.35, 0.0, 1.1, &[("fern", 1.7), ("fern", 1.3), ("bush", 0.9)]);
        self.bed(&g5, -0.4, 0.2, 1.1, &[("treefern", 0.85), ("fern", 1.2), ("monstera", 0.9)]);
        self.hang(&g5, Right, -0.2, "ivy_s", 1.0);
        self.hang(&g5, Door, 0.0, "ivy_n", 0.75);
        self.bed(&g1, 0.02, 0.2, 1.0, &[("bush", 1.25), ("fern", 1.3), ("tuft", 1.0)]);
        self.bed(&g2, 0.05, -0.2, 1.0, &[("loose", 1.2), ("fern", 1.4), ("bush", 0.9)]);
        self.bed(&g2, 0.82, -0.3, 0.8, &[("fern", 1.4), ("cordyline", 1.0)]);
        self.bed(&g3b, 0.0, 0.1, 1.0, &[("bush", 1.4), ("fern", 1.2)]);
        self.bed(&g5, 0.0, 0.0, 1.0, &[("bush", 1.3), ("fern", 1.2), ("carpet", 1.3)]);
        self.bed(&g4, 0.0, 0.0, 1.0, &[("fern", 1.5), ("bush", 1.1), ("carpet", 1.3)]);
        self.hang(&g1, Left, -0.35, "ivy_n", 0.8);
        self.hang(&g2, Left, -0.55, "ivy_s", 0.9);
        self.hang(&g3b, Right, -0.35, "ivy_s", 1.0);
        self.hang(&g5, Left, 0.3, "ivy_s", 0.95);
        self.bed(&e2, -0.25, 0.2, 0.9, &[("bush", 1.1), ("fern", 1.3), ("tuft", 1.0)]);
        self.hang(&e2, Left, 0.5, "ivy_s", 0.9);
        self.hang(&e2, Back, 0.0, "pothos", 1.0);
        self.bed(&g6, 0.3, 0.0, 1.2, &[("areca", 0.8), ("bush", 1.0), ("fern", 1.2)]);
        self.hang(&g6, Right, 0.2, "ivy_s", 1.0);
    }

    /// The great wall across the forecourt.
    fn wall(&mut self) {
        let rows = [2usize, 3, 4, 5, 5, 6, 5, 6, 5, 4, 5, 4];
        let wheel = [CREAM, GREEN, AQUA, ORANGE, TEAL, RED, CREAM, NAVY, MAROON, LEAF, STEEL, TURQUOISE, YELLOW];
        let mut prev: Vec<usize> = vec![99; 8];
        for (i, &n) in rows.iter().enumerate() {
            let x = -14.2 + i as f32 * 2.52;
            let mut below = 0.0f32; // how far the row underneath stands proud
            let mut col = vec![];
            for (r, side) in prev.iter().take(n).enumerate() {
                let mut p = *self.rng.pick(&wheel);
                while p == *side || col.last() == Some(&p) {
                    p = *self.rng.pick(&wheel);
                }
                col.push(p);
                // some boxes sit back and leave a ledge for shrubs
                let back = if r > 0 && self.rng.chance(0.30) {
                    below.max(0.0) + self.rng.r(1.0, 1.5)
                } else {
                    below * 0.6 + self.rng.s(0.18)
                };
                let back = back.min(2.6);
                let doors = self.rng.chance(0.56);
                let y = r as f32 * H;
                let z = -29.4 - L20 * 0.5 - back;
                let rust = self.rng.r(0.15, 0.60);
                let jx = self.rng.s(0.03);
                let yaw = if doors { -90.0 } else { 90.0 } + self.rng.s(0.6);
                let c = self.can(x + jx, y, z, yaw, false, p, rust, (0.0, 0.0));
                let front = if doors { Side::Door } else { Side::Back };
                // the ledge belongs to the roof of the box underneath
                if back - below > 0.8 {
                    let lz = -29.4 - below - (back - below) * 0.5;
                    for k in 0..3 {
                        let px = x + (k as f32 - 1.0) * 0.8 + self.rng.s(0.2);
                        let nme = *self.rng.pick(&["bush", "bush", "loose", "fern", "jasmine", "tuft", "pygmy"]);
                        let s = self.rng.r(0.85, 1.35);
                        let pz = lz + self.rng.s(0.25);
                        self.at(nme, vec3(px, y, pz), s);
                    }
                    let nme = *self.rng.pick(&["ivy_s", "ivy_m", "ivy_n", "ivy_s"]);
                    let e = Affine3A::from_translation(vec3(x, y, -29.4 - below + 0.02));
                    self.put(nme, e);
                }
                if r + 1 == n {
                    let last = c;
                    let far = -front_sign(front);
                    let big = [
                        ("bush", 1.4),
                        ("loose", 1.3),
                        ("sapling", 1.5),
                        ("bush", 1.2),
                        ("pygmy", 1.4),
                        ("broad", 1.0),
                    ][self.rng.n(6)];
                    self.bed(
                        &last,
                        front_sign(front) * 0.66,
                        0.0,
                        1.1,
                        &[big, ("bush", 1.0), ("fern", 1.3), ("tuft", 1.1), ("carpet", 1.3)],
                    );
                    self.bed(&last, far * 0.1, 0.0, 1.1, &[("loose", 1.4), ("fern", 1.3)]);
                    if self.rng.chance(0.92) {
                        let nme = *self.rng.pick(&["ivy_s", "ivy_m", "pothos", "ivy_l"]);
                        self.hang(&last, front, 0.0, nme, 1.0);
                    }
                }
                below = back;
            }
            prev = vec![99; 8];
            for (r, p) in col.iter().enumerate() {
                prev[r] = *p;
            }
        }
        // one box closes most of the view behind the wall
        self.w.blinds.push(Obb::new(vec3(2.15, H * 1.9, -34.2), vec3(12.45, H * 1.85, 1.2), 0.0));
        // trees that took root up there
        for (name, k, x, y, z, s) in [
            ("slim", 0, -1.4, 6.0, -33.6, 0.82),
            ("slim", 1, 8.9, 5.0, -33.4, 0.80),
            ("slim", 1, 6.2, 5.0, -34.4, 0.62),
            ("sapling", 0, -9.0, 4.0, -32.4, 1.5),
            ("sapling", 1, 11.3, 5.0, -32.0, 1.7),
        ] {
            let id = self.fl.nth(name, k);
            let yaw = self.rng.f() * TAU;
            // trunk sinks between the boxes, so only the crown stands clear
            let sink = if name == "slim" { 3.2 * s } else { 0.1 };
            self.put_id(
                name,
                id,
                Affine3A::from_scale_rotation_translation(
                    Vec3::splat(s),
                    Quat::from_rotation_y(yaw),
                    vec3(x, y * H - sink, z),
                ),
            );
        }
        // climbers from the ground up
        for (x, n, s) in [
            (-12.6, "creeper_l", 1.0),
            (-3.1, "creeper", 1.0),
            (3.2, "creeper_l", 0.85),
            (9.4, "creeper_l", 0.95),
            (12.6, "creeper", 1.1),
        ] {
            self.put(
                n,
                Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::IDENTITY, vec3(x, 0.0, -29.34)),
            );
        }
        // long green falls
        for (x, r, n) in [
            (-11.7, 3, "ivy_l"),
            (-6.6, 4, "ivy_l"),
            (3.4, 4, "ivy_l"),
            (8.4, 4, "ivy_m"),
            (13.4, 4, "ivy_l"),
            (-1.6, 3, "ivy_m"),
        ] {
            self.put(n, Affine3A::from_translation(vec3(x, r as f32 * H, -29.36)));
        }
        // shore and water plants
        for (n, x, z, s) in [
            ("lotus", -5.6, -23.4, 1.25),
            ("lotus", -4.2, -24.3, 1.1),
            ("lotus", 4.3, -25.6, 1.3),
            ("lotus", 5.7, -24.8, 1.1),
            ("lotus", -9.6, -25.6, 1.2),
            ("pads", -2.6, -22.6, 1.1),
            ("pads", -1.4, -24.6, 1.25),
            ("pads", 1.6, -23.2, 1.2),
            ("pads", 3.4, -22.4, 1.0),
            ("pads", -7.4, -22.4, 1.2),
            ("pads", 7.6, -23.4, 1.2),
            ("pads", 0.8, -26.4, 1.1),
            ("pads", -11.0, -23.0, 1.1),
            ("pads", 6.4, -21.9, 0.9),
        ] {
            let yaw = self.rng.f() * TAU;
            self.turned(n, vec3(x, WATER_Y, z), s, yaw);
        }
        for (x, z) in [
            (-8.6, -21.2),
            (-10.4, -21.9),
            (8.6, -21.6),
            (10.3, -22.6),
            (2.7, -28.3),
            (-3.6, -28.4),
            (-12.4, -26.8),
            (10.8, -26.4),
        ] {
            let s = self.rng.r(0.95, 1.35);
            self.grow("papyrus", x, z, s);
        }
        for (x, z) in [(-7.0, -28.5), (-0.6, -28.6), (6.4, -28.5), (11.6, -28.0), (-14.0, -27.6)] {
            for n in ["taro", "fern", "bush"] {
                let (dx, dz, s) = (self.rng.s(0.9), self.rng.s(0.3), self.rng.r(0.9, 1.35));
                self.grow(n, x + dx, z + dz, s);
            }
        }
        for (x, z) in [(-6.4, -19.0), (-2.2, -18.9), (2.1, -19.1), (6.2, -19.4)] {
            let y = self.heights.at(x, z);
            let yaw = self.rng.f() * TAU;
            self.prop(self.k.bollard, vec3(x, y, z), yaw, 1.0, vec3(0.05, 0.05, 0.05), 0.7, 0.5);
            self.w.solids.push(Obb::new(vec3(x, y + 0.3, z), vec3(0.18, 0.3, 0.18), 0.0));
        }
    }

    /// The alley, the low garden and the trees that arch over them.
    fn gardens(&mut self) {
        // canopy
        self.tree("rain", 0, -7.3, 19.0, 1.0, 0.6, 4);
        self.tree("rain", 1, 9.0, -2.4, 1.05, 2.1, 4);
        self.tree("fig", 0, -10.6, -3.9, 1.05, 1.2, 4);
        self.tree("rain", 1, -14.6, -10.8, 1.1, 4.0, 3);
        self.tree("fig", 0, 12.4, -15.6, 1.0, 3.0, 2);
        self.tree("fig", 0, 8.4, 22.2, 0.9, 5.0, 3);
        self.tree("slim", 0, 3.3, 5.0, 0.92, 0.4, 0);
        self.tree("slim", 1, -13.2, 11.0, 1.0, 2.4, 0);
        self.tree("slim", 0, 10.0, 7.6, 1.0, 1.4, 0);
        self.climb(-7.3, 19.0, 1.35);
        self.climb(9.0, -2.4, 1.30);
        self.climb(-10.6, -3.9, 1.75);

        // tall palms
        for (x, z, k, s, lean) in [
            (2.7, 8.3, 1, 1.0, 60.0f32),
            (-2.95, 17.0, 0, 0.95, 150.0),
            (-3.6, -13.0, 1, 0.92, 200.0),
            (3.1, -16.0, 2, 0.9, 40.0),
            (9.9, -18.6, 2, 1.0, 60.0),
            (-17.4, -20.6, 0, 1.05, 120.0),
            (-18.9, 13.6, 2, 0.95, 20.0),
            (14.8, -2.2, 2, 0.95, 170.0),
            (2.6, 25.2, 0, 1.0, 80.0),
            (-12.8, -20.3, 1, 1.05, 60.0),
            (-12.3, -6.6, 1, 0.9, 30.0),
        ] {
            let id = self.fl.nth("coconut", k);
            let y = self.heights.at(x, z);
            self.put_id(
                "coconut",
                id,
                Affine3A::from_scale_rotation_translation(
                    Vec3::splat(s),
                    Quat::from_rotation_y(lean.to_radians()),
                    vec3(x, y - 0.05, z),
                ),
            );
            self.taken.push((vec2(x, z), 0.3));
            self.w.solids.push(Obb::new(vec3(x, y + 1.0, z), vec3(0.13, 1.0, 0.13), 0.0));
        }

        // alley, near to far: dark fronds in front, sunlit ones behind
        for (n, x, z, s) in [
            ("areca", -2.45, 17.4, 1.15),
            ("areca", -2.35, 12.9, 1.0),
            ("banana", -2.5, 15.2, 0.85),
            ("monstera", -2.05, 18.7, 1.2),
            ("fern", -1.75, 16.2, 1.1),
            ("taro", -2.2, 14.1, 0.95),
            ("areca", 2.30, 14.3, 1.05),
            ("pygmy", 1.95, 11.6, 1.6),
            ("monstera", 2.20, 17.6, 1.25),
            ("heliconia", 2.45, 16.2, 1.1),
            ("taro", 2.35, 18.9, 1.1),
            ("areca", 2.55, 9.4, 1.0),
            ("cordyline", 1.95, 13.0, 1.0),
            ("fern", 1.65, 15.3, 1.2),
            ("jasmine", 1.75, 10.4, 1.0),
            ("bush", 2.0, 8.2, 0.9),
            ("banana", 3.6, 6.0, 1.0),
            ("heliconia", 2.5, 5.6, 1.1),
            ("treefern", -2.6, 10.8, 0.95),
            ("fern", -2.2, 11.8, 1.2),
            ("fern", -1.9, 13.6, 1.0),
            ("areca", 3.1, 20.8, 1.1),
            ("broad", -3.0, 21.2, 1.0),
            ("fern", 1.9, 20.2, 1.2),
        ] {
            self.grow(n, x, z, s);
        }
        for (x, y, z) in [(-2.45, 1.5, 17.0), (-2.4, 1.4, 13.0), (2.4, 1.4, 14.2), (2.5, 1.3, 9.6), (2.6, 1.5, 5.6)] {
            self.blob(vec3(x, y, z), 1.15, 0.7);
        }
        // rust-red sheets across the path
        for i in 0..11 {
            let z = 19.6 - i as f32 * 1.22 + self.rng.s(0.2);
            let x = 0.1 + self.rng.s(0.28);
            let y = self.heights.at(x, z) - 0.012;
            let yaw = self.rng.s(0.16);
            let id = self.k.sheets[i % 3];
            let c = Vec3::from([[0.30, 0.070, 0.032], [0.25, 0.060, 0.030], [0.34, 0.095, 0.040]][i % 3]);
            let s = self.rng.r(0.85, 1.05);
            self.prop(id, vec3(x, y, z), yaw, s, c, 0.62, 0.22);
        }

        // low garden along the red dirt
        for (n, x, z, s) in [
            ("areca", 1.95, -6.5, 0.9),
            ("banana", 6.3, -5.2, 1.0),
            ("monstera", 1.9, -8.8, 1.2),
            ("taro", -2.7, -12.7, 1.3),
            ("taro", -3.1, -11.7, 1.0),
            ("fern", -2.3, -13.6, 1.4),
            ("fern", 1.7, -10.2, 1.4),
            ("treefern", 2.0, -12.9, 1.0),
            ("croton", -2.9, -14.6, 1.1),
            ("heliconia", 5.7, -13.2, 1.1),
            ("broad", 2.6, -14.4, 1.0),
            ("cordyline", 1.5, -14.9, 1.1),
            ("hibiscus", -2.4, -16.9, 1.0),
            ("fanpalm", -8.0, -13.0, 1.0),
            ("fanclump", -7.7, -18.7, 1.1),
            ("banana", -8.3, -10.8, 1.0),
            ("areca", 9.7, -11.2, 1.1),
            ("fern", 1.9, -16.4, 1.4),
            ("taro", 2.0, -18.1, 1.2),
            ("fern", -2.0, -8.0, 1.2),
            ("nest", -1.9, -9.4, 1.1),
            ("monstera", -2.2, -18.4, 1.2),
            ("bush", 0.9, -17.7, 0.8),
            ("loose", 5.2, -6.0, 1.0),
            ("jasmine", 1.6, -7.7, 0.9),
            ("banana", 8.6, -20.0, 1.0),
            ("treefern", -9.2, -19.4, 1.0),
        ] {
            self.grow(n, x, z, s);
        }
        for (x, y, z) in [(1.9, 1.3, -6.5), (-8.2, 1.6, -11.6), (2.1, 1.1, -13.4), (-8.4, 1.2, -18.8), (6.0, 1.6, -5.4)]
        {
            self.blob(vec3(x, y, z), 1.2, 0.6);
        }
        // working clutter: pots, tyres, crates, drums
        for (k, x, z, s, n, ps) in [
            (0, -0.9, -8.6, 1.0, "fern", 0.7),
            (2, 1.15, -11.4, 1.0, "", 0.0),
            (1, 0.75, -12.0, 1.0, "bromeliad", 1.0),
            (4, 1.3, -13.7, 1.1, "croton", 0.7),
            (0, -1.9, -15.4, 1.0, "geranium", 1.0),
            (2, -1.6, -12.0, 0.9, "spider", 1.0),
        ] {
            self.potted(k, x, z, s, n, ps);
        }
        for i in 0..5 {
            // a leaning tower of empty pots
            let y = self.heights.at(1.55, -9.4) + i as f32 * 0.17;
            let yaw = self.rng.f() * 6.0;
            let (id, _, _) = self.k.pots[2];
            let o = self.rng.s(0.025);
            self.prop(id, vec3(1.55 + o, y, -9.4 + o), yaw, 0.92, Vec3::splat(0.1), 0.2, 0.3);
        }
        for (x, z, lift) in [(-1.7, -6.7, 0.0), (-1.62, -6.76, 0.25), (6.2, -7.8, 0.0)] {
            let y = self.heights.at(x, z) + lift;
            let yaw = self.rng.f() * 6.0;
            self.prop(self.k.tyre, vec3(x, y, z), yaw, 1.0, Vec3::splat(0.02), 0.0, 0.3);
            self.taken.push((vec2(x, z), 0.45));
        }
        self.at("geranium", vec3(-1.62, self.heights.at(-1.62, -6.76) + 0.36, -6.76), 1.3);
        self.at("fern", vec3(6.2, self.heights.at(6.2, -7.8) + 0.1, -7.8), 0.9);
        for (x, z, k, yaw) in [(1.75, -11.9, 0, 0.3), (2.1, -11.6, 1, 0.9), (-1.3, -10.2, 1, 0.2)] {
            let y = self.heights.at(x, z);
            self.prop(self.k.crates[k], vec3(x, y, z), yaw, 1.0, Vec3::ONE, 0.0, 0.45);
            self.taken.push((vec2(x, z), 0.45));
        }
        for (x, z, k) in [(-3.3, -5.3, 0), (-2.75, -5.6, 2), (6.6, 5.0, 1), (7.1, 5.4, 0)] {
            let y = self.heights.at(x, z);
            let yaw = self.rng.f() * 6.0;
            let c = *self.rng.pick(&[[0.03, 0.10, 0.17], [0.30, 0.05, 0.03], [0.04, 0.14, 0.07]]);
            self.prop(self.k.drums[k], vec3(x, y, z), yaw, 1.0, Vec3::from(c), 0.55, 0.4);
            self.taken.push((vec2(x, z), 0.35));
            self.w.solids.push(Obb::new(vec3(x, y + 0.44, z), vec3(0.24, 0.44, 0.24), 0.0));
        }
        self.at("tuft", vec3(-2.75, self.heights.at(-2.75, -5.6) + 0.80, -5.6), 0.7);
    }

    fn climb(&mut self, x: f32, z: f32, s: f32) {
        let y = self.heights.at(x, z);
        for k in 0..2 {
            let id = self.fl.nth("climber", 0);
            let yaw = k as f32 * 2.6;
            self.put_id(
                "climber",
                id,
                Affine3A::from_scale_rotation_translation(
                    vec3(s, 1.0 + 0.2 * k as f32, s),
                    Quat::from_rotation_y(yaw),
                    vec3(x, y + 0.1 + 0.9 * k as f32, z),
                ),
            );
        }
    }

    /// The lived-in courtyard: pots, seats, string lights.
    fn courtyard(&mut self) {
        // along the south wall and the corner by the alley
        let pots: [(usize, f32, f32, f32, &str, f32); 28] = [
            (2, -5.0, 8.7, 1.0, "areca", 0.62),
            (0, -5.8, 8.95, 1.0, "geranium", 1.15),
            (3, -4.35, 9.1, 1.0, "spider", 1.0),
            (1, -5.35, 8.25, 1.0, "geranium", 0.9),
            (4, -6.6, 8.9, 1.0, "loose", 0.62),
            (0, -7.4, 8.95, 1.0, "croton", 0.75),
            (5, -6.95, 8.45, 1.0, "bromeliad", 0.7),
            (2, -8.4, 8.8, 1.05, "broad", 0.62),
            (3, -9.3, 8.95, 1.0, "fern", 0.8),
            (0, -10.3, 8.8, 1.0, "taro", 0.8),
            (1, -9.8, 8.3, 1.0, "geranium", 1.0),
            // under the askew box
            (4, -6.8, -3.9, 1.1, "loose", 0.62),
            (0, -6.2, -3.5, 1.0, "geranium", 1.2),
            (3, -3.5, -5.6, 1.0, "spider", 1.1),
            (1, -6.75, -3.2, 1.0, "geranium", 1.0),
            (5, -5.8, -3.2, 1.1, "bromeliad", 0.8),
            (2, -3.4, -6.4, 1.0, "pygmy", 0.8),
            // by the white doors
            (2, 2.35, 0.95, 1.0, "croton", 0.75),
            (0, 1.80, 1.15, 1.0, "geranium", 1.3),
            (1, 1.95, 0.55, 1.0, "geranium", 1.1),
            (3, 2.35, 3.95, 1.0, "cordyline", 0.7),
            (5, 1.95, 3.75, 1.0, "bromeliad", 0.7),
            (0, 1.55, 4.25, 1.0, "geranium", 1.3),
            (4, 2.2, -0.2, 1.0, "taro", 0.75),
            // beside the open box
            (0, -11.9, 6.35, 1.0, "fern", 0.85),
            (3, -11.85, 2.75, 1.0, "monstera", 0.6),
            (2, -11.8, 0.6, 1.0, "cordyline", 0.75),
            (1, -11.5, 6.9, 1.0, "geranium", 1.0),
        ];
        for (k, x, z, s, n, ps) in pots {
            self.potted(k, x, z, s, n, ps);
        }
        // foreground groups either side of the way in
        for (k, x, z, s, n, ps) in [
            (2, -4.75, 5.35, 1.0, "broad", 0.55),
            (1, -5.35, 5.65, 1.0, "geranium", 1.25),
            (0, -5.25, 4.75, 1.0, "spider", 1.05),
            (5, -4.85, 4.75, 1.1, "geranium", 0.95),
            (3, -5.75, 5.05, 1.0, "fern", 0.9),
            (5, -4.35, 4.95, 1.0, "bromeliad", 0.65),
            (4, -1.55, 2.45, 1.0, "areca", 0.55),
            (0, -2.05, 2.05, 1.0, "geranium", 1.2),
            (1, -1.35, 1.85, 1.0, "croton", 0.6),
            (5, -2.15, 2.60, 1.0, "geranium", 0.9),
            (0, -10.6, 2.6, 1.0, "cordyline", 0.85),
            (2, -10.9, 3.4, 1.0, "taro", 0.85),
            (1, -10.2, 3.1, 1.0, "geranium", 1.1),
            (3, -10.3, 1.0, 1.0, "loose", 0.5),
            (5, -9.9, 1.7, 1.0, "bromeliad", 0.7),
            (2, -2.6, -2.2, 1.0, "fanclump", 0.6),
            (0, -2.2, -1.6, 1.0, "geranium", 1.2),
            (1, -4.5, -4.5, 1.0, "fern", 0.8),
            (0, -5.2, -4.2, 1.0, "geranium", 1.1),
        ] {
            self.potted(k, x, z, s, n, ps);
        }
        // planted island round the timber post
        let (ix, iz) = (-9.2, -1.7);
        for (k, dx, dz, s) in [(1, 0.0, 0.0, 1.7), (0, 1.0, 0.7, 1.3), (1, -0.9, -0.6, 1.3)] {
            let y = self.heights.at(ix + dx, iz + dz) - 0.03;
            let yaw = self.rng.f() * 6.0;
            let m = Affine3A::from_scale_rotation_translation(
                vec3(s, s * 0.9, s),
                Quat::from_rotation_y(yaw),
                vec3(ix + dx, y, iz + dz),
            );
            self.w.place(self.k.mounds[k], &m, [0.3 + dx * 0.1, 0.1, 0.1, 0.1], [0.5, 0.0, 0.8, 0.0]);
        }
        for (n, dx, dz, s) in [
            ("banana", -0.5, -0.5, 1.05),
            ("monstera", 0.7, 0.2, 1.25),
            ("taro", 0.3, 1.0, 1.15),
            ("fern", 1.35, 0.9, 1.35),
            ("fern", -0.4, 1.35, 1.3),
            ("fanclump", -1.2, 0.5, 1.0),
            ("cordyline", 1.5, 0.1, 1.05),
            ("nest", 0.95, 1.35, 1.0),
            ("heliconia", -1.3, -0.7, 1.0),
            ("bush", 1.9, 0.6, 0.85),
            ("geranium", 1.7, 1.25, 1.4),
            ("geranium", 0.55, 1.75, 1.3),
            ("carpet", 1.1, 1.8, 1.1),
            ("carpet", 2.1, 1.2, 1.1),
            ("carpet", -0.9, 1.7, 1.2),
            ("tuft", 2.25, 0.2, 0.9),
            ("fern", 0.9, -0.9, 1.3),
        ] {
            let y = 0.22 * (1.0 - vec2(dx, dz).length() / 2.3).max(0.0);
            let p = vec3(ix + dx, self.heights.at(ix + dx, iz + dz) + y, iz + dz);
            self.at(n, p, s);
            self.taken.push((vec2(ix + dx, iz + dz), 0.35));
        }
        self.blob(vec3(ix, 1.2, iz), 1.7, 0.6);
        // planted corners
        for (n, x, z, s) in [
            ("banana", -11.6, 9.0, 0.95),
            ("fanpalm", -8.4, -3.9, 0.85),
            ("areca", -12.0, -3.0, 1.0),
            ("monstera", -10.3, -4.0, 1.1),
            ("fern", -9.4, -3.9, 1.2),
            ("fern", -11.6, -3.9, 1.3),
            ("taro", -11.2, -1.7, 1.1),
            ("cordyline", -7.9, -4.2, 0.9),
            ("monstera", -12.1, -4.4, 1.2),
            ("nest", -7.4, -4.1, 1.0),
            ("heliconia", -3.2, -4.8, 0.9),
            ("broad", -11.9, 7.9, 0.9),
            ("fern", -5.0, -5.6, 1.0),
            ("treefern", 3.3, -1.3, 1.0),
            ("banana", 4.6, -0.9, 1.05),
            ("monstera", 2.6, -2.3, 1.1),
            ("jasmine", -3.0, 8.6, 0.8),
            ("fern", -2.6, 9.4, 1.0),
        ] {
            self.grow(n, x, z, s);
        }
        for (x, y, z) in [(-11.7, 1.6, 8.8), (-8.8, 1.3, -4.8), (-11.9, 1.4, -3.2), (4.0, 1.5, -1.2)] {
            self.blob(vec3(x, y, z), 1.1, 0.65);
        }
        let g = |s: &Self, x: f32, z: f32| vec3(x, s.heights.at(x, z).max(WATER_Y - 0.02), z);
        // seat, cable-drum table, can
        let p = g(self, -9.0, 0.4);
        self.prop(self.k.bench, p, 1.25, 1.0, Vec3::ONE, 0.0, 0.35);
        self.w.solids.push(Obb::new(p + Vec3::Y * 0.22, vec3(0.78, 0.22, 0.24), 1.25));
        self.taken.push((vec2(p.x, p.z), 0.9));
        let p = g(self, -7.6, 1.4);
        self.prop(self.k.spool, p, 0.4, 1.0, Vec3::ONE, 0.0, 0.3);
        self.w.solids.push(Obb::new(p + Vec3::Y * 0.34, vec3(0.44, 0.34, 0.44), 0.4));
        self.taken.push((vec2(p.x, p.z), 0.6));
        self.potted_at(5, p + vec3(0.12, 0.68, 0.10), 1.0, "geranium", 0.75);
        self.potted_at(5, p + vec3(-0.22, 0.68, -0.14), 0.85, "bromeliad", 0.55);
        let p = g(self, -4.9, 6.35);
        self.prop(self.k.can, p, 2.5, 1.35, Vec3::ONE, 0.3, 0.2);
        self.taken.push((vec2(p.x, p.z), 0.3));
        // pallets stacked as a low deck, crates
        for i in 0..3 {
            let p = g(self, -3.4, -3.6) + Vec3::Y * (0.135 * i as f32);
            let yaw = 0.25 + self.rng.s(0.10);
            self.prop(self.k.pallet, p, yaw, 1.0, Vec3::ONE, 0.0, 0.42);
        }
        let p = g(self, -3.4, -3.6);
        self.w.solids.push(Obb::new(p + Vec3::Y * 0.2, vec3(0.6, 0.2, 0.5), 0.25));
        self.taken.push((vec2(p.x, p.z), 0.85));
        self.potted_at(0, p + vec3(0.1, 0.405, 0.1), 0.9, "fern", 0.75);
        self.potted_at(1, p + vec3(-0.35, 0.405, -0.2), 1.0, "spider", 0.8);
        for (x, z, k, yaw) in [(-10.9, 8.2, 0, 0.4), (-2.9, 7.6, 1, 0.15), (-11.6, 3.55, 0, 1.3)] {
            let p = g(self, x, z);
            self.prop(self.k.crates[k], p, yaw, 1.0, Vec3::ONE, 0.0, 0.35);
            self.taken.push((vec2(x, z), 0.45));
        }
        let p = g(self, -2.9, 7.6);
        self.potted_at(1, p + vec3(0.0, 0.55, 0.0), 1.0, "geranium", 1.0);
        let m = Affine3A::from_translation(g(self, -10.9, -3.95)) * Affine3A::from_rotation_x(-0.20);
        let sd = self.rng.f();
        self.w.place(self.k.ladder, &m, [sd, 0.2, 0.1, 0.05], [0.7, 0.0, 0.3, 0.0]);
        // inside the open box: a private jungle reaching for the door
        for (n, x, z, s, yaw) in [
            ("monstera", -13.75, 5.42, 1.0, 0.4),
            ("fern", -13.35, 5.15, 0.95, 1.0),
            ("taro", -14.7, 5.45, 0.8, 2.0),
            ("tuft", -13.1, 4.75, 0.7, 0.0),
            ("fern", -13.6, 3.80, 1.15, 2.4),
            ("areca", -13.75, 3.62, 0.50, 3.6),
            ("nest", -13.2, 3.95, 0.8, 5.0),
            ("cordyline", -15.1, 3.72, 0.8, 1.2),
            ("weeds", -14.0, 4.5, 0.8, 0.3),
            ("turf", -13.4, 4.4, 0.8, 4.0),
            ("carpet", -14.6, 4.1, 0.7, 1.0),
            ("fern", -17.9, 5.1, 1.2, 0.0),
            ("monstera", -18.3, 4.0, 1.1, 2.0),
        ] {
            self.turned(n, vec3(x, 0.15, z), s, yaw);
        }
        for (x, z, s) in [(-15.6, 4.6, 1.0), (-14.4, 4.9, 0.9), (-13.3, 4.2, 0.8)] {
            self.at("litter", vec3(x, 0.155, z), s);
        }
        // green lace across the top of the opening
        for (z, n, s) in [(3.95, "pothos", 0.62), (5.05, "ivy_n", 0.62)] {
            self.put(
                n,
                Affine3A::from_scale_rotation_translation(
                    Vec3::splat(s),
                    Quat::from_rotation_y(FRAC_PI_2),
                    vec3(-12.98, 2.50, z),
                ),
            );
        }

        // string lights: posts and lines criss-cross the court
        let mut h = crate::mesh::HMesh::default();
        let mut bulbs = vec![];
        let top = 2.0 * H;
        for (a, b, sag, sp) in [
            (vec3(-12.55, top - 0.1, 5.3), vec3(2.65, top - 0.05, 1.6), 0.95, 1.55),
            (vec3(-12.35, top - 0.1, 1.2), vec3(-2.9, top - 0.05, 12.6), 0.80, 1.65),
            (vec3(-4.2, top - 0.05, -5.6), vec3(2.65, top - 0.1, 3.3), 0.65, 1.50),
            (vec3(-11.9, top - 0.05, -0.2), vec3(-3.95, top + 0.02, -5.4), 0.60, 1.55),
        ] {
            bulbs.extend(festoon(&mut h, a, b, sag, sp));
        }
        // slack cables between the stacks
        for (a, b, sag, r) in [
            (vec3(-3.2, top + 0.02, 12.0), vec3(3.05, top + 0.05, 8.2), 0.45, 0.012),
            (vec3(-3.3, top - 0.1, 17.3), vec3(3.05, top + 0.05, 14.9), 0.35, 0.010),
            (vec3(-3.6, top + 0.02, -7.2), vec3(2.9, top - 0.02, 2.0), 0.70, 0.011),
            (vec3(-5.6, H, -13.6), vec3(6.3, 2.0 * H, -11.0), 0.75, 0.011),
        ] {
            cable(&mut h, a, b, sag, r, hm::CABLE);
        }
        // salvaged timber frame over the north corner
        let wd = |v: u8| [hm::WOOD, 0, v, 0];
        h.beam(vec3(-9.35, 0.0, -1.5), vec3(-9.35, 6.1, -1.5), 0.20, 0.20, wd(60));
        h.beam(vec3(-3.05, 0.0, -5.95), vec3(-3.05, 5.9, -5.95), 0.18, 0.18, wd(90));
        h.beam(vec3(-13.2, 5.75, -1.42), vec3(-2.4, 5.55, -2.6), 0.16, 0.24, wd(40));
        h.beam(vec3(-9.55, 5.95, -6.8), vec3(-9.2, 5.95, 2.4), 0.16, 0.22, wd(120));
        self.w.solids.push(Obb::new(vec3(-9.35, 1.0, -1.5), vec3(0.11, 1.0, 0.11), 0.0));
        let id = self.w.bank.hard(vec![h]);
        self.w.place(id, &Affine3A::IDENTITY, [0.31, 0.3, 0.2, 0.1], [0.3, 0.0, 0.25, 0.0]);
        for b in bulbs {
            self.w.lamps.push(b.extend(6.5));
        }
        // greenery that found the timbers
        for (p, yaw, n, s) in [
            (vec3(-6.6, 5.72, -2.15), 0.11, "ivy_s", 0.75),
            (vec3(-10.9, 5.80, -1.65), 0.11, "ivy_n", 0.80),
            (vec3(-9.3, 6.06, 0.8), FRAC_PI_2, "pothos", 0.7),
            (vec3(-9.35, 6.05, -4.6), FRAC_PI_2, "ivy_s", 0.8),
            (vec3(-4.4, 5.68, -2.40), 0.11, "ivy_n", 0.85),
            (vec3(-8.3, 5.76, -1.95), 0.11, "pothos", 0.9),
            (vec3(-9.28, 6.06, -2.0), FRAC_PI_2, "pinkvine", 0.62),
            (vec3(-9.2, 6.06, 2.0), FRAC_PI_2, "ivy_n", 0.55),
            (vec3(-5.6, 5.70, -2.30), 0.11, "pinkvine", 0.60),
            (vec3(-12.2, 5.82, -1.50), 0.11, "ivy_s", 0.8),
        ] {
            self.put(n, Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(yaw), p));
        }
        for (p, s) in [(vec3(-9.35, 0.0, -1.5), 0.45), (vec3(-3.05, 0.0, -5.95), 0.45)] {
            let id = self.fl.nth("climber", 1);
            self.put_id("climber", id, Affine3A::from_scale_rotation_translation(vec3(s, 1.0, s), Quat::IDENTITY, p));
        }
    }

    /// Everything nobody planted: ferns at the walls, weeds in the cracks.
    fn fill(&mut self) {
        let mut rng = Rng::new(77);
        for k in 0..7200u32 {
            let u = (0.5 + k as f32 * 0.754_877_7).fract();
            let v = (0.5 + k as f32 * 0.569_840_3).fract();
            let (x, z) = (-27.0 + 53.0 * u, -29.2 + 57.0 * v);
            let d = self.wall_dist(x, z);
            if d < 0.12 {
                continue;
            }
            let pd = path_dist(x, z);
            let y = self.heights.at(x, z);
            let wet = WATER_Y - y;
            let lush = fbm2(x * 0.23, z * 0.23, 0, 3, 31) + 0.5; // 0..1-ish
            let court = (-12.4..-1.0).contains(&x) && (-5.2..8.2).contains(&z);
            let near = pd < 14.0 || pool_dist(x, z) < 3.0;
            if wet > 0.10 {
                continue;
            }
            if wet > 0.0 {
                if !court && rng.chance(0.28) {
                    let n = *rng.pick(&["reeds", "tuft", "taro", "tuft"]);
                    self.scatter(n, x, z, rng.r(0.7, 1.1), 0.25);
                }
                continue;
            }
            let pick: &[(&str, f32, f32, f32)] = if pd < 0.75 {
                // trodden: only low things
                if !rng.chance(0.30) {
                    continue;
                }
                &[("turf", 0.45, 0.9, 0.05), ("litter", 0.30, 0.9, 0.0), ("carpet", 0.25, 0.7, 0.1)]
            } else if court {
                if d > 0.8 && !rng.chance(0.20 + 0.25 * lush) {
                    continue;
                }
                &[
                    ("turf", 0.34, 0.9, 0.08),
                    ("litter", 0.30, 1.0, 0.0),
                    ("weeds", 0.16, 0.8, 0.15),
                    ("carpet", 0.14, 0.7, 0.2),
                    ("fern", 0.06, 0.7, 0.3),
                ]
            } else if d < 0.75 {
                &[
                    ("fern", 0.21, 1.1, 0.26),
                    ("tuft", 0.13, 1.0, 0.18),
                    ("weeds", 0.12, 1.1, 0.12),
                    ("carpet", 0.14, 1.0, 0.1),
                    ("monstera", 0.05, 1.0, 0.45),
                    ("taro", 0.05, 1.0, 0.45),
                    ("bush", 0.06, 0.9, 0.4),
                    ("loose", 0.05, 0.9, 0.4),
                    ("heliconia", 0.03, 0.9, 0.4),
                    ("cordyline", 0.03, 0.9, 0.35),
                    ("croton", 0.03, 0.9, 0.35),
                    ("litter", 0.07, 1.0, 0.0),
                    ("nest", 0.03, 1.0, 0.3),
                ]
            } else if d < 2.4 {
                &[
                    ("turf", 0.24, 1.2, 0.08),
                    ("carpet", 0.23, 1.1, 0.12),
                    ("weeds", 0.13, 1.1, 0.14),
                    ("tuft", 0.13, 1.0, 0.2),
                    ("litter", 0.10, 1.1, 0.0),
                    ("fern", 0.10, 1.1, 0.3),
                    ("bush", 0.02, 0.8, 0.45),
                    ("jasmine", 0.02, 0.8, 0.45),
                    ("areca", 0.012, 0.9, 0.8),
                    ("loose", 0.018, 0.9, 0.5),
                ]
            } else {
                if !rng.chance(0.35 + 0.65 * lush) {
                    continue;
                }
                &[
                    ("turf", 0.30, 1.3, 0.1),
                    ("tuft", 0.17, 1.1, 0.2),
                    ("carpet", 0.20, 1.2, 0.12),
                    ("fern", 0.12, 1.2, 0.3),
                    ("weeds", 0.10, 1.2, 0.14),
                    ("bush", 0.04, 1.1, 0.5),
                    ("areca", 0.02, 1.0, 0.9),
                    ("loose", 0.03, 1.1, 0.5),
                    ("litter", 0.05, 1.2, 0.0),
                ]
            };
            if !near && !rng.chance(0.45) {
                continue;
            }
            let mut t = rng.f() * pick.iter().map(|p| p.1).sum::<f32>();
            for &(n, w, s, r) in pick {
                t -= w;
                if t <= 0.0 {
                    let s = s * rng.r(0.75, 1.25);
                    if r > 0.35 && pd < 1.9 {
                        break; // keep sight lines along the path open
                    }
                    self.scatter(n, x, z, s, r);
                    break;
                }
            }
        }
    }
    fn scatter(&mut self, n: &str, x: f32, z: f32, s: f32, r: f32) {
        if r > 0.15 && !self.free(x, z, r) {
            return;
        }
        if r > 0.15 {
            self.taken.push((vec2(x, z), r * 0.7));
        }
        let y = self.heights.at(x, z);
        // lean a little with the slope
        let e = 0.25;
        let up = vec3(
            self.heights.at(x - e, z) - self.heights.at(x + e, z),
            2.0 * e,
            self.heights.at(x, z - e) - self.heights.at(x, z + e),
        )
        .normalize();
        let yaw = self.rng.f() * TAU;
        let q = Quat::from_rotation_arc(Vec3::Y, up.lerp(Vec3::Y, 0.4).normalize()) * Quat::from_rotation_y(yaw);
        let lift = if n == "litter" { 0.004 } else { -0.012 };
        self.put(n, Affine3A::from_scale_rotation_translation(Vec3::splat(s), q, vec3(x, y + lift, z)));
    }

    /// Jungle and city beyond the fence.
    fn surroundings(&mut self) {
        let mut rng = Rng::new(9);
        // a belt of real trees close by
        for (x, z, k) in [
            (-20.0, 4.6, 0),
            (-19.6, -8.6, 1),
            (19.6, 8.6, 0),
            (20.8, -3.8, 1),
            (-17.2, 25.4, 1),
            (0.8, 33.4, 0),
            (17.6, 27.4, 1),
            (-28.4, 18.0, 0),
            (22.0, -18.4, 0),
        ] {
            let id = self.fl.nth(if k == 0 { "rain" } else { "fig" }, 0);
            let (s, yaw) = (rng.r(0.95, 1.25), rng.f() * TAU);
            let y = self.heights.at(x, z);
            self.put_id(
                "rain",
                id,
                Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(yaw), vec3(x, y, z)),
            );
            self.blob(vec3(x, 7.5, z), 4.6, 0.25);
        }
        for _ in 0..16 {
            let a = rng.f() * TAU;
            let r = rng.r(27.0, 36.0);
            let (x, z) = (a.sin() * r, -a.cos() * r);
            if sea(x, z) > 0.1 || self.wall_dist(x, z) < 1.0 || z < -27.0 {
                continue;
            }
            let s = rng.r(0.8, 1.15);
            self.grow("coconut", x, z, s);
        }
        // scrub on the open ground down to the shore
        for i in 0..190 {
            let a = i as f32 * crate::grow::GOLDEN;
            let r = 33.0 + 25.0 * (i as f32 / 190.0).sqrt();
            let (x, z) = (a.sin() * r + rng.s(2.0), -a.cos() * r + rng.s(2.0));
            if sea(x, z) > 0.12 || self.wall_dist(x, z) < 1.2 || x * -0.644 - z * 0.765 < 4.0 {
                continue;
            }
            let (name, s) = *rng.pick(&[
                ("broad", 1.5),
                ("loose", 1.9),
                ("bush", 1.8),
                ("tuft", 1.6),
                ("tuft", 1.9),
                ("pygmy", 1.2),
                ("areca", 1.0),
                ("taro", 1.5),
            ]);
            let y = self.heights.at(x, z).min(0.3);
            self.at(name, vec3(x, y - 0.03, z), s * rng.r(0.8, 1.25));
        }
        // the far tree line
        let mut n = 0;
        for i in 0..900 {
            if n >= 210 {
                break;
            }
            let a = i as f32 * crate::grow::GOLDEN;
            let r = 40.0 + 150.0 * (i as f32 / 900.0).powf(0.8);
            let (x, z) = (a.sin() * r + rng.s(4.0), -a.cos() * r + rng.s(4.0));
            if sea(x * 1.08, z * 1.08) > 0.02 {
                continue;
            }
            n += 1;
            if n % 6 == 0 && r < 105.0 {
                // palms stand clear of the canopy
                let id = self.fl.nth("coconut", 2);
                let m = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(rng.r(1.35, 1.85)),
                    Quat::from_rotation_y(rng.f() * TAU),
                    vec3(x, 0.2, z),
                );
                self.put_id("coconut", id, m);
                continue;
            }
            if r < 54.0 {
                // close enough to tell the branches
                let id = self.fl.pick(if rng.chance(0.65) { "rain" } else { "fig" }, &mut rng);
                let m = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(rng.r(0.95, 1.35)),
                    Quat::from_rotation_y(rng.f() * TAU),
                    vec3(x, 0.1, z),
                );
                self.put_id("rain", id, m);
                continue;
            }
            let s = rng.r(0.85, 1.35) * lerp(1.0, 1.35, (r - 40.0) / 150.0);
            let o = self.at("fartree", vec3(x, 0.2, z), s);
            self.w.objs[o].cast = false; // beyond the shadow maps' useful reach
        }
        let m = Affine3A::from_translation(vec3(-27.0, 0.2, -45.0)) * Affine3A::from_rotation_y(0.32);
        let crane = self.w.bank.hard(vec![gantry(21.0, 17.5)]);
        self.w.place(crane, &m, [0.4, 0.42, 0.22, 0.03], [0.5, 0.0, 0.1, 0.0]);
        let far = self.w.bank.hard(vec![skyline(11)]);
        let o = self.w.place(far, &Affine3A::from_translation(vec3(0.0, -2.0, 0.0)), [0.0; 4], [0.0; 4]);
        self.w.objs[o].cast = false;
        self.shore();
    }

    /// Undergrowth in drifts between that scrub, seen from the harbour's height.
    fn shore(&mut self) {
        let mut rng = Rng::new(10);
        for i in 0..4000 {
            let a = i as f32 * crate::grow::GOLDEN;
            let r = 27.0 + 32.0 * (i as f32 / 4000.0).sqrt();
            let (x, z) = (a.sin() * r + rng.s(0.8), -a.cos() * r + rng.s(0.8));
            let lush = fbm2(x * 0.15, z * 0.15, 0, 3, 31) + 0.5;
            if sea(x, z) > 0.08
                || self.wall_dist(x, z) < 0.9
                || x * -0.644 - z * 0.765 < 8.0
                || !rng.chance(1.8 * lush - 0.35)
            {
                continue;
            }
            let (name, s) = *rng.pick(&[
                ("tuft", 1.7),
                ("tuft", 1.3),
                ("reeds", 1.0),
                ("fern", 1.5),
                ("fern", 1.2),
                ("weeds", 2.0),
                ("bush", 1.2),
                ("loose", 1.3),
                ("taro", 1.2),
            ]);
            let y = self.heights.at(x, z).min(0.3);
            self.at(name, vec3(x, y - 0.03, z), s * rng.r(0.7, 1.3));
        }
    }

    // ------------------------------------------------------------ ground

    fn raw_height(&self, x: f32, z: f32, d: f32) -> f32 {
        let n = fbm2(x * 0.21, z * 0.21, 0, 4, 5);
        let mut h = 0.022 + 0.030 * n;
        // soil banks up against the walls
        let bank = 0.5 + fbm2(x * 0.8, z * 0.8, 0, 2, 12);
        h += 0.085 * (-(d.max(0.0)) / 0.45).exp() * bank.clamp(0.0, 1.2);
        for [px, pz, r, dep] in PUDDLES {
            let q = vec2(x - px, z - pz).length() / r;
            if q > 2.1 {
                continue; // too far for even the raggedest edge
            }
            let q = q + fbm2(x * 0.9 + px, z * 0.9, 0, 3, 8) * 0.95 * smoothstep(0.0, 0.8, q);
            h -= dep * (1.0 - smoothstep(0.15, 1.05, q));
        }
        let p = pool_dist(x, z);
        h = lerp(h, -0.36, 1.0 - smoothstep(-2.6, 0.25, p));
        // rough open ground toward the fence
        let r = (x * x + (z + 5.0) * (z + 5.0)).sqrt();
        h += smoothstep(24.0, 34.0, r) * (0.18 + 0.20 * n);
        h
    }

    fn ground(&mut self) {
        // for every 2 m square the walls that can be the nearest to some place in it
        let (tx, tz) = (YARD[2] as usize / 2, YARD[3] as usize / 2);
        let square = |k: usize| {
            let (x, z) = (YARD[0] + 1.0 + (k % tx * 2) as f32, YARD[1] + 1.0 + (k / tx * 2) as f32);
            let reach = nearest(&self.rooms, x, z) + 2.84; // twice as far as its corners
            self.rooms.iter().filter(|b| b.beside(x, z) < reach).cloned().collect()
        };
        let walls: Vec<Vec<Obb>> = (0..tx * tz).map(square).collect();
        let wall_dist = |x: f32, z: f32| {
            let (i, j) = ((x - YARD[0]) as usize / 2, (z - YARD[1]) as usize / 2);
            nearest(&walls[j.min(tz - 1) * tx + i.min(tx - 1)], x, z)
        };
        let (nx, nz) = (171usize, 196usize);
        let mut hs = Heights { h: Vec::with_capacity(nx * nz), nx, nz };
        for j in 0..nz {
            for i in 0..nx {
                let x = YARD[0] + YARD[2] * i as f32 / (nx - 1) as f32;
                let z = YARD[1] + YARD[3] * j as f32 / (nz - 1) as f32;
                let d = wall_dist(x, z);
                hs.h.push(self.raw_height(x, z, d));
            }
        }
        let mut g = std::mem::take(&mut self.w.ground);
        for j in 0..nz {
            for i in 0..nx {
                let x = YARD[0] + YARD[2] * i as f32 / (nx - 1) as f32;
                let z = YARD[1] + YARD[3] * j as f32 / (nz - 1) as f32;
                let e = 0.4;
                let n = vec3(hs.at(x - e, z) - hs.at(x + e, z), 2.0 * e, hs.at(x, z - e) - hs.at(x, z + e)).normalize();
                g.v.push(GVert::new(vec3(x, hs.h[j * nx + i], z), n));
            }
        }
        for j in 0..nz as u32 - 1 {
            for i in 0..nx as u32 - 1 {
                let a = j * nx as u32 + i;
                let w = nx as u32;
                g.i.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]);
            }
        }
        // rings out to the horizon
        let (cx, cz) = (YARD[0] + YARD[2] * 0.5, YARD[1] + YARD[3] * 0.5);
        let rings = [1.0f32, 1.12, 1.35, 1.8, 2.8, 5.0, 11.0, 30.0, 110.0];
        let seg = 96usize;
        let base = g.v.len() as u32;
        for (k, r) in rings.iter().enumerate() {
            for s in 0..=seg {
                // walk the yard's rectangle so the first ring matches its edge
                let t = s as f32 / seg as f32 * 4.0;
                let (q, f) = (t.floor(), t.fract() * 2.0 - 1.0);
                let (u, v) = match q as usize % 4 {
                    0 => (f, -1.0),
                    1 => (1.0, f),
                    2 => (-f, 1.0),
                    _ => (-1.0, -f),
                };
                let round = smoothstep(1.0, 3.0, *r);
                let l = (u * u + v * v).sqrt();
                let (u, v) = (lerp(u, u / l * 1.2, round), lerp(v, v / l * 1.2, round));
                let (x, z) = (cx + u * YARD[2] * 0.5 * r, cz + v * YARD[3] * 0.5 * r);
                let h = if k == 0 {
                    hs.at(x, z)
                } else {
                    lerp(0.35 + 0.2 * fbm2(x * 0.05, z * 0.05, 0, 2, 3), -1.4, sea(x, z))
                };
                g.v.push(GVert::new(vec3(x, h, z), Vec3::Y));
            }
        }
        let w = seg as u32 + 1;
        for k in 0..rings.len() as u32 - 1 {
            for s in 0..seg as u32 {
                let a = base + k * w + s;
                g.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }

        // surface map: moss, dirt, contact shade
        let (mw, mh) = (384u32, 440u32);
        let mut map = Vec::with_capacity((mw * mh * 4) as usize);
        for j in 0..mh {
            for i in 0..mw {
                let x = YARD[0] + YARD[2] * (i as f32 + 0.5) / mw as f32;
                let z = YARD[1] + YARD[3] * (j as f32 + 0.5) / mh as f32;
                let d = wall_dist(x, z);
                let pd = path_dist(x, z);
                let near = (-d.max(0.0) / 0.9).exp();
                let court = smoothstep(-13.0, -11.5, x)
                    * (1.0 - smoothstep(-1.4, 0.4, x))
                    * smoothstep(-6.4, -4.8, z)
                    * (1.0 - smoothstep(8.0, 9.4, z));
                let alley = smoothstep(4.5, 7.0, z) * (1.0 - smoothstep(3.2, 4.6, x.abs()));
                let garden = (1.0 - smoothstep(-6.5, -4.6, z))
                    * smoothstep(-20.5, -18.5, z)
                    * (1.0 - smoothstep(11.0, 14.0, x.abs()));
                let r = (x * x + (z + 5.0) * (z + 5.0)).sqrt();
                let wild = smoothstep(11.0, 19.0, r);
                let p = pool_dist(x, z);
                let shore = (1.0 - smoothstep(0.0, 1.8, p.abs())) * 0.45;
                let moss =
                    0.10 + 0.40 * near + 0.42 * alley * smoothstep(0.35, 1.2, pd) + 0.18 * alley + 0.42 * wild + shore
                        - 0.10 * court;
                let dirt = 0.12 + 0.20 * near + 0.62 * garden + 0.24 * alley + 0.12 * wild - 0.10 * court;
                let ao = 0.42 + 0.58 * smoothstep(-0.02, 0.75, d);
                let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
                // depth of standing water, -8 to +8 cm, finer than the mesh
                let rough = WATER_Y - hs.at(x, z);
                let deep = if rough.abs() < 0.12 { WATER_Y - self.raw_height(x, z, d) } else { rough };
                map.extend([q((deep + 0.08) / 0.16), q(moss), q(dirt), q(ao)]);
            }
        }
        g.map = map;
        g.map_size = (mw, mh);
        self.w.ground = g;
        self.heights = hs;
    }
}

fn front_sign(s: Side) -> f32 {
    if s == Side::Door { 1.0 } else { -1.0 }
}

pub fn views() -> Vec<Viewpoint> {
    let v = |name, pos: [f32; 3], hour: f32, yaw: f32, pitch: f32, fov: f32| Viewpoint {
        name,
        pos: pos.into(),
        hour,
        yaw: yaw.to_radians(),
        pitch: pitch.to_radians(),
        fov: fov.to_radians(),
    };
    vec![
        v("Alley", [0.35, 1.62, 21.6], 8.4, -2.0, 4.0, 62.0),
        v("Courtyard", [-5.0, 1.5, 4.5], 9.5, -36.0, 8.0, 62.0),
        v("Garden", [0.4, 6.5, -3.4], 9.7, 1.0, -21.0, 58.0),
        v("The wall", [-0.75, 1.9, -15.7], 16.4, -5.0, 14.0, 66.0),
        v("Inside a box", [-15.75, 1.45, 4.62], 9.2, 92.0, 2.0, 64.0),
        v("Flower corner", [-2.2, 1.5, 3.2], 15.4, 82.0, 10.0, 60.0),
        v("Rooftop", [4.2, 14.2, -28.4], 17.0, 201.0, -20.0, 62.0),
        v("Harbour", [-19.0, 15.0, 2.0], 18.1, -40.0, -7.0, 60.0),
    ]
}

/// Drop to whatever is underfoot: ground or the top of a box.
pub fn floor_at(solids: &[Obb], h: &Heights, p: Vec3, step: f32) -> f32 {
    let mut y = h.at(p.x, p.z).max(WATER_Y - 0.25);
    for b in solids {
        let l = b.local(vec3(p.x, b.c.y, p.z)).abs();
        let top = b.c.y + b.h.y;
        if l.x < b.h.x + 0.05 && l.z < b.h.z + 0.05 && top <= p.y + step {
            y = y.max(top);
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_boxes_hide_no_open_space() {
        let w = Builder::new(true).finish().world;
        let long = vec3(L40, H, W).element_product();
        let big = |l: &[Obb]| l.iter().filter(|b| b.h.element_product() * 8.0 > long * 1.5).count();
        assert!(big(&w.stacks) > big(&w.blinds) + 10);
        assert!(w.stacks.len() < w.blinds.len() * 2, "{}", w.stacks.len());
        for b in &w.stacks {
            for i in 0..11 * 11 * 11 {
                let p = b.world((vec3((i % 11) as f32, (i / 11 % 11) as f32, (i / 121) as f32) / 5.0 - 1.0) * b.h);
                assert!(w.blinds.iter().any(|s| s.holds(p, 0.09)), "{p} lies in no box");
            }
        }
    }

    #[test]
    fn puddles_hold_water_and_the_map_agrees_with_the_mesh() {
        let w = Builder::new(true).finish();
        let mut bad = 0;
        for [x, z, _, _] in PUDDLES {
            let g = &w.world.ground;
            let (mw, mh) = g.map_size;
            let i = ((x - YARD[0]) / YARD[2] * mw as f32) as usize;
            let j = ((z - YARD[1]) / YARD[3] * mh as f32) as usize;
            let r = g.map[(j * mw as usize + i) * 4] as f32 / 255.0 * 0.16 - 0.08;
            let deep = WATER_Y - w.heights.at(x, z);
            println!("puddle {x} {z}: mesh {deep:.3} map {r:.3}");
            bad += ((r - deep.clamp(-0.08, 0.08)).abs() > 0.035 || deep < 0.004) as u32;
        }
        assert_eq!(bad, 0, "dry puddles, or a map that disagrees with the mesh");
    }
}
