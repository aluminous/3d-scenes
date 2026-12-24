//! The ways through a junction: which lane leads where.

use super::curves::{Curve, Loop, Surface};
use super::tracks::Tracks;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turn {
    Left,
    Ahead,
    Right,
    /// round at the end of a road
    Back,
}

/// A way through a junction, from the end of one lane to the start of another.
pub struct Way {
    /// numbers of the arms and of the lanes
    pub a: usize,
    pub b: usize,
    pub from: usize,
    pub to: usize,
    pub turn: Turn,
    /// how far the lanes lie beside the centre lines, measured to the right when looking out along each arm
    pub lat: P2,
    pub curve: Curve,
}

/// Another arm as a driver sees it who comes in along one of them.
struct Exit {
    arm: usize,
    /// direction, 0 is straight on and positive to the right
    ang: f64,
    /// number of its lanes
    n: usize,
}

/// What has to be known to lay the ways through a junction.
pub struct Layout<'a> {
    pub net: &'a RoadNet,
    pub tracks: &'a Tracks,
    pub ground: Surface<'a>,
    /// how vehicles turn round if the road ends here
    pub turn: Option<Loop>,
}
impl Layout<'_> {
    /// The ways from all lanes that lead in along these arms.
    pub fn ways(&self, arms: &[usize]) -> Vec<Way> {
        let mut list = Vec::new();
        for &a in arms {
            let (n, back) = (self.net.lanes_in(a).len(), self.net.lanes_out(a).len());
            if n == 0 {
                continue;
            }
            let exits = self.exits(a, arms);
            if !exits.is_empty() {
                list.extend(choices(n, &exits).iter().map(|c| self.way([a, c.arm], [c.l, c.k], c.turn)));
            } else if back > 0 {
                list.extend((0..n).map(|l| self.way([a, a], [l, l.min(back - 1)], Turn::Back)));
            }
        }
        list
    }
    /// Where one can go from arm a: sharp turns only if there is nothing else.
    fn exits(&self, a: usize, arms: &[usize]) -> Vec<Exit> {
        let out = |b: usize| self.net.arms[b].o;
        let d = [-out(a)[0], -out(a)[1]];
        let mut list: Vec<Exit> = arms
            .iter()
            .map(|&arm| {
                let o = out(arm);
                let ang = atan2(-o[0] * d[1] + o[1] * d[0], o[0] * d[0] + o[1] * d[1]);
                Exit { arm, ang, n: self.net.lanes_out(arm).len() }
            })
            .filter(|e| e.arm != a && e.n > 0)
            .collect();
        if list.iter().any(|e| e.ang.abs() < 2.25) {
            list.retain(|e| e.ang.abs() < 2.25);
        }
        list
    }
    /// The way from lane l of arm a to lane k of arm b.
    fn way(&self, [a, b]: [usize; 2], [l, k]: [usize; 2], turn: Turn) -> Way {
        let net = self.net;
        let (from, to) = (net.lanes_in(a)[l] as usize, net.lanes_out(b)[k] as usize);
        let (i, o) = (&net.arms[a], &net.arms[b]);
        let (e, f) = (&net.edges[i.edge], &net.edges[o.edge]);
        let (p, q) = (self.tracks.end(from), self.tracks.start(to));
        let curve = match self.turn {
            Some(turn) => Curve::round(&p, &q, turn, &self.ground),
            None => {
                let (u, v) = (e.offsets(i.end == 0)[l], f.offsets(o.end == 1)[k]);
                let room = [(i.w - u).min(o.w - v), (i.w + u).min(o.w + v)];
                Curve::between(&p, &q, matches!(turn, Turn::Right | Turn::Back), room, &self.ground)
            }
        };
        let lat = [-lanes_for(e.one != 0, e.av, e.w)[l], lanes_for(f.one != 0, f.av, f.w)[k]];
        Way { a, b, from, to, turn, lat, curve }
    }
}

/// Which exit a lane leads to.
struct Choice {
    /// number of the lane
    l: usize,
    /// arm to leave by, and number of the lane there
    arm: usize,
    k: usize,
    turn: Turn,
}
/// Shares out n lanes among the exits.
fn choices(n: usize, exits: &[Exit]) -> Vec<Choice> {
    let mut list = Vec::new();
    let mut add = |l, exit: &Exit, k, turn| list.push(Choice { l, arm: exit.arm, k, turn });
    let mut ahead: Option<usize> = None;
    for (i, e) in exits.iter().enumerate() {
        if e.ang.abs() < 0.95 && ahead.is_none_or(|s| e.ang.abs() < exits[s].ang.abs()) {
            ahead = Some(i);
        }
    }
    let side = |right: bool| {
        exits.iter().enumerate().filter(move |(i, e)| Some(*i) != ahead && (e.ang > 0.0) == right).map(|(_, e)| e)
    };
    let (rights, lefts) = (side(true).next().is_some(), side(false).next().is_some());
    if let Some(s) = ahead.map(|i| &exits[i]) {
        for l in 0..n {
            if n >= s.n {
                // where lanes are to spare, the outer ones only turn off
                let turns_off = (l == 0 && lefts) || (l == n - 1 && rights);
                if n < s.n + 2 || !turns_off {
                    let k = if n > 1 { round((l * (s.n - 1)) as f64 / (n - 1) as f64) as usize } else { 0 };
                    add(l, s, k, Turn::Ahead);
                }
            } else {
                let fits = |k: &usize| n == 1 || if l == 0 { *k == 0 } else { *k >= l };
                (0..s.n).filter(fits).for_each(|k| add(l, s, k, Turn::Ahead));
            }
        }
    }
    // with nothing ahead, lanes in the middle turn as well
    let all_turn = ahead.is_none() && n > 1;
    for e in side(true) {
        add(n - 1, e, e.n - 1, Turn::Right);
        if all_turn {
            (usize::from(lefts)..n - 1).rev().for_each(|l| add(l, e, (e.n + l).saturating_sub(n), Turn::Right));
        }
    }
    for e in side(false) {
        add(0, e, 0, Turn::Left);
        if all_turn {
            (1..n - usize::from(rights)).for_each(|l| add(l, e, l.min(e.n - 1), Turn::Left));
        }
    }
    list
}
