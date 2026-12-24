//! Which roads meet where, and how far the junction reaches into each of them.

use indexmap::IndexMap;

use super::curves::Loop;
use super::lines::{Meets, Piece};
use super::*;

/// A place where roads meet or end.
#[derive(Default)]
pub struct Node {
    pub p: P3,
    /// the roads that leave it, clockwise: numbers of the pieces, and which end lies here
    pub arms: Vec<(usize, usize)>,
    /// pieces that lie wholly inside
    pub inner: Vec<usize>,
}

/// How a road runs over the ground of a junction: short straight stretches, each with its start and its extent.
pub type Strip = Vec<[P2; 2]>;
/// Length of these stretches.
pub const STRETCH: f64 = 7.0;

/// The first 56 metres of an edge, seen from one of its ends.
pub fn strip(e: &Edge, end: usize) -> Strip {
    let spot = |d: f64| e.spot(if end == 1 { e.len - d } else { d });
    let mut list = Vec::with_capacity(8);
    let mut d = 0.0;
    while d < e.len.min(56.0) {
        let (a, b) = (spot(d), spot(e.len.min(d + STRETCH)));
        list.push([[a[0], a[2]], [b[0] - a[0], b[2] - a[2]]]);
        d += STRETCH;
    }
    list
}
/// Whether a spot lies within m metres of it.
fn near_strip(strip: &Strip, x: f64, z: f64, m: f64) -> bool {
    strip.iter().any(|&[a, e]| {
        let t = clamp(((x - a[0]) * e[0] + (z - a[1]) * e[1]) / or1(e[0] * e[0] + e[1] * e[1]), 0.0, 1.0);
        hypot(x - a[0] - e[0] * t, z - a[1] - e[1] * t) < m
    })
}

/// Finds the junctions and measures their arms. Junctions that would overlap become one, and the short pieces of road
/// between them lie inside it.
pub fn survey(pieces: &mut [Piece], meets: &mut Meets, circles: &[[f64; 4]]) -> Vec<Node> {
    let mut nodes = Vec::new();
    for _ in 0..6 {
        nodes = gather(pieces, meets);
        for n in &nodes {
            let arms = measured(n, pieces, circles);
            for (&(p, end), a) in n.arms.iter().zip(arms) {
                pieces[p].arms[end] = a;
            }
        }
        let mut merged = false;
        for p in pieces.iter_mut().filter(|p| !p.edge.ring && !p.inner) {
            if p.edge.len - p.arms[0].ds - p.arms[1].ds < 8.0 {
                p.inner = true;
                meets.join(p.meets[0], p.meets[1]);
                merged = true;
            }
        }
        if !merged {
            break;
        }
    }
    nodes
}

/// Lists the arms of every junction.
fn gather(pieces: &mut [Piece], meets: &Meets) -> Vec<Node> {
    let mut nodes: IndexMap<usize, Node> = IndexMap::new();
    for (i, p) in pieces.iter_mut().enumerate().filter(|(_, p)| !p.edge.ring) {
        p.meets = p.meets.map(|m| meets.find(m));
        if p.inner {
            nodes.entry(p.meets[0]).or_default().inner.push(i);
            continue;
        }
        for end in [0, 1] {
            nodes.entry(p.meets[end]).or_default().arms.push((i, end));
        }
    }
    let mut nodes: Vec<Node> = nodes.into_values().collect();
    for n in &mut nodes {
        for &(p, end) in &n.arms {
            for k in 0..3 {
                n.p[k] += pieces[p].arms[end].p[k] / n.arms.len() as f64;
            }
        }
        n.arms.sort_by(|a, b| pieces[a.0].angles[a.1].total_cmp(&pieces[b.0].angles[b.1]));
    }
    nodes
}

/// Measures the arms of a junction.
fn measured(n: &Node, pieces: &[Piece], circles: &[[f64; 4]]) -> Vec<Arm> {
    let (m, central) = (n.arms.len(), radius(n.p[0], n.p[2]) < 1500.0);
    let list: Vec<&Arm> = n.arms.iter().map(|&(p, end)| &pieces[p].arms[end]).collect();
    // something here was not drawn as a crossing of a street grid
    let odd = !n.inner.is_empty() || n.arms.iter().any(|&(p, end)| pieces[p].ends[end].is_none());
    let avenue = n.arms.iter().any(|&(p, _)| pieces[p].edge.av);
    let mut done: Vec<Arm> = Vec::with_capacity(m);
    let mut quay_crossed = false;
    for (i, &(p, end)) in n.arms.iter().enumerate() {
        let (piece, e) = (&pieces[p], &pieces[p].edge);
        let mut a = Arm { t: 0.0, k: 0.0, zebra: None, fresh: false, plain: false, ..*list[i] };
        if let Some(listed) = piece.ends[end] {
            a.t = listed.t;
            a.k = if end == 1 { -listed.k } else { listed.k };
            a.zebra = listed.zebra;
            if odd && m > 2 {
                let d = reach(n, i, pieces) - 0.5;
                if d > a.t + listed.k.abs() * a.w * 0.5 + 0.9 {
                    a.t = d;
                    a.k = 0.0;
                    a.zebra = a.zebra.map(|_| [d + 1.2, d + 5.0]);
                }
            }
        } else {
            a.t = if m == 1 {
                let (c, r) = turning(&a, circles);
                c.unwrap_or(r) + 0.64 * r + 2.8
            } else if m == 2 && n.inner.is_empty() && along(list[0], list[1]) < -0.8 {
                1.5
            } else {
                reach(n, i, pieces)
            };
            // roads that were drawn without a crossing get one here, but only one of those along a waterfront
            let wanted = !e.quay || avenue || !quay_crossed;
            if m > 2 && central && !e.brick && !e.trucks && e.len > 44.0 && wanted {
                a.zebra = Some([a.t + 1.2, a.t + 5.0]);
                a.fresh = true;
                quay_crossed |= e.quay;
            }
        }
        if a.zebra.is_none() && e.brick && m > 2 && central && e.len > 26.0 {
            a.zebra = Some([a.t + 0.4, a.t + 2.6]);
            a.plain = true;
        }
        a.ds = a.zebra.map_or(a.t + if m > 2 { 1.8 } else { 0.4 }, |z| z[1] + 1.1);
        done.push(a);
    }
    done
}
/// How much two arms point the same way: 1 if they do, -1 if they face each other.
pub fn along(a: &Arm, b: &Arm) -> f64 {
    a.o[0] * b.o[0] + a.o[1] * b.o[1]
}
/// The loop in which vehicles turn round at the end of a road: distance of its middle, if a round place was built for it,
/// and its radius.
pub fn turning(a: &Arm, circles: &[[f64; 4]]) -> (Option<f64>, f64) {
    let far = |c: &[f64; 4]| hypot(c[0] - a.p[0], c[2] - a.p[2]);
    match circles.iter().find(|c| far(c) < c[3] + 3.0 && (c[1] - a.p[1]).abs() < 3.0) {
        Some(c) => (Some(far(c)), c[3] - 2.3),
        None => (None, clamp(a.w - 1.5, 2.4, 5.4)),
    }
}
/// How far one has to go along an arm until no other road is in the way.
fn reach(n: &Node, i: usize, pieces: &[Piece]) -> f64 {
    let (p, end) = n.arms[i];
    let (e, a) = (&pieces[p].edge, &pieces[p].arms[end]);
    let others = n.arms.iter().enumerate().filter(|&(j, &(p, end))| j != i && along(&pieces[p].arms[end], a) > -0.86);
    let rest: Vec<(&Strip, f64)> = others
        .map(|(_, &(p, end))| (&pieces[p].strips[end], pieces[p].edge.w))
        .chain(n.inner.iter().map(|&p| (&pieces[p].strips[0], pieces[p].edge.w)))
        .collect();
    let mut d = 2.0;
    while d < 42.0 {
        let (q, o) = e.at_end(end, d);
        let blocked = rest.iter().any(|(strip, w)| {
            [-0.96, 0.0, 0.96].iter().any(|s| near_strip(strip, q[0] - o[1] * a.w * s, q[2] + o[0] * a.w * s, w - 0.3))
        });
        if !blocked {
            break;
        }
        d += 0.7;
    }
    d
}

/// Which pieces are used: those inside a junction are not, and islands of road that lead nowhere stay empty.
pub fn used(pieces: &[Piece], meets: &Meets) -> Vec<bool> {
    let (mut isles, mut len) = (Meets::of(meets.len()), vec![0.0; meets.len()]);
    let list = || pieces.iter().filter(|p| !p.inner && !p.edge.ring);
    for p in list() {
        isles.join(p.meets[0], p.meets[1]);
    }
    for p in list() {
        len[isles.find(p.meets[0])] += p.edge.len;
    }
    pieces.iter().map(|p| p.edge.ring || (!p.inner && len[isles.find(p.meets[0])] > 800.0)).collect()
}

/// A junction of the network: the node that it was made from, and how vehicles turn round if the road ends there.
pub struct Site<'a> {
    pub node: &'a Node,
    pub turn: Option<Loop>,
}
/// Makes edges, arms and junctions of all pieces that are used.
pub fn connect<'a>(
    pieces: &[Piece],
    used: &[bool],
    nodes: &'a [Node],
    circles: &[[f64; 4]],
) -> (RoadNet, Vec<Site<'a>>) {
    let (mut net, mut sites) = (RoadNet::default(), Vec::new());
    let mut number = vec![None; pieces.len()];
    for (i, p) in pieces.iter().enumerate().filter(|(i, _)| used[*i]) {
        number[i] = Some(net.edges.len());
        net.edges.push(Edge { mid: p.edge.spot(p.edge.len / 2.0), ..p.edge.clone() });
    }
    for node in nodes {
        let first = net.arms.len();
        let mut turn = None;
        for &(p, end) in &node.arms {
            let Some(edge) = number[p] else { continue };
            let arm = Arm { edge, ..pieces[p].arms[end] };
            let (middle, r) = turning(&arm, circles);
            let listed = pieces[p].ends[end].is_some();
            turn = Some(Loop { r, d: arm.ds - middle.unwrap_or(if listed { 0.0 } else { r }) });
            let e = &mut net.edges[edge];
            *(if end == 0 { &mut e.ja } else { &mut e.jb }) = Some(net.arms.len());
            net.arms.push(arm);
        }
        let arms: Vec<usize> = (first..net.arms.len()).collect();
        if !arms.is_empty() {
            sites.push(Site { node, turn: turn.filter(|_| arms.len() == 1) });
            let [x, y, z] = node.p;
            net.junctions.push(Junction { x, y, z, r: radius(x, z), arms, ga: 23.0, gb: 16.0, ..Junction::default() });
        }
    }
    (net, sites)
}
