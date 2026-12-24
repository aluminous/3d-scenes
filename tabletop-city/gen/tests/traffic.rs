//! Traffic must still flow after a long time. In this city, vehicles that turned left once met inside a skewed junction
//! and stood there for good, and more and more others behind them.

use tabletop_gen::prelude::*;
use tabletop_gen::world::{Amount, World};

#[test]
fn nobody_waits_for_good() {
    let much = Amount { trees: 0.01, cars: 1.1, people: 0.01, card: 4.0 };
    let mut world = World::build(PlaceId::Islands, 3.0, much);
    for _ in 0..20 * 60 * 10 {
        world.traffic.step(&world.net, 0.1);
    }
    let longest = world.traffic.vehicles.iter().map(|v| v.wait).fold(0.0, f32::max);
    assert!(longest < 300.0, "somebody has been waiting for {longest} s");
}
