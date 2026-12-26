# Wallpaper app

One Android app that holds the scenes as live wallpapers. Pick a scene, change its settings while it plays, and set it.

- `INTERFACE.md` what a scene must offer.
- `scenes/` one small library per scene: its core from the scene's own folder, plus a few lines that map its calls. `scenes/test` is a pretend scene that shows every input.
- `adapter/` turns a core into a library the app can load. Compiled into each scene library, with that scene's own wgpu. `driver.rs` sits between wgpu and the graphics driver: it keeps compiled shaders for the next start, asks again without optimizing when a driver refuses a shader, does without what that shader draws if it refuses again, and collects what went wrong.
- `shell/` the drawing thread, pace, time of day, motion and the benchmark. Knows no graphics.
- `android/` the screens and the wallpaper services, in Java without other libraries, and `build.py`.
- `macos/` a trial of the same on a Mac, on Metal, where two scenes can trace rays. See its README.
- `tools/pictures.py` draws a scene library on a computer, through the same calls the app makes.

## Build

`ANDROID_HOME=/path/to/sdk android/build.py` makes `out/scenes-arm64-v8a.apk`, for a phone. For an emulator: `android/build.py x86_64 --quick --test`.
It needs an NDK, build-tools and platform 36 in the SDK, a JDK (11 or later), Python 3, and `rustup target add aarch64-linux-android x86_64-linux-android`.
The app is signed with a test key, `android/test.keystore`, made on the first build. A phone takes an update only from the same key. It is not for giving the app to others.

Tests: `cargo build -p scene-test && cargo test -p shell -p scene-test -p scene-archipelago` (some need a Vulkan driver; Mesa's software one will do).

## Measure speed

Both are in every scene's settings, and need nothing from the scene itself.

- **Show the speed** puts frames a second, the longest gap between two, and the time that the graphics chip and the processor spend on a frame over the scene. A chip with time to spare slows down to save power, so its time here can be longer than in the benchmark. The wallpaper itself never shows or measures anything.
- **Benchmark** draws out of sight, as fast as the phone can, and compares the detail levels, times of day, the choices of one setting, or every scene. Each choice gets two turns, the second round in reverse order, so that a phone that slows down is fair to all. The time given is from one finished frame to the next, without the wait at the end (`shell/src/bench.rs`).

## When a scene does not start, or lacks something

A shader that the driver refuses leaves a hole in the picture, not the whole scene out. Its page says so, and the benchmark gives no time for such a scene. A scene may also find out while it plays that the driver gets something wrong: it notes a line that begins with "The graphics driver" as an error (`log::error!`), and its page shows that, too.

If nothing comes at all, the page shows the reason after a few seconds: which shader the driver refused and with what error, then what the driver itself has written to the phone's log. **Copy** takes all of it. The benchmark shows the first part.

Compiled shaders are in the app's code cache, one file per scene, which Android empties when the app or the system is updated. A file that another driver wrote, or that is damaged, is not used, and one that was in use when something went wrong is thrown away.

## Add a scene

1. Copy `scenes/test/Cargo.toml` and `scenes/test/src` to `scenes/<folder>`, where `<folder>` is the scene's folder at the top of the repository. Name the crate `scene-<id>`, with the `id` from its `scene.json`, and point it at the scene's core.
2. Map the calls in `src/lib.rs`.
3. Look at it with `tools/pictures.py`, then build. The build checks `wallpaper/scene.json` and picks everything up from there.
