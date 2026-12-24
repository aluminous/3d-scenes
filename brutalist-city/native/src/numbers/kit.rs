//! Every shape of the modelling kit, once each.

use super::Out;
use brutalist_city::builder::*;
use brutalist_city::kinds::Kind;
use brutalist_city::math::{Rng, v2, v3};
use brutalist_city::people::{dress, leaner, sitter, stander, ways};

pub fn numbers(out: &mut Out) {
    let b = &mut Builder::new();
    b.push(3., 1., -2., 0.7);
    b.push(1., 0., 4., -0.2);
    b.tone = 77;
    let wall = &Wall { flags: flag::SHELTER, hangs: true, ..Wall::new(v2(-4., 1.), v2(5., 2.5), 0.5, 9., 11.) };
    b.rect(wall, [0.2, 3., 0.1, 4.], 0.3, M::Board, 0.37, SKIN);
    let skin = Skin { panel: Some([3., 3.3]), e: Some(0.4), a: [0.3, 0.6], flags: Some(flag::STAGGER) };
    b.rect(wall, [0., 9., 0., 8.], 0., M::Rib, 1.9, skin);
    b.blind(wall, [0., 9., -60., 8.], 0., M::Cast, -0.4, SKIN);
    b.blind(wall, [0., 9., 0., 8.], 0., M::Cast, 0.4, Skin { panel: Some([2., 5.]), flags: Some(1), ..SKIN });
    b.blind(wall, [0., 9., 0., 8.], 0., M::Cast, 0.4, Skin { a: [0.5, 1.], ..SKIN });
    let hole = Hole { side: 0.1, sill: 0.2, brow: 0.3, d: 0.2, head: Some(M::Wood), ..HOLE };
    b.hole(wall, [1., 3., 1., 4.], 0.6, hole);
    b.window(wall, [3., 5., 1., 4.], 0.4, 0.77, 4, Hole { dark: 0.3, ..HOLE });
    b.window(wall, [5., 6., 1., 4.], 0.4, 0.2, -1, HOLE);
    b.glass(wall, [0., 1., 0., 1.], 0., 0.5, 2);
    b.block([0.; 3], [2., 3., 4.], M::Cast, 0.3, BLOCK);
    let block = Block { mask: 21, t: 0.5, b: Some(0.1), ab: 0.4, panel: Some([2., 3.3]), ..BLOCK };
    b.block([0.; 3], [2., 3., 4.], M::Cast, 0.3, Block { top: Some(M::Pebble), bottom: Some(M::Soffit), ..block });
    let p = circle(1., 2., 3., 11);
    let q: Vec<_> = p.iter().map(|c| corner(c.at.x * 1.3, c.at.y * 1.2)).collect();
    b.loft((&p, 0.), (&p, 4.), M::Board, 0.6, Loft { round: true, panel: Some(5.), ..LOFT });
    b.loft((&p, 0.), (&q, 4.), M::Board, 0.6, Loft { top: Some(6.), hang: Some(1.), flags: 2, a: [0.3, 1.], ..LOFT });
    let gaps = Loft { open: true, skip: Some(&|i| i % 3 == 1), panel: Some(2.), panel_h: Some(7.), ..LOFT };
    b.loft((&p, 0.), (&q, 4.), M::Board, 0.6, Loft { e: [0.1, 0.8], ..gaps });
    b.loft((&p, 0.), (&q, 4.), M::Board, 0.6, Loft { round: true, ..LOFT });
    b.cap(&p, 4., true, M::Pebble, 0.1, 1., 1.);
    b.cap(&q, 4., false, M::Water, 0.1, 0.6, 0.);
    b.stick(v3(0., 0., 0.), v3(1., 2., 3.), 0.1, 0.2, M::Bark, 3);
    b.stick(v3(0., 0., 0.), v3(0., 2., 0.), 0.1, 0.2, M::Leaf, 5);
    b.rail(v2(0., 0.), v2(9., 3.), 1., 1.05);
    b.light(1., 2., 3., [4., 5., 6.], 7., 2);
    b.prop(Kind::ALL[5], [1., 2., 3.], 0.4, 1.2, 0.3, 0.9);
    b.way(true, v3(1., 2., 3.), v3(4., 5., 6.), 1.2, 9., 0.3);
    b.bake = Some(Box::new(|p, n, thing| [if thing { 0.3 } else { n.x.abs() * 0.5 + 0.1 }, p.y * 0.05]));
    b.row = Some([[1., 2.], [3., 4.], [5., 6.], [0.1, -0.1]]);
    b.rect(wall, [0., 1., 0., 1.], 0., M::Floor, 0.5, SKIN);
    b.row = None;
    b.glass(wall, [0., 1., 0., 1.], 0., 0.5, 2);
    let rng = &mut Rng::new(9);
    for i in 0..40usize {
        let x = i as f64;
        sitter(b, rng, [x, 0., 1.], 0.3, i % 2 == 1);
        leaner(b, rng, [x, 0., 2.], 0.3);
        stander(b, rng, [x, 0., 3.], 0.3, (i % 3 == 0).then_some(i % 6));
    }
    b.pop();
    b.pop();
    b.block([0.; 3], [1.; 3], M::Roof, 0.2, BLOCK);
    b.block([0.; 3], [1.; 3], M::Cast, 0.2, BLOCK);
    out.chunk("all", &std::mem::take(b).done());

    let mut who = Vec::new();
    for i in 0..400usize {
        let (r, q) = (rng.unit(), rng.unit());
        let (a, clip, items) = dress(r, q, i % 4 == 1, i % 5 == 1);
        who.extend([a as f64, f64::from(clip as u8), f64::from(items)]);
        let (clip, items) = ways(i % 12, q);
        who.extend([f64::from(clip as u8), f64::from(items), f64::from(trade((i % 6) as i32, r, i as i32))]);
    }
    out.floats("who", who);
}
