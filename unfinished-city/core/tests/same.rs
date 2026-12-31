//! Every sheet was drawn for one city, and it is still that one. A random number more or less changes whatever comes after it. Sines
//! differ in their last digit from one system to the next, so this counts, and rounds sums. Whoever means to change the city looks at
//! the sheets and then puts in the numbers that the test tells.
use unfinished_city_core::{city::Site, flocks, grove::*};

#[test]
fn the_city_is_the_same() {
    let site = Site::new(7);
    let table = Table::new(&site.b.plots, &site.b.r);
    let groves = [&table.faces, &table.strokes, &table.people, &table.green];
    // where they are on average, in metres
    let middle = |g: &Grove| -> [i64; 3] {
        let groups = || g.nodes.iter().filter(|n| n.leaf >= 0);
        std::array::from_fn(|x| (groups().map(|n| f64::from(n.lo[x] + n.hi[x])).sum::<f64>() / 2.0 / g.groups as f64).round() as i64)
    };
    let found = (
        "groups of faces, strokes, people and leaves",
        groves.map(|g| g.groups),
        "and where they are",
        groves.map(middle),
        "tracks, vents, clocks, and rows of the table without the birds",
        [site.rails.len(), site.vents.len(), site.clocks.len(), table.rows.len() - flocks::ROWS],
    );
    let known = (
        found.0,
        [2889, 4047, 995, 141],
        found.2,
        [[2057, 326, 2116], [2048, 373, 2110], [2036, 365, 2183], [2045, 376, 2410]],
        found.4,
        [3, 40, 2, 2_142_592],
    );
    assert_eq!(found, known);
}
