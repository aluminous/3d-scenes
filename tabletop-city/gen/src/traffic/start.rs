//! Who drives where at the start.

use super::*;

/// The time that has already passed when the city is first shown, in steps.
const WARM_UP: usize = 150;

/// A vehicle at the start: its track, how far along it is, and its kind.
struct Place {
    t: usize,
    s: f64,
    kind: usize,
}

/// How many of the vehicles on a track are cars, vans, buses and lorries.
fn mix(net: &RoadNet, t: usize) -> &'static [(usize, f64)] {
    match net.big[t] {
        _ if net.fast[t] > 0 => &[(0, 72.0), (1, 12.0), (BUS, 3.0), (LORRY, 13.0)],
        2 => &[(0, 86.0), (1, 8.0), (BUS, 4.0), (LORRY, 3.0)],
        0 => &[(0, 80.0), (1, 20.0)],
        _ => &[(0, 88.0), (1, 9.0), (BUS, 0.6), (LORRY, 1.6)],
    }
}
/// Spreads vehicles over all lanes, as many as usually are there. Those that lead come first.
fn places(net: &RoadNet, share: f64, rng: &mut Rng) -> Vec<Place> {
    let (mut list, mut owed) = (Vec::new(), 0.0);
    for t in 0..net.n {
        if net.lane[t] == 0 || net.want[t] == 0.0 || (net.out_n[t] == 0 && net.next[t] < 0) {
            continue;
        }
        let len = net.len[t] as f64;
        owed += net.want[t] as f64 * len * share;
        let room = (len / if net.big[t] > 0 { 9.5 } else { 8.0 }).floor();
        let n = owed.floor().min(room);
        owed = (owed - n).min(3.0);
        for i in 0..n as usize {
            let kind = if net.port[t] > 0 { LORRY } else { rng.weighted(mix(net, t)) };
            let s = len * (i as f64 + rng.range(0.25, 0.9)) / n;
            list.push(Place { t, s: s.max(VEHICLE[kind][0] * 0.6).min(len - 0.5), kind });
        }
    }
    list.sort_by(|a, b| a.t.cmp(&b.t).then(b.s.total_cmp(&a.s)));
    list
}

impl Default for Driver {
    fn default() -> Self {
        Self {
            pull: 0.0,
            pace: 0.0,
            next: -1,
            ahead: -1,
            behind: -1,
            granted: 0,
            left: -1,
            way: -1,
            since: 1e4,
            lead: -1,
            crossings: [Kept { cells: -1, dist: 0.0 }; 4],
            called: -1,
            dwell: 0.0,
        }
    }
}

impl Traffic {
    /// `share` is the part of the usual traffic.
    pub fn new(net: &RoadNet, share: f64, seed: f64) -> Self {
        step!("makeTraffic", Self::default());
        let mut rng = Rng::new(seed + 5.0);
        let places = places(net, share, &mut rng);
        let n = places.len();
        let row = Row { first: -1, last: -1, count: 0, due: 0, promised: 0.0, gone: -1, kept_for: -1 };
        let mut all = Self {
            n,
            kind: places.iter().map(|p| p.kind as u8).collect(),
            l: places.iter().map(|p| VEHICLE[p.kind][0] as f32).collect(),
            v: places.iter().map(|p| (net.v[p.t] as f64 * 0.8) as f32).collect(),
            tr: vec![-1; n],
            s: places.iter().map(|p| p.s as f32).collect(),
            brake: vec![0; n],
            blink: vec![0; n],
            wait: vec![0.0; n],
            cell_car: vec![0; net.cells + 1],
            cell_ped: vec![0; net.cells + 1],
            want: vec![-9.0; net.zebras.len()],
            held: vec![-9.0; net.zebras.len()],
            sig: vec![0; net.junctions.len() * 2],
            trail: vec![Trail { v0: 0.0, ds: 0.0, was: [-1; 2], lat: 0.0, lat_t: 9.0 }; n],
            drivers: vec![Driver::default(); n],
            rows: vec![row; net.n],
            claims: vec![Claim { by: -1, way: -1 }; net.junctions.len() * 2],
            zebra_of: (0..).zip(&net.zebras).flat_map(|(i, z)| std::iter::repeat_n(i, z.m)).collect(),
            share,
            rng,
            ..Self::default()
        };
        for (c, p) in places.iter().enumerate() {
            let [_, pull, pace] = VEHICLE[p.kind];
            all.drivers[c].pull = (pull * all.rng.range(0.9, 1.1)) as f32;
            all.drivers[c].pace = (pace * all.rng.range(0.9, 1.1)) as f32;
            all.enter(c, p.t, None, some(all.rows[p.t].first));
            all.choose(net, c);
        }
        for _ in 0..WARM_UP {
            all.tick(net);
        }
        all
    }
}
