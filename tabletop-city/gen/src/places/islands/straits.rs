//! Bridges between islands.

use crate::landmarks::{bridge, Bridge, BridgePlan};
use crate::lay::{span, Link};
use crate::prelude::*;

/// What to look for when streets on facing shores are joined.
#[derive(Clone, Copy, Debug)]
pub struct Strait {
    /// longest span
    pub max: f64,
    /// how high the deck rises
    pub rise: f64,
    /// size of towers and arches
    pub s: f64,
    /// how far it may be from where it is wanted; crooked and long ones count as further away
    pub reach: f64,
    /// a spot by the water where it ends, if it shall not lead to another street
    pub to: Option<P2>,
}
impl Default for Strait {
    fn default() -> Self {
        Self { max: 420.0, rise: 8.0, s: 1.0, reach: 420.0, to: None }
    }
}
/// The end of a street by the water, or a spot that a bridge may reach from any side.
#[derive(Clone, Copy, Debug)]
struct Head {
    p: P2,
    /// direction out over the water
    out: Option<P2>,
    run: Option<usize>,
    wide: bool,
}
fn street_heads(cx: &Ctx) -> Vec<Head> {
    let mut heads = Vec::new();
    for (i, r) in cx.runs.iter().enumerate() {
        let [Some([a, b]), Some([c, d])] = [r.p.first_chunk(), r.p.last_chunk()] else { continue };
        let mut head = |p: P3, before: P3| {
            let p = [p[0], p[2]];
            heads.push(Head { p, out: Some(unit([before[0], before[2]], p)), run: Some(i), wide: r.wide });
        };
        if r.a {
            head(*a, *b);
        }
        if r.b {
            head(*d, *c);
        }
    }
    heads
}
/// How well a bridge from e to f would do, the less the better; none if it cannot be built.
fn detour(cx: &Ctx, e: &Head, f: &Head, at: P2, max: f64) -> Option<f64> {
    let v = [f.p[0] - e.p[0], f.p[1] - e.p[1]];
    let l = hypot(v[0], v[1]);
    // how straight it leaves both shores: 1 is straight ahead
    let ahead = |out: P2| (v[0] * out[0] + v[1] * out[1]) / l;
    let (a, b) = (e.out.map_or(1.0, ahead), f.out.map_or(1.0, |o| -ahead(o)));
    let dry = |t: f64| cx.d.at(e.p[0] + v[0] * t, e.p[1] + v[1] * t) > 0.0;
    if !(46.0..=max).contains(&l) || a < 0.72 || b < 0.72 || [0.22, 0.4, 0.6, 0.78].into_iter().any(dry) {
        return None;
    }
    let off = hypot(e.p[0] + v[0] / 2.0 - at[0], e.p[1] + v[1] / 2.0 - at[1]);
    Some(off + 340.0 * (2.0 - a - b) + l * 0.25)
}
/// A bridge between the ends of two streets on facing shores, close to a spot. The streets may belong to different grids.
pub fn link_bridge(city: &mut City, cx: &Ctx, at: P2, kind: Bridge, o: Strait) -> Option<Link> {
    step!("linkBridge", None);
    let heads = street_heads(cx);
    let mut best: Option<(f64, Head, Head)> = None;
    let mut consider = |e: &Head, f: &Head| {
        if let Some(q) = detour(cx, e, f, at, o.max) {
            if q < best.map_or(o.reach, |b| b.0) {
                best = Some((q, *e, *f));
            }
        }
    };
    for e in &heads {
        if let Some(p) = o.to {
            consider(e, &Head { p, out: None, run: None, wide: true });
            continue;
        }
        for f in heads.iter().filter(|f| e.run != f.run && e.p[0] < f.p[0]) {
            consider(e, f);
        }
    }
    let (_, e, f) = best?;
    let (wide, l) = (e.wide && f.wide, dist2(f.p, e.p));
    let deck = Rc::new(span(cx, e.p, f.p, o.rise));
    let plan = BridgePlan {
        kind,
        deck: deck.clone(),
        a: e.p,
        b: f.p,
        w: if wide { 13.5 } else { 7.5 },
        s: o.s,
        posts: round(l / 3.0) as usize,
        piers: round(l / 44.0).max(2.0) as usize,
    };
    bridge(city, cx, &plan);
    city.street(deck.p.clone(), if wide { 13.0 } else { 7.0 }, Street { av: wide, deck: true, ..Street::default() });
    Some(Link { c: deck.at(deck.len / 2.0), len: l, dir: unit(e.p, f.p), deck })
}
