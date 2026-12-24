//! Who drives where at the start.

use super::*;

/// The time that has already passed when the city is first shown, in steps.
const WARM_UP: usize = 150;

/// A vehicle at the start: its track, how far along it is, and its kind.
struct Place {
    t: usize,
    s: f64,
    kind: u8,
}

/// How many of the vehicles on a track are cars, vans, buses and lorries.
fn mix(track: &Track) -> &'static [(u8, f64)] {
    match track.width {
        _ if track.expressway => &[(0, 72.0), (1, 12.0), (BUS, 3.0), (LORRY, 13.0)],
        Width::Wide => &[(0, 86.0), (1, 8.0), (BUS, 4.0), (LORRY, 3.0)],
        Width::Usual => &[(0, 88.0), (1, 9.0), (BUS, 0.6), (LORRY, 1.6)],
        Width::Narrow => &[(0, 80.0), (1, 20.0)],
    }
}
/// Spreads vehicles over all lanes, as many as usually are there. Those that lead come first.
fn places(net: &RoadNet, share: f64, rng: &mut Rng) -> Vec<Place> {
    let (mut list, mut owed) = (Vec::new(), 0.0);
    for (t, track) in net.tracks.iter().enumerate().filter(|(_, t)| t.lane && t.density > 0.0) {
        let len = track.len as f64;
        owed += track.density as f64 * len * share;
        let room = (len / if track.width == Width::Narrow { 8.0 } else { 9.5 }).floor();
        let n = owed.floor().min(room);
        owed = (owed - n).min(3.0);
        for i in 0..n as usize {
            let kind = if track.trucks { LORRY } else { rng.weighted(mix(track)) };
            let s = len * (i as f64 + rng.range(0.25, 0.9)) / n;
            list.push(Place { t, s: s.max(VEHICLE[kind as usize][0] * 0.6).min(len - 0.5), kind });
        }
    }
    list.sort_by(|a, b| a.t.cmp(&b.t).then(b.s.total_cmp(&a.s)));
    list
}

impl Traffic {
    /// `share` is the part of the usual traffic.
    pub fn new(net: &RoadNet, share: f64, seed: f64) -> Self {
        step!("makeTraffic", Self::default());
        let mut rng = Rng::new(seed + 5.0);
        let places = places(net, share, &mut rng);
        let vehicle = |p: &Place| Vehicle {
            track: p.t as u32,
            s: p.s as f32,
            v: (net.tracks[p.t].v as f64 * 0.8) as f32,
            wait: 0.0,
            kind: p.kind,
            brake: false,
            blink: 0,
            granted: 0,
        };
        let (n, crossings, junctions) = (places.len(), net.zebras.len(), net.junctions.len());
        let mut all = Self {
            vehicles: places.iter().map(vehicle).collect(),
            trail: vec![Trail { v0: 0.0, ds: 0.0, was: [Id::NONE; 2], lat: 0.0, lat_t: 9.0 }; n],
            cell_car: vec![0; net.cells + 1],
            cell_ped: vec![0; net.cells + 1],
            want: vec![-9.0; crossings],
            held: vec![-9.0; crossings],
            sig: vec![0; junctions * 2],
            drivers: vec![Driver { since: 1e4, ..Driver::default() }; n],
            rows: vec![Row::default(); net.tracks.len()],
            claims: vec![Claim::default(); junctions * 2],
            zebra_of: (0..).zip(&net.zebras).flat_map(|(i, z)| std::iter::repeat_n(i, z.m)).collect(),
            share,
            rng,
            ..Self::default()
        };
        for (c, p) in places.iter().enumerate() {
            let [_, pull, pace] = VEHICLE[p.kind as usize];
            all.drivers[c].pull = (pull * all.rng.range(0.9, 1.1)) as f32;
            all.drivers[c].pace = (pace * all.rng.range(0.9, 1.1)) as f32;
            all.enter(c, p.t, Id::NONE, all.rows[p.t].first);
            all.choose(net, c);
        }
        for _ in 0..WARM_UP {
            all.tick(net);
        }
        all
    }
}
