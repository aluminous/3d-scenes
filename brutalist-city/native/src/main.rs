//! The city without a window.
//!
//!     native numbers OUT.bin SET ...          see tools/numbers.mjs
//!     native shots LIST DIR [all] [rays] [gsr2] [SHARE]  pictures of certain places, see tools/shots.txt
//!     native time LIST [passes] [rays] [gsr2] [SHARE]    how long a frame takes at these places
//!     native wallpaper DIR [WIDTHxHEIGHT] [gsr2]         the live wallpaper: pictures, time and memory for each quality
//!
//! SHARE is how many pixels are drawn for each one of the finished picture, along an edge: 1 or less. With `rays`, a graphics card
//! that can do so traces them for mirrors, lamps, sky and bounce, or for some of these: `rays=mirrors,lamps`. With `gsr2`,
//! Qualcomm's GSR 2 puts the frames together.

mod device;
mod numbers;
mod shots;
mod wallpaper;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((what, rest)) if what == "numbers" => numbers::write(rest),
        Some((what, rest)) if what == "shots" => shots::take(rest),
        Some((what, rest)) if what == "time" => shots::time(rest),
        Some((what, rest)) if what == "wallpaper" => wallpaper::try_out(rest),
        _ => eprintln!("numbers, shots, time or wallpaper? See the top of native/src/main.rs."),
    }
}
