//! Small cases: one function at a time, on level ground far from the sea. The same cases stand in `tools/cases/` for
//! the original. `node tools/numbers.mjs --case <name>` compares the two.

use crate::check::Dump;
use crate::city::City;
use crate::place::Ctx;

mod base;
mod buildings;
mod canals;
mod harbour;
mod hills;
mod islands;
mod landmarks;
mod maths;
mod mountains;

pub type Case = (&'static str, fn(&mut City, &mut Ctx, &mut Dump));

pub fn all() -> Vec<Case> {
    [
        base::CASES,
        buildings::CASES,
        canals::CASES,
        harbour::CASES,
        hills::CASES,
        islands::CASES,
        landmarks::CASES,
        maths::CASES,
        mountains::CASES,
    ]
    .concat()
}
