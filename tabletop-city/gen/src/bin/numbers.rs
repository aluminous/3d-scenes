//! numbers <place> <seed> <given> <made> [--run a,b] [--skip x,y] [--case name]
//!
//! Lists all numbers that the stages asked for make, see `tabletop_gen::check`. Started by `tools/numbers.mjs`.

use tabletop_gen::check::*;
use tabletop_gen::city::PlaceId;
use tabletop_gen::probe;
use tabletop_gen::world::Amount;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |name: &str| args.iter().position(|a| a == name).map(|i| args[i + 1].clone()).unwrap_or_default();
    let list = |name: &str| word(name).split(',').filter(|s| !s.is_empty()).map(String::from).collect::<Vec<_>>();
    let place = PlaceId::from_name(&args[0]).expect("no such place");
    let seed: f64 = args[1].parse().unwrap();
    let mut out = Dump::default();
    let more = if word("--case").is_empty() {
        let given = Dump::read(&args[2]);
        let m = &given.json["much"];
        let of = |k: &str| m[k].as_f64().unwrap();
        let much = Amount { trees: of("trees"), cars: of("cars"), people: of("people"), card: of("card") };
        let run = list("--run").into_iter().collect();
        stages(&Job { place, seed, run, skip: list("--skip"), much, given: &given }, &mut out)
    } else {
        probe::start(&list("--skip"));
        assert!(case(&word("--case"), seed, &mut out), "no such case");
        let (steps, missing) = probe::take();
        let steps: Vec<_> = steps.iter().map(|e| serde_json::json!([e.name, e.draws, e.corners])).collect();
        let v = serde_json::json!({ "trace": { "case": steps }, "missing": missing });
        serde_json::from_value(v).unwrap()
    };
    out.write(&args[3], more);
}
