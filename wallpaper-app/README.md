# Wallpaper app

One Android app that holds the scenes as live wallpapers. Pick a scene, change its settings while it plays, and set it.

- `INTERFACE.md` what a scene must offer.
- `scenes/` one small library per scene: its core from the scene's own folder, plus a few lines that map its calls. `scenes/test` is a pretend scene that shows every input.
- `adapter/` turns a core into a library the app can load. Compiled into each scene library, with that scene's own wgpu.
- `shell/` the drawing thread, pace, time of day and motion. Knows no graphics.
- `android/` the screens and the wallpaper services, in Java without other libraries, and `build.py`.
- `tools/pictures.py` draws a scene library on a computer, through the same calls the app makes.

## Build

`ANDROID_HOME=/path/to/sdk android/build.py` makes `out/scenes-arm64-v8a.apk`, for a phone. For an emulator: `android/build.py x86_64 --quick --test`.
It needs an NDK, build-tools and platform 36 in the SDK, a JDK (11 or later), Python 3, and `rustup target add aarch64-linux-android x86_64-linux-android`.
The app is signed with a test key, `android/test.keystore`, made on the first build. A phone takes an update only from the same key. It is not for giving the app to others.

Tests: `cargo build -p scene-test && cargo test -p shell` (the last test needs a Vulkan driver; Mesa's software one will do).

## Add a scene

1. Copy `scenes/test/Cargo.toml` and `scenes/test/src` to `scenes/<folder>`, where `<folder>` is the scene's folder at the top of the repository. Name the crate `scene-<id>`, with the `id` from its `scene.json`, and point it at the scene's core.
2. Map the calls in `src/lib.rs`.
3. Look at it with `tools/pictures.py`, then build. The build checks `wallpaper/scene.json` and picks everything up from there.
