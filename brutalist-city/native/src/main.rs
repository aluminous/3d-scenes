//! The city without a window.
//!
//!     native numbers OUT.bin SET ...      see tools/numbers.mjs
//!     native shots LIST DIR [all]         pictures of certain places, see tools/shots.txt
//!     native time LIST [passes]           how long a frame takes at these places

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
