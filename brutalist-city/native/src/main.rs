//! The city without a window.
//!
//!     native numbers OUT.bin SET ...          see tools/numbers.mjs
//!     native shots LIST DIR [all] [SHARE]     pictures of certain places, see tools/shots.txt
//!     native time LIST [passes] [SHARE]       how long a frame takes at these places
//!
//! SHARE is how many pixels are drawn for each one of the finished picture, along an edge: 1 or less.

mod device;
mod numbers;
mod shots;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((what, rest)) if what == "numbers" => numbers::write(rest),
        Some((what, rest)) if what == "shots" => shots::take(rest),
        Some((what, rest)) if what == "time" => shots::time(rest),
        _ => eprintln!("numbers, shots or time? See the top of native/src/main.rs."),
    }
}
