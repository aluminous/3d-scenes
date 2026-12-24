//! Which groups of the city are worth drawing: in view, large enough for a pencil to hold, and not behind something else.
use crate::{grove::*, math::*, plan::P, veil::Veil};

/// Copies of the tile that are looked at, on either side of the one the eye is over.
const TILES: i32 = 3;
const COPIES: usize = (2 * TILES as usize + 1).pow(2);

pub enum Order {
    /// Nearest first, judged by where they begin.
    Near,
    /// Nearest first, judged by where they end, which leaves the least painted over.
    Far,
    /// One order for good: strokes lie over each other.
    Fixed,
}
/// The top of a group's number: which copy of the tile it is in, row by row and column by column.
fn which(i: i32, j: i32) -> u32 {
    (i as u32) << 22 | (j as u32) << 25
}
/// The same for the copy that is so many tiles away from the first.
pub fn copy_of(eye: V3, tile: P2) -> u32 {
    let own = |x: f64| (x / P).floor();
    which((tile[0] - own(eye[0])) as i32 + TILES, (tile[1] - own(eye[2])) as i32 + TILES)
}
/// What to look for.
pub struct Search<'a> {
    pub eye: V3,
    /// How far along the view something is, for every metre of its coordinates.
    pub along: V3,
    pub planes: &'a [[f64; 4]],
    /// The smallest thing that counts, one metre away.
    pub least: f64,
    pub veil: Option<&'a Veil>,
    pub order: Order,
    /// Only what casts shadows.
    pub casts: bool,
}

/// One kind of thing, and until when each part of its tree is taken to be in sight.
pub struct Kind {
    grove: Grove,
    /// The room all of it takes up.
    room: [V3; 2],
    seen: Vec<u8>,
    tick: u8,
}
/// The groups that were found, in the order to draw them. A group is a number: which copy of the tile it is in, on top, and where in
/// the table it begins.
#[derive(Default)]
pub struct List {
    pub groups: Vec<u32>,
    /// How far each is, as a step on a scale of distances.
    steps: Vec<u8>,
}

fn step(metres: f64) -> u8 {
    if metres < 1.0 {
        0
    } else {
        (metres.log2() * 19.7) as u8
    }
}
impl List {
    /// How many of them are nearer than this.
    pub fn within(&self, metres: f64) -> usize {
        self.steps.partition_point(|s| *s <= step(metres))
    }
}

impl Kind {
    pub fn new(grove: Grove) -> Self {
        let ends = |x: usize, [lo, hi]: P2, n: &Node| [lo.min(n.lo[x] as f64), hi.max(n.hi[x] as f64)];
        let [x, y, z] = [0, 1, 2].map(|x| grove.nodes.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |e, n| ends(x, e, n)));
        let room = [[x[0], y[0], z[0]], [x[1], y[1], z[1]]];
        Kind { room, seen: vec![0; grove.nodes.len() * COPIES], grove, tick: 0 }
    }

    /// Walks the tree once for every copy of the tile that shows.
    pub fn gather(&mut self, s: &Search) -> List {
        let Grove { nodes, first, each, casts, .. } = &self.grove;
        let nodes = if s.casts { &nodes[..*casts] } else { nodes };
        // what could be seen a moment ago is taken on trust for a few rounds, or for good if there was no telling
        self.tick = self.tick.wrapping_add(if s.casts {
            0
        } else if s.veil.is_some() {
            1
        } else {
            8
        });
        let (tick, room) = (self.tick, &self.room);
        let base = [0, 2].map(|x| (s.eye[x] / P).floor());
        let mut found: Vec<(u8, u32)> = vec![];
        for copy in 0..COPIES {
            let (i, j) = (copy as i32 / (2 * TILES + 1), copy as i32 % (2 * TILES + 1));
            // where this copy begins, seen from the eye
            let tile = [(base[0] + (i - TILES) as f64) * P - s.eye[0], -s.eye[1], (base[1] + (j - TILES) as f64) * P - s.eye[2]];
            // the corner of a box that lies farthest along a direction, or least far
            let reach = |p: &[f64], lo: &[f64; 3], hi: &[f64; 3], far: bool| {
                (0..3).map(|x| p[x] * if (p[x] > 0.0) == far { hi[x] } else { lo[x] }).sum::<f64>()
            };
            let mut planes = [[0.0; 4]; 6];
            for (p, q) in planes.iter_mut().zip(s.planes) {
                *p = [q[0], q[1], q[2], q[3] + dot([q[0], q[1], q[2]], tile)];
            }
            let planes = &planes[..s.planes.len()];
            if planes.iter().any(|p| reach(p, &room[0], &room[1], true) + p[3] < 0.0) {
                continue;
            }
            let (away, seen) = (dot(s.along, tile), &mut self.seen[copy * self.grove.nodes.len()..]);
            let then = s.veil.map(|v| add(tile, sub(s.eye, v.view.eye)));
            // once a branch is wholly in view, so is everything on it
            let (mut a, mut inside) = (0, 0);
            while let Some(n) = nodes.get(a) {
                let skip = n.skip as usize;
                let (lo, hi) = (n.lo.map(|x| x as f64), n.hi.map(|x| x as f64));
                let w = reach(&s.along, &lo, &hi, false) + away;
                if w > 0.0 && (n.big as f64) < s.least * w {
                    a = skip;
                    continue;
                }
                if a >= inside {
                    if planes.iter().any(|p| reach(p, &lo, &hi, true) + p[3] < 0.0) {
                        a = skip;
                        continue;
                    }
                    if planes.iter().all(|p| reach(p, &lo, &hi, false) + p[3] >= 0.0) {
                        inside = skip;
                    }
                }
                if let (Some(veil), Some(then), true) = (s.veil, then, w > 1.0) {
                    if seen[a] == 0 || !(1..=7).contains(&seen[a].wrapping_sub(tick)) {
                        if veil.hides(add(lo, then), add(hi, then)) {
                            a = skip;
                            continue;
                        }
                        seen[a] = tick.wrapping_add(3 + (a & 3) as u8).max(1);
                    }
                }
                if n.leaf >= 0 {
                    let far = match s.order {
                        Order::Fixed => 0.0,
                        Order::Near => w,
                        Order::Far => reach(&s.along, &lo, &hi, true) + away,
                    };
                    found.push((step(far), (first + n.leaf as usize * each) as u32 | which(i, j)));
                }
                a += 1;
            }
        }
        found.sort_by_key(|(step, _)| *step);
        let (steps, groups) = found.into_iter().unzip();
        List { groups, steps }
    }
}
