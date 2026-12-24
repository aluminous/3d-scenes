//! The city without a window.
//!
//!     native numbers OUT.bin SET ...      see tools/numbers.mjs

mod numbers;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((what, rest)) if what == "numbers" => numbers::write(rest),
        _ => eprintln!("numbers? See the top of native/src/main.rs."),
    }
}
