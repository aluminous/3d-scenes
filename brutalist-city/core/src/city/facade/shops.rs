//! Shops and cafes on the ground floor, with what they put out on the pavement.

use super::{Style, facing, parts, upright};
use crate::builder::{Builder, Face, HOLE, Hole, M, SKIN, Skin, Wall, pane, trade};
use crate::city::planting::cafe_table;
use crate::city::style::{Paint, WARM, bright};
use crate::kinds::{Kind, Plant};
use crate::math::Rng;

struct Shop {
    /// From where to where along the wall the shop window reaches, and how high.
    left: f64,
    right: f64,
    head: f64,
    /// See `pane`: a cafe or another shop.
    kind: i32,
    paint: Paint,
    seed: f64,
}

/// The height of the board with the name.
const BOARD: f64 = 1.;
/// How far the pavement lies above the foot of the wall.
const PAVEMENT: f64 = 0.08;

pub fn shops(b: &mut Builder, rng: &mut Rng, wall: &Wall, style: &Style) {
    let (count, w) = parts(wall.len, rng.range(6., 7.6), 1);
    for i in 0..count {
        let u = f64::from(i) * w;
        let seed = rng.unit();
        let kind = if rng.chance(0.36) { pane::CAFE } else { pane::SHOP };
        let paint = Paint::ALL[rng.int(0, 6) as usize];
        let shop = Shop { left: u + 0.4, right: u + w - 0.4, head: (wall.h - 1.05).min(3.1), kind, paint, seed };
        let top = shop.head + BOARD;
        b.rect(wall, [u, shop.left, 0., top], 0., style.mat, seed, SKIN);
        b.rect(wall, [shop.right, u + w, 0., top], 0., style.mat, seed + 0.2, SKIN);
        shop.window(b, wall);
        shop.name(b, rng, wall);
        if rng.chance(0.5) {
            shop.awning(b, wall);
        }
        if wall.h > top + 0.05 {
            b.rect(wall, [u, u + w, top, wall.h], 0., style.mat, seed + 0.4, SKIN);
        }
        if i % 2 == 0 {
            let at = wall.at((shop.left + shop.right) / 2., 1.9, 1.7);
            b.light(at.x, at.y, at.z, bright(WARM, 26.), 8., 0);
        }
        if kind == pane::CAFE {
            shop.tables(b, rng, wall, w, style.porch);
        } else {
            shop.wares(b, rng, wall);
        }
    }
}

impl Shop {
    fn window(&self, b: &mut Builder, wall: &Wall) {
        let hole = Hole { seed: self.seed, head: Some(M::Soffit), lit: Some(self.kind), ..HOLE };
        let ([u0, u1, v0, v1], d) = b.hole(wall, [self.left, self.right, 0., self.head], 0.45, hole);
        let glass = v0 + 0.42;
        b.rect(wall, [u0, u1, v0, glass], d, M::Color, self.paint.seed(), Skin { a: [0.7, 0.8], ..SKIN });
        b.glass(wall, [u0, u1, glass, v1], d, self.seed, self.kind);
    }

    /// The board over the window and the word on it.
    fn name(&self, b: &mut Builder, rng: &mut Rng, wall: &Wall) {
        let w = self.right - self.left;
        let paint = if rng.chance(0.4) { self.paint } else { Paint::Black };
        let board = upright(wall, [self.left, self.right, self.head, self.head + BOARD], 0.07);
        b.quad(board, Face::new([0., 0., 1., 1.], [w, BOARD], M::Color, paint.seed()));

        let (middle, half) = ((self.left + self.right) / 2., w.min(6.4) / 2.);
        let word = upright(wall, [middle - half, middle + half, self.head + 0.1, self.head + 0.9], 0.09);
        let which = i32::from(trade(self.kind, self.seed, rng.int(0, 31)));
        let lettering = rng.int(0, 7);
        let seed = f64::from(which + 32 * lettering) / 256.;
        b.quad(word, Face::new([0., 0., 1., 1.], [half * 2., 0.8], M::Words, seed));
    }

    /// Cloth over the window, seen from above and from below, with a strip that hangs down in front.
    fn awning(&self, b: &mut Builder, wall: &Wall) {
        const OUT: f64 = 1.55;
        let edge = |v: f64, d: f64| [wall.at(self.left, v, d), wall.at(self.right, v, d)];
        let [back_l, back_r] = edge(self.head + 0.02, 0.08);
        let [front_l, front_r] = edge(self.head - 0.62, OUT);
        let [hem_l, hem_r] = edge(self.head - 0.82, OUT);
        let cloth = |h: f64| Face::sized(self.right - self.left, h, M::Color, self.paint.seed());
        b.quad([front_l, front_r, back_r, back_l], cloth(1.6).e([0.9, 0., 0., 0.9]));
        b.quad([front_r, front_l, back_l, back_r], cloth(1.6).a([0.8, 0.8, 0.5, 0.5]));
        b.quad([hem_l, hem_r, front_r, front_l], cloth(0.2).e([0.5, 0., 0., 0.5]));
    }

    /// In two rows in front of the window, or of the columns if there are any.
    fn tables(&self, b: &mut Builder, rng: &mut Rng, wall: &Wall, w: f64, porch: f64) {
        let n = (w / 2.3).floor() as i32;
        let near = if porch > 0. { porch + 0.9 } else { 2.5 };
        for k in 0..n {
            let u = self.left + (f64::from(k) + 0.5) * (self.right - self.left) / f64::from(n);
            let at = wall.at(u, PAVEMENT, near + f64::from(k % 2) * 0.5);
            let shade = rng.chance(0.6);
            cafe_table(b, rng, at.into(), facing(wall), shade);
        }
    }

    /// A board with today's offers, shrubs in tubs on either hand, flowers for sale.
    fn wares(&self, b: &mut Builder, rng: &mut Rng, wall: &Wall) {
        let yaw = facing(wall);
        let mut put = |kind: Kind, u: f64, v: f64, d: f64, turn: f64, size: f64, seed: f64| {
            b.prop(kind, wall.at(u, v, d).into(), yaw + turn, size, seed, 1.);
        };
        if rng.chance(0.4) {
            let u = if rng.chance(0.5) { self.left + 0.5 } else { self.right - 0.5 };
            put(Kind::Board, u, PAVEMENT, 1.8, rng.range(-0.3, 0.3), 1., rng.unit());
        }
        if rng.chance(0.5) {
            for u in [self.left + 0.2, self.right - 0.2] {
                put(Kind::Box, u, PAVEMENT, 0.75, 0., 0.8, rng.unit());
                let shrub = if rng.chance(0.5) { Kind::Ball } else { Plant::Bush.any(rng.unit()) };
                put(shrub, u, PAVEMENT + 0.42, 0.75, rng.unit() * 6., 0.85, rng.unit());
            }
        }
        if rng.chance(0.3) {
            for k in 0..3 {
                let u = self.left + 1. + f64::from(k) * 0.7;
                put(Kind::Flowers, u, PAVEMENT, 0.75, rng.unit() * 6., 0.8, rng.unit());
            }
        }
    }
}
