//! Lays out a place: relief, street grids that follow the shore, blocks, quays and wild trees.

use crate::landmarks::Bridge;
use crate::prelude::*;

/// Waterfront road: distance of its centre from the quay, and half its width.
pub const ROAD_D: f64 = 31.0;
pub const ROAD_W: f64 = 7.5;

/// A stretch where the expressway or the railway runs so low that streets cannot pass below.
#[derive(Clone, Copy, Debug)]
pub struct Low {
    pub way: Way,
}

/// Quick lookup of the distance to a railway or road; `keep` leaves out stretches in tunnels.
pub fn line_field(path: &Path, keep: impl Fn(P3) -> bool) -> Near {
    let mut f = Field::new(Frame(-2688.0, -3088.0, 16.0, 337, 337), 160.0);
    for w in path.p.windows(2) {
        if keep(w[1]) {
            f.stamp([w[0][0], w[0][2]], [w[1][0], w[1][2]], 160.0, |_| {});
        }
    }
    Near::Field(Rc::new(f))
}

/// How streets on both sides of the water are joined.
#[derive(Clone, Copy, Debug)]
pub struct Join {
    /// longest span
    pub max: f64,
    /// not only avenues
    pub any: bool,
    /// how high the deck rises
    pub rise: f64,
    pub s: f64,
}
impl Default for Join {
    fn default() -> Self {
        Self { max: 420.0, any: false, rise: 8.0, s: 1.0 }
    }
}
/// A bridge that was built.
#[derive(Clone, Debug)]
pub struct Link {
    pub deck: Line,
    /// its middle
    pub c: P3,
    pub len: f64,
    pub dir: P2,
}
/// Carries a street over the water: joins the two halves of a grid line that end on facing quays, nearest to (x, z).
pub fn join_bridge(city: &mut City, cx: &Ctx, x: f64, z: f64, kind: Bridge, o: Join) -> Option<Link> {
    let _ = (city, cx, x, z, kind, o);
    unported!("joinBridge", None)
}
/// The course of a bridge between two spots on the shore.
pub fn span(cx: &Ctx, a: P2, b: P2, rise: f64) -> Path {
    let n = round(dist2(a, b) / 7.0).max(24.0) as usize;
    let p = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let s = sin(PI * t);
            [lerp(a[0], b[0], t), 0.08 + rise * (s * s), lerp(a[1], b[1], t)]
        })
        .collect();
    cx.gate(a[0], a[1], 40.0);
    cx.gate(b[0], b[1], 40.0);
    Path::new(p)
}
impl Ctx {
    /// Keeps m by n cells near a spot for a landmark, and levels them if a height is given.
    pub fn reserve(&mut self, kind: &'static str, at: P2, m: i32, n: i32, wish: Wish) -> Option<Site> {
        let _ = (kind, at, m, n, wish);
        unported!("reserve", None)
    }
}
/// Builds any place but the river city.
pub fn build_place(id: PlaceId, seed: f64) -> (City, Ctx) {
    let mut rng = Rng::new(seed + 7919.0 * (1.0 + id as u8 as f64));
    let place = crate::places::make(id, &mut rng, seed == DEFAULT_SEED);
    let (city, cx) = (City::new(id, seed, rng), Ctx::new(place));
    unported!("buildPlace", (city, cx))
}
