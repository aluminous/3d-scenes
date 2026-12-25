# Wallpaper app

One Android app that holds the scenes as live wallpapers. Pick a scene, change its settings while it plays, and set it.

- `INTERFACE.md` what a scene must offer.
- `scenes/` one small library per scene: its core from the scene's own folder, plus a few lines that map its calls. `scenes/test` is a pretend scene that shows every input.
- `adapter/` turns a core into a library the app can load. Compiled into each scene library, with that scene's own wgpu.
- `shell/` the drawing thread, pace, time of day, motion and the benchmark. Knows no graphics.
- `android/` the screens and the wallpaper services, in Java without other libraries, and `build.py`.
- `tools/pictures.py` draws a scene library on a computer, through the same calls the app makes.

## Build

`ANDROID_HOME=/path/to/sdk android/build.py` makes `out/scenes-arm64-v8a.apk`, for a phone. For an emulator: `android/build.py x86_64 --quick --test`.
It needs an NDK, build-tools and platform 36 in the SDK, a JDK (11 or later), Python 3, and `rustup target add aarch64-linux-android x86_64-linux-android`.
The app is signed with a test key, `android/test.keystore`, made on the first build. A phone takes an update only from the same key. It is not for giving the app to others.

Tests: `cargo build -p scene-test && cargo test -p shell` (the last test needs a Vulkan driver; Mesa's software one will do).

## Measure speed

Both are in every scene's settings, and need nothing from the scene itself.

- **Show the speed** puts frames a second, the longest gap between two, and the time that the graphics chip and the processor spend on a frame over the scene. A chip with time to spare slows down to save power, so its time here can be longer than in the benchmark. The wallpaper itself never shows or measures anything.
- **Benchmark** draws out of sight, as fast as the phone can, and compares the detail levels, times of day, the choices of one setting, or every scene. Each choice gets two turns, the second round in reverse order, so that a phone that slows down is fair to all. The time given is from one finished frame to the next, without the wait at the end (`shell/src/bench.rs`).

## Add a scene

1. Copy `scenes/test/Cargo.toml` and `scenes/test/src` to `scenes/<folder>`, where `<folder>` is the scene's folder at the top of the repository. Name the crate `scene-<id>`, with the `id` from its `scene.json`, and point it at the scene's core.
2. Map the calls in `src/lib.rs`.
3. Look at it with `tools/pictures.py`, then build. The build checks `wallpaper/scene.json` and picks everything up from there.
