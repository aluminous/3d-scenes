//! Everything the city is built of.

use super::Out;
use brutalist_city::city::{build_chunk, build_far};

pub fn numbers(out: &mut Out, args: &str) {
    let args = if args.is_empty() { "-20..260,far-2..40" } else { args };
    for part in args.split(',') {
        let far = part.strip_prefix("far");
        let (from, to) = far.unwrap_or(part).split_once("..").expect("FROM..TO");
        for i in from.parse().expect("a number")..to.parse().expect("a number") {
            match far {
                Some(_) => out.chunk(&format!("far{i}"), &build_far(i)),
                None => out.chunk(&i.to_string(), &build_chunk(i)),
            }
        }
    }
}
