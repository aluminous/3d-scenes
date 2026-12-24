//! Small cases: one function at a time, on level ground far from the sea. The same cases stand in `tools/cases/` for
//! the original. `node tools/numbers.mjs --case <name>` compares the two.

use crate::check::Dump;
use crate::city::City;
use crate::place::Ctx;

mod base;

pub type Case = (&'static str, fn(&mut City, &mut Ctx, &mut Dump));

pub fn all() -> Vec<Case> {
    [base::CASES].concat()
}
