//! The plan of the maze, block by block. Every block has a landmark, a hall one remembers. Streets lead to it from the gates in the
//! block's four sides, canals run through whole rows of blocks, and rooms fill what is left. Rooms are joined one to the next into
//! long chains, so that whoever leaves a street goes deeper and deeper, and a few loops bring one back.

use crate::chance::Chance;
use crate::tiles::{BLOCK, CELL};

/// Cells along the side of a block.
pub const N: i32 = BLOCK / CELL;

/// The smallest landmark, in cells.
const SMALLEST: i32 = 20;

/// Where two rooms touch: which ones, across which axis, and the cells behind the wall.
type Wall = ([usize; 2], usize, Vec<[i32; 2]>);

/// What a room is. `rooms/` builds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    // landmarks
    Columns,
    Basin,
    Rotunda,
    Terraces,
    Slides,
    Cistern,
    Squares,
    Court,
    Arcades,
    // on the way
    Street,
    Canal,
    // the others, the smallest first
    Nook,
    Well,
    Showers,
    Stairs,
    Alcoves,
    Shallow,
    Benches,
    Plunge,
    Ring,
    Steps,
    Baths,
    Bridge,
    Islands,
    Pillars,
    DarkPool,
    Sunroom,
    /// Where slides end, and where they begin.
    Landing,
    Chute,
}
pub const LANDMARKS: [Kind; 9] = [
    Kind::Columns,
    Kind::Basin,
    Kind::Rotunda,
    Kind::Terraces,
    Kind::Slides,
    Kind::Cistern,
    Kind::Squares,
    Kind::Court,
    Kind::Arcades,
];

/// The light in a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mood {
    /// The sky is open above, and the sun gets in.
    Sun,
    Day,
    Dull,
    /// Electric light, all of it working.
    Bright,
    /// One old lamp here and there.
    Dim,
    /// Only the water glows.
    Glow,
    /// What comes in from next door.
    Dark,
}

/// The form of a room that is there to pass through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Plain,
    /// Arches all along it.
    Ribs,
    /// A round ceiling.
    Vault,
    /// All round, with water on the ground.
    Tunnel,
    /// With a narrow channel in the middle.
    Rill,
}

/// How high the walls under a vault are: nobody who comes in through one of them may hit their head.
pub const VAULT: i32 = 16;

#[derive(Clone, Debug)]
pub struct Room {
    /// In cells of the whole maze: from x and z up to x and z.
    pub cells: [i32; 4],
    pub kind: Kind,
    pub mood: Mood,
    /// Its floor lies under some water, from wall to wall.
    pub wet: bool,
    pub style: Style,
    /// How high its ceiling is, in tiles.
    pub tall: i32,
    /// What it is covered with (`finish::paint`).
    pub paint: u8,
    /// The room one comes from on the way from the street, and how many rooms there are up to there.
    pub from: usize,
    pub deep: i32,
    /// How many doors it has.
    pub doors: i32,
    /// For whatever else chance decides about it.
    pub seed: i32,
    /// Streets: which one it is a part of.
    pub street: i32,
}
impl Room {
    pub fn size(&self) -> [i32; 2] {
        let [x0, z0, x1, z1] = self.cells;
        [x1 - x0, z1 - z0]
    }
    pub fn area(&self) -> i32 {
        let [w, d] = self.size();
        w * d
    }
    /// What it has inside of its walls, in tiles.
    pub fn inside(&self) -> [i32; 4] {
        let [x0, z0, x1, z1] = self.cells.map(|n| n * CELL);
        [x0 + 2, z0 + 2, x1 - 2, z1 - 2]
    }
    /// How high an opening may be that one passes along x (0) or along z (1).
    pub fn roof(&self, way: usize) -> i32 {
        let [w, d] = self.size();
        let end = (way == 0) == (w > d);
        match (self.style, self.kind) {
            (Style::Vault, Kind::Street) => [VAULT, VAULT + 4][usize::from(end)],
            (Style::Vault, _) => [VAULT, VAULT + 11][usize::from(end)],
            (Style::Tunnel, _) => 16,
            (Style::Ribs, _) if end => self.tall - 2,
            _ => self.tall,
        }
    }
    fn holds(&self, [x, z]: [i32; 2]) -> bool {
        let [x0, z0, x1, z1] = self.cells;
        (x0..x1).contains(&x) && (z0..z1).contains(&z)
    }
}

/// How two rooms are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// Nothing is left of the wall: a street goes on.
    Open,
    Door,
    Arch,
    /// Wide, with columns in it.
    Wide,
    /// A round hole.
    Moon,
    /// Narrow and high.
    Slot,
    /// A canal passes.
    Water,
    /// One can look through, but not walk.
    Window,
    Porthole,
}
impl Form {
    pub fn lets_through(self) -> bool {
        !matches!(self, Form::Window | Form::Porthole)
    }
}

/// An opening in a wall between two cells.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    /// The rooms on either side, the one at the lower x or z first. None for one in another block.
    pub rooms: [Option<usize>; 2],
    /// The cell behind the wall, on the side of the higher x or z, and how many cells the opening is wide.
    pub cell: [i32; 2],
    pub wide: i32,
    /// 0: one passes along x, 1: along z.
    pub way: usize,
    pub form: Form,
    /// The height of its floor.
    pub floor: i32,
}

pub struct Plan {
    pub block: [i32; 2],
    pub landmark: Kind,
    /// Colour schemes of the landmark and its streets, and of what lies apart from them.
    pub themes: [usize; 2],
    pub rooms: Vec<Room>,
    pub doors: Vec<Door>,
    /// Which room every cell belongs to.
    owner: Vec<u8>,
}

const NOBODY: u8 = 255;

/// Where one gets from one block to the next: the cell along the border, counted from the corner of the block.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Gate {
    at: i32,
    canal: bool,
}

/// One level of the maze.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Level {
    pub seed: u64,
    pub deep: i32,
}

impl Level {
    fn chance(&self, what: i32, [x, z]: [i32; 2]) -> Chance {
        Chance::at(self.seed, &[self.deep, what, x, z])
    }
    /// Every third row of blocks has a canal, and every fourth column: along x (0) or along z (1).
    fn canal(&self, way: usize, block: [i32; 2]) -> bool {
        let every = [3, 4][way];
        let first = self.chance(1 + way as i32, [0, 0]).whole(0, every - 1);
        // the block one begins in has one
        (block[1 - way] + first * i32::from(self.deep != 0)).rem_euclid(every) == 0 && !(way == 1 && self.deep == 0)
    }
    /// The gate on the side of a block with the lower x (0) or z (1).
    fn gate(&self, way: usize, block: [i32; 2]) -> Option<Gate> {
        if self.canal(way, block) {
            let at = self.chance(3 + way as i32, block).whole(2, N - 4);
            return Some(Gate { at, canal: true });
        }
        // every block has one of these two at least, so that there is a way from everywhere to everywhere
        let must = self.chance(5, block).whole(0, 1) as usize == way;
        let mut chance = self.chance(6 + way as i32, block);
        (must || chance.yes(0.75)).then(|| Gate { at: chance.whole(2, N - 3), canal: false })
    }
    /// All four gates of a block: at the lower x, the higher x, the lower z, the higher z.
    fn gates(&self, [x, z]: [i32; 2]) -> [Option<Gate>; 4] {
        [self.gate(0, [x, z]), self.gate(0, [x + 1, z]), self.gate(1, [x, z]), self.gate(1, [x, z + 1])]
    }
    /// The landmark of a block. Its neighbours at the lower x and z do not have the same.
    pub fn landmark(&self, [x, z]: [i32; 2]) -> Kind {
        let first = |x, z| self.chance(8, [x, z]).pick(&LANDMARKS);
        let mine = first(x, z);
        let taken = [first(x - 1, z), first(x, z - 1), first(x + 1, z), first(x, z + 1)];
        if !taken.contains(&mine) {
            return mine;
        }
        let free: Vec<_> = LANDMARKS.into_iter().filter(|k| !taken.contains(k)).collect();
        self.chance(9, [x, z]).pick(&free)
    }

    pub fn plan(&self, block: [i32; 2]) -> Plan {
        Draft::new(*self, block).finish()
    }
}

/// A plan in the making. Cells are counted from the corner of the block here.
struct Draft {
    level: Level,
    chance: Chance,
    plan: Plan,
    gates: [Option<Gate>; 4],
    streets: i32,
}

fn index([x, z]: [i32; 2]) -> usize {
    (z * N + x) as usize
}
fn inside([x, z]: [i32; 2]) -> bool {
    (0..N).contains(&x) && (0..N).contains(&z)
}
const WAYS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

impl Draft {
    fn new(level: Level, block: [i32; 2]) -> Self {
        let mut chance = level.chance(10, block);
        let landmark = level.landmark(block);
        let themes = [level.chance(11, block).whole(0, 6), chance.whole(0, 6)].map(|n| n as usize);
        let plan =
            Plan { block, landmark, themes, rooms: vec![], doors: vec![], owner: vec![NOBODY; (N * N) as usize] };
        Self { level, chance, plan, gates: level.gates(block), streets: 0 }
    }

    fn free(&self, at: [i32; 2]) -> bool {
        inside(at) && self.plan.owner[index(at)] == NOBODY
    }
    fn owner(&self, at: [i32; 2]) -> Option<usize> {
        (inside(at) && self.plan.owner[index(at)] != NOBODY).then(|| self.plan.owner[index(at)] as usize)
    }
    fn add(&mut self, [x0, z0, x1, z1]: [i32; 4], kind: Kind) -> usize {
        let id = self.plan.rooms.len();
        for z in z0..z1 {
            for x in x0..x1 {
                debug_assert!(self.free([x, z]));
                self.plan.owner[index([x, z])] = id as u8;
            }
        }
        let [bx, bz] = self.plan.block.map(|n| n * N);
        self.plan.rooms.push(Room {
            cells: [x0 + bx, z0 + bz, x1 + bx, z1 + bz],
            kind,
            mood: Mood::Day,
            wet: false,
            style: Style::Plain,
            tall: 20,
            paint: 0,
            from: id,
            deep: -1,
            doors: 0,
            seed: (self.chance.bits() & 0xffff_ffff) as u32 as i32,
            street: self.streets,
        });
        id
    }

    fn finish(mut self) -> Plan {
        let hall = self.heart();
        self.roads(hall);
        self.fill();
        self.join();
        self.furnish();
        self.plan
    }

    /// The canals, and the landmark where they leave room for it.
    fn heart(&mut self) -> usize {
        // Where it is narrow between them they bend elsewhere, as often as it takes. A large hall is asked for first, then a
        // little less each time. For some gates there is never room for more than five by four cells, but for all there is for these.
        let mut least = 35;
        loop {
            self.canals();
            if let Some(hall) = self.hall(least) {
                return hall;
            }
            self.plan.rooms.clear();
            self.plan.owner.fill(NOBODY);
            self.streets = 0;
            least = (least - 1).max(SMALLEST);
        }
    }
    /// Canals go from side to side and bend twice on the way, so that one never sees them end.
    fn canals(&mut self) {
        for way in [0, 1] {
            let [Some(Gate { at: a, canal: true }), Some(Gate { at: b, canal: true })] =
                [self.gates[way * 2], self.gates[way * 2 + 1]]
            else {
                continue;
            };
            self.streets += 1;
            let far = |m: i32| (m - a).abs() >= 3 && (m - b).abs() >= 3;
            let mids: Vec<_> = (1..N - 2).filter(|&m| far(m)).collect();
            let mid = self.chance.pick(&mids);
            let [first, second] = [self.chance.whole(3, 5), self.chance.whole(9, 11)];
            // five straight parts, one after the other
            let parts = [
                [0, a, first, a + 2],
                [first, a.min(mid), first + 2, a.max(mid) + 2],
                [first + 2, mid, second, mid + 2],
                [second, mid.min(b), second + 2, mid.max(b) + 2],
                [second + 2, b, N, b + 2],
            ];
            for [u0, v0, u1, v1] in parts {
                self.water(if way == 0 { [u0, v0, u1, v1] } else { [v0, u0, v1, u1] });
            }
        }
    }
    /// Adds a part of a canal, as far as there is not another one already.
    fn water(&mut self, [x0, z0, x1, z1]: [i32; 4]) {
        let along = usize::from(z1 - z0 > x1 - x0);
        let (from, to) = if along == 0 { (x0, x1) } else { (z0, z1) };
        let mut start = from;
        let slice = |a: i32, b: i32| if along == 0 { [a, z0, b, z1] } else { [x0, a, x1, b] };
        for n in from..=to {
            let [a, b, c, d] = slice(n, n + 1);
            let taken = n == to || (b..d).any(|z| (a..c).any(|x| !self.free([x, z])));
            if taken {
                if n > start {
                    self.add(slice(start, n), Kind::Canal);
                }
                start = n + 1;
            }
        }
    }

    /// Finds room for the landmark, so many cells at least.
    fn hall(&mut self, least: i32) -> Option<usize> {
        let kind = self.plan.landmark;
        let sizes: &[[i32; 2]] = match kind {
            Kind::Columns => &[[8, 6], [7, 6], [7, 7]],
            Kind::Basin => &[[8, 5], [8, 6], [7, 5]],
            Kind::Rotunda => &[[7, 7], [6, 6]],
            Kind::Terraces => &[[7, 7], [7, 6], [6, 6]],
            Kind::Slides => &[[7, 6], [6, 6]],
            Kind::Cistern => &[[8, 7], [7, 7], [8, 6]],
            Kind::Squares => &[[7, 6], [6, 6], [7, 5]],
            Kind::Court => &[[7, 7], [7, 6], [6, 6]],
            _ => &[[8, 6], [7, 6], [6, 6]],
        };
        let mut sizes: Vec<_> = sizes.iter().flat_map(|&[a, b]| [[a, b], [b, a]]).collect();
        self.chance.shuffle(&mut sizes);
        // smaller ones where canals leave no room
        sizes.extend([[6, 5], [5, 6], [5, 5], [5, 4], [4, 5]]);
        for [w, d] in sizes.into_iter().filter(|[w, d]| w * d >= least) {
            let mut places: Vec<_> = (1..N - w).flat_map(|x| (1..N - d).map(move |z| [x, z])).collect();
            places.retain(|&[x, z]| (x..x + w).all(|x| (z..z + d).all(|z| self.free([x, z]))));
            if places.is_empty() {
                continue;
            }
            // near the middle, more or less
            let off = |p: &[i32; 2]| (p[0] * 2 + w - N).abs() + (p[1] * 2 + d - N).abs();
            self.chance.shuffle(&mut places);
            places.truncate(5);
            let [x, z] = places.into_iter().min_by_key(off)?;
            return Some(self.add([x, z, x + w, z + d], kind));
        }
        None
    }

    /// Streets from every gate to the landmark, or to whatever street or canal they meet first.
    fn roads(&mut self, hall: usize) {
        let mut starts: Vec<[i32; 2]> = Vec::new();
        for (side, gate) in self.gates.into_iter().enumerate() {
            if let Some(Gate { at, canal: false }) = gate {
                starts.push([[0, at], [N - 1, at], [at, 0], [at, N - 1]][side]);
            }
        }
        self.chance.shuffle(&mut starts);
        for start in starts {
            self.road(start, |_, _| true);
        }
        // a hall that no street has found yet gets one of its own
        let rooms = &self.plan.rooms;
        let met = |d: &Self, id: usize| {
            d.edge(id).into_iter().any(|(a, b)| d.owner(a) == Some(id) && d.owner(b).is_some_and(|o| o != id))
        };
        if rooms.len() > 1 && !met(self, hall) {
            let mut around: Vec<_> = self.edge(hall).into_iter().map(|(_, b)| b).filter(|&b| self.free(b)).collect();
            self.chance.shuffle(&mut around);
            if let Some(&start) = around.first() {
                self.road(start, |_, owner| owner != hall);
            }
        }
    }
    /// The cells of a room at its walls, each with the one beyond the wall.
    fn edge(&self, id: usize) -> Vec<([i32; 2], [i32; 2])> {
        let mut all = Vec::new();
        for z in 0..N {
            for x in 0..N {
                if self.owner([x, z]) == Some(id) {
                    let beyond = WAYS.map(|[a, b]| [x + a, z + b]);
                    all.extend(beyond.into_iter().filter(|&b| self.owner(b) != Some(id)).map(|b| ([x, z], b)));
                }
            }
        }
        all
    }
    /// One street, from a cell to the nearest room that `ends` accepts. It prefers to go straight on.
    fn road(&mut self, start: [i32; 2], ends: impl Fn(&Self, usize) -> bool) {
        if !self.free(start) {
            return;
        }
        let rough: Vec<f64> = (0..N * N).map(|_| self.chance.between(0., 1.6)).collect();
        // for every cell and every direction one may have come from: how far it is, and where from
        let state = |at: [i32; 2], way: usize| index(at) * 4 + way;
        let mut far = vec![f64::MAX; (N * N * 4) as usize];
        let mut back = vec![usize::MAX; (N * N * 4) as usize];
        let mut open: Vec<([i32; 2], usize)> = (0..4).map(|w| (start, w)).collect();
        for w in 0..4 {
            far[state(start, w)] = 0.;
        }
        let mut end = None;
        while let Some(i) = (0..open.len())
            .min_by(|&a, &b| far[state(open[a].0, open[a].1)].total_cmp(&far[state(open[b].0, open[b].1)]))
        {
            let (at, way) = open.swap_remove(i);
            let here = far[state(at, way)];
            let meets = |[a, b]: [i32; 2]| self.owner([at[0] + a, at[1] + b]).is_some_and(|o| ends(self, o));
            if WAYS.into_iter().any(meets) {
                end = Some(state(at, way));
                break;
            }
            for (w, [a, b]) in WAYS.into_iter().enumerate() {
                let to = [at[0] + a, at[1] + b];
                if !self.free(to) || w ^ 1 == way {
                    continue;
                }
                let cost = here + 1. + rough[index(to)] + if w == way { 0. } else { 2.5 };
                let s = state(to, w);
                if cost < far[s] {
                    if far[s] == f64::MAX {
                        open.push((to, w));
                    }
                    (far[s], back[s]) = (cost, state(at, way));
                }
            }
        }
        let Some(mut s) = end else { return };
        let mut path = vec![];
        loop {
            let i = (s / 4) as i32;
            path.push([i % N, i / N]);
            if back[s] == usize::MAX {
                break;
            }
            s = back[s];
        }
        path.dedup();
        path.reverse();
        self.streets += 1;
        // straight parts, none of them too long
        let mut first = 0;
        for i in 1..=path.len() {
            let straight = i < path.len() && {
                let [x, z] = path[first];
                let [a, b] = path[i];
                (x == a || z == b) && i - first < 7
            };
            if !straight {
                let (p, q) = (path[first], path[i - 1]);
                let cells = [p[0].min(q[0]), p[1].min(q[1]), p[0].max(q[0]) + 1, p[1].max(q[1]) + 1];
                self.add(cells, Kind::Street);
                first = i;
            }
        }
    }

    /// Rooms of all sizes for what is left.
    fn fill(&mut self) {
        let mut cells: Vec<_> = (0..N * N).map(|i| [i % N, i / N]).collect();
        self.chance.shuffle(&mut cells);
        // large ones first, then what still fits
        for (round, sizes) in [
            &[([4, 3], 1.), ([3, 4], 1.), ([3, 3], 2.), ([4, 4], 0.7)][..],
            &[([3, 3], 1.), ([3, 2], 2.), ([2, 3], 2.), ([2, 2], 1.5), ([4, 2], 0.5), ([2, 4], 0.5)],
            &[([2, 2], 2.), ([2, 1], 1.), ([1, 2], 1.), ([3, 1], 0.6), ([1, 3], 0.6)],
            &[([1, 2], 1.), ([2, 1], 1.)],
            &[([1, 1], 1.)],
        ]
        .into_iter()
        .enumerate()
        {
            for &[x, z] in &cells {
                let [w, d] = self.chance.weigh(sizes);
                if round == 0 && self.chance.yes(0.35) {
                    continue;
                }
                if (x..x + w).all(|x| (z..z + d).all(|z| self.free([x, z]))) {
                    self.add([x, z, x + w, z + d], Kind::Nook);
                }
            }
        }
    }

    /// Doors: first as many as it takes to get everywhere, then a few more, and windows.
    fn join(&mut self) {
        self.outside();
        // all places where two rooms touch
        let mut walls: Vec<Wall> = Vec::new();
        for i in 0..N * N {
            let at = [i % N, i / N];
            for way in [0, 1] {
                let before = if way == 0 { [at[0] - 1, at[1]] } else { [at[0], at[1] - 1] };
                let (Some(a), Some(b)) = (self.owner(before), self.owner(at)) else { continue };
                if a == b {
                    continue;
                }
                match walls.iter_mut().find(|(rooms, w, _)| *rooms == [a, b] && *w == way) {
                    Some((_, _, cells)) => cells.push(at),
                    None => walls.push(([a, b], way, vec![at])),
                }
            }
        }
        // the streets and canals go on around their corners, and end at the landmark
        let mut joined = vec![false; walls.len()];
        let main = |d: &Self, id: usize| matches!(d.plan.rooms[id].kind, Kind::Street | Kind::Canal);
        let hall = self.plan.rooms.iter().position(|r| r.kind == self.plan.landmark).unwrap_or(0);
        let mut reached = vec![false; self.plan.rooms.len()];
        reached[hall] = true;
        self.plan.rooms[hall].deep = 0;
        // first within a street, then between them; no more of these than are needed
        for round in 0..3 {
            loop {
                let mut next = None;
                for (i, ([a, b], _, _)) in walls.iter().enumerate() {
                    let roads = main(self, *a) && main(self, *b);
                    let same = roads && self.plan.rooms[*a].street == self.plan.rooms[*b].street;
                    let fits = match round {
                        0 => same,
                        _ => roads || main(self, *a) && *b == hall || main(self, *b) && *a == hall,
                    };
                    if fits && !joined[i] && (round == 0 || reached[*a] != reached[*b]) {
                        next = Some(i);
                        break;
                    }
                }
                let Some(i) = next else { break };
                joined[i] = true;
                let ([a, b], way, cells) = walls[i].clone();
                self.door([a, b], way, &cells, round == 0);
                if round > 0 {
                    self.reach(&mut reached, &walls, &joined, hall);
                }
            }
            self.reach(&mut reached, &walls, &joined, hall);
        }
        // then room after room, mostly from the one that was added last
        let mut chain: Vec<usize> = (0..reached.len()).filter(|&i| reached[i]).collect();
        self.chance.shuffle(&mut chain);
        loop {
            let last = chain.len() - 1;
            let from = if self.chance.yes(0.72) { last } else { self.chance.whole(0, last as i32) as usize };
            let id = chain[from];
            let mut next: Vec<usize> = (0..walls.len())
                .filter(|&i| walls[i].0.contains(&id) && walls[i].0.iter().any(|&r| !reached[r]))
                .collect();
            if next.is_empty() {
                chain.remove(from);
                if chain.is_empty() {
                    break;
                }
                continue;
            }
            self.chance.shuffle(&mut next);
            let i = next[0];
            joined[i] = true;
            let ([a, b], way, cells) = walls[i].clone();
            let new = if a == id { b } else { a };
            self.door([a, b], way, &cells, false);
            reached[new] = true;
            let deep = self.plan.rooms[id].deep.max(0) + 1;
            (self.plan.rooms[new].deep, self.plan.rooms[new].from) = (deep, id);
            chain.push(new);
        }
        // loops, and windows to where one cannot go directly
        for i in 0..walls.len() {
            let ([a, b], way, cells) = walls[i].clone();
            if joined[i] {
                continue;
            }
            let [p, q] = [a, b].map(|r| &self.plan.rooms[r]);
            let hall = a == hall || b == hall;
            let small = p.area().min(q.area()) < 2;
            let roads = main(self, a) && main(self, b);
            let [loops, sees] = match (roads, hall) {
                (true, _) => [0.25, 0.1],
                (_, true) => [0.22, 0.45],
                _ if small => [0.05, 0.1],
                _ => [0.13, 0.22],
            };
            let what = self.chance.unit();
            if what < loops {
                self.door([a, b], way, &cells, false);
            } else if what < loops + sees && !small {
                self.window([a, b], way, &cells);
            }
        }
    }
    /// Marks all streets and the landmark that can be reached by now.
    fn reach(&mut self, reached: &mut [bool], walls: &[Wall], joined: &[bool], hall: usize) {
        reached.fill(false);
        reached[hall] = true;
        loop {
            let mut more = false;
            for (([a, b], _, _), _) in walls.iter().zip(joined).filter(|(_, j)| **j) {
                if reached[*a] != reached[*b] {
                    (reached[*a], reached[*b], more) = (true, true, true);
                }
            }
            if !more {
                break;
            }
        }
        for (room, reached) in self.plan.rooms.iter_mut().zip(reached) {
            if *reached {
                room.deep = 0;
            }
        }
    }

    /// The gates to the blocks at the higher x and z are theirs to build; those at the lower ones are built here.
    fn outside(&mut self) {
        let [bx, bz] = self.plan.block.map(|n| n * N);
        for way in [0, 1] {
            let (low, high) = (self.gates[way * 2], self.gates[way * 2 + 1]);
            for (gate, at) in [(low, 0), (high, N)] {
                let Some(gate) = gate else { continue };
                let within = |n: i32| if way == 0 { [n, gate.at] } else { [gate.at, n] };
                let room = self.owner(within(at.min(N - 1)));
                if let Some(r) = room {
                    self.plan.rooms[r].doors += 1;
                }
                let [x, z] = within(at);
                let form = if gate.canal { Form::Water } else { Form::Arch };
                self.plan.doors.push(Door {
                    rooms: if at == 0 { [None, room] } else { [room, None] },
                    cell: [x + bx, z + bz],
                    wide: 1 + i32::from(gate.canal),
                    way,
                    form,
                    floor: crate::tiles::DECK,
                });
            }
        }
    }

    /// `cells`: those behind the wall that the two rooms share. `on`: a street goes on here.
    fn door(&mut self, rooms: [usize; 2], way: usize, cells: &[[i32; 2]], on: bool) {
        let canal = rooms.map(|r| self.plan.rooms[r].kind == Kind::Canal);
        let street = rooms.map(|r| self.plan.rooms[r].kind == Kind::Street);
        let long = cells.len() as i32;
        let (form, wide) = if canal == [true; 2] && long >= 2 {
            (Form::Water, long.min(2))
        } else if on {
            (Form::Open, 1)
        } else {
            let grand =
                rooms.iter().any(|&r| self.plan.rooms[r].deep == 0 && self.plan.rooms[r].kind == self.plan.landmark);
            let wide = if long >= 3 && self.chance.yes(0.45) { self.chance.whole(2, 3.min(long - 1)) } else { 1 };
            let form = if grand && street.contains(&true) {
                Form::Arch
            } else {
                self.chance.weigh(&[
                    (Form::Door, 3.),
                    (Form::Arch, 3.),
                    (Form::Wide, if wide > 1 { 9. } else { 0. }),
                    // it is wider than a cell
                    (Form::Moon, if long >= 3 { 1.2 } else { 0. }),
                    (Form::Slot, 0.7),
                ])
            };
            (form, if form == Form::Wide { wide } else { 1 })
        };
        self.opening(rooms, way, cells, form, wide);
        for r in rooms {
            self.plan.rooms[r].doors += 1;
        }
    }
    fn window(&mut self, rooms: [usize; 2], way: usize, cells: &[[i32; 2]]) {
        let long = cells.len() as i32;
        let form = self.chance.weigh(&[(Form::Window, 3.), (Form::Porthole, 1.)]);
        let wide = if form == Form::Window && long >= 2 { self.chance.whole(1, long.min(3)) } else { 1 };
        self.opening(rooms, way, cells, form, wide);
    }
    fn opening(&mut self, rooms: [usize; 2], way: usize, cells: &[[i32; 2]], form: Form, wide: i32) {
        // the cells of a wall are a row without gaps
        let mut row: Vec<_> = cells.to_vec();
        row.sort();
        // clear of the ends where that is possible, so that openings do not crowd into corners
        let most = row.len() as i32 - wide;
        let first = if most >= 2 { self.chance.whole(1, most - 1) } else { self.chance.whole(0, most) };
        let [bx, bz] = self.plan.block.map(|n| n * N);
        let [x, z] = row[first as usize];
        self.plan.doors.push(Door {
            rooms: rooms.map(Some),
            cell: [x + bx, z + bz],
            wide,
            way,
            form,
            floor: crate::tiles::DECK,
        });
    }

    /// Says what every room is, how high, and how it is lit.
    fn furnish(&mut self) {
        super::choose::choose(self.level, &mut self.plan, &mut self.chance);
    }
}

impl Plan {
    /// The room that a cell of the maze belongs to.
    pub fn room_at(&self, cell: [i32; 2]) -> Option<usize> {
        let at = [cell[0] - self.block[0] * N, cell[1] - self.block[1] * N];
        (inside(at) && self.owner[index(at)] != NOBODY).then(|| self.owner[index(at)] as usize)
    }
    /// A map to look at: two characters for each cell.
    pub fn map(&self) -> String {
        let [bx, bz] = self.block.map(|n| n * N);
        let open = |way: usize, x: i32, z: i32| {
            self.doors.iter().find(|d| {
                let on = if way == 0 { [d.cell[0] - x, z - d.cell[1]] } else { [d.cell[1] - z, x - d.cell[0]] };
                d.way == way && on[0] == 0 && (0..d.wide).contains(&on[1])
            })
        };
        let mut all = String::new();
        for z in bz..=bz + N {
            for x in bx..=bx + N {
                let (here, up) = (self.room_at([x, z]), self.room_at([x, z - 1]));
                let wall = match open(1, x, z) {
                    Some(d) if d.form.lets_through() => "  ",
                    Some(_) => "::",
                    None if here != up => "--",
                    None => "  ",
                };
                all += "+";
                all += if x < bx + N { wall } else { "" };
            }
            all += "\n";
            if z == bz + N {
                break;
            }
            for x in bx..=bx + N {
                let (here, left) = (self.room_at([x, z]), self.room_at([x - 1, z]));
                all += match open(0, x, z) {
                    Some(d) if d.form.lets_through() => " ",
                    Some(_) => ":",
                    None if here != left => "|",
                    None => " ",
                };
                let what = here.map(|r| &self.rooms[r]).map_or("  ".into(), |r| {
                    let name = format!("{:?}", r.kind);
                    if r.holds([x, z]) && r.cells[0] == x && r.cells[1] == z {
                        name[..2].to_string()
                    } else {
                        "  ".into()
                    }
                });
                all += if x < bx + N { &what } else { "" };
            }
            all += "\n";
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plans() -> impl Iterator<Item = Plan> {
        (0..200).map(|i| Level { seed: 7, deep: i % 5 }.plan([i / 5 % 8 - 4, i / 40]))
    }

    #[test]
    fn one_can_get_everywhere() {
        for plan in plans() {
            let mut reached = vec![false; plan.rooms.len()];
            reached[0] = true;
            for _ in 0..plan.rooms.len() {
                for d in plan.doors.iter().filter(|d| d.form.lets_through()) {
                    if let [Some(a), Some(b)] = d.rooms {
                        let any = reached[a] || reached[b];
                        (reached[a], reached[b]) = (any, any);
                    }
                }
            }
            assert!(reached.iter().all(|&r| r), "{:?}\n{}", plan.block, plan.map());
        }
    }

    #[test]
    fn every_cell_belongs_to_a_room() {
        for plan in plans() {
            let area: i32 = plan.rooms.iter().map(|r| r.area()).sum();
            assert_eq!(area, N * N);
            assert!(plan.rooms.len() < 200, "{}", plan.rooms.len());
            assert_eq!(plan.rooms.iter().filter(|r| r.kind == plan.landmark).count(), 1);
            assert_eq!(plan.rooms.iter().filter(|r| r.kind == Kind::Landing).count(), 1, "{}", plan.map());
        }
    }

    #[test]
    fn gates_meet() {
        let level = Level { seed: 3, deep: 1 };
        for i in 0..40 {
            let [x, z] = [i % 8, i / 8];
            let (a, b, c) = (level.gates([x, z]), level.gates([x + 1, z]), level.gates([x, z + 1]));
            assert_eq!(a[1], b[0]);
            assert_eq!(a[3], c[2]);
            // and there is at least one way out towards the lower x or z
            assert!(a[0].is_some() || a[2].is_some());
        }
    }

    #[test]
    fn doors_lie_between_the_rooms_they_join() {
        for plan in plans() {
            for d in &plan.doors {
                for i in 0..d.wide {
                    let at = if d.way == 0 { [d.cell[0], d.cell[1] + i] } else { [d.cell[0] + i, d.cell[1]] };
                    let before = if d.way == 0 { [at[0] - 1, at[1]] } else { [at[0], at[1] - 1] };
                    let there = [plan.room_at(before), plan.room_at(at)];
                    for (a, b) in there.into_iter().zip(d.rooms) {
                        assert!(b.is_none() || a == b, "{d:?} {there:?}\n{}", plan.map());
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "to look at"]
    fn maps() {
        let level = Level { seed: 7, deep: 0 };
        for i in 0..3 {
            let plan = level.plan([i, 0]);
            println!("{:?} {:?}\n{}", plan.block, plan.landmark, plan.map());
        }
    }
}
