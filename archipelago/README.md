# Above the archipelago

A generated view from above the clouds: islands, sea, trees, weather and a whole day of light.

- `index.html` the web page, on WebGL 2. Open it as it is: no build, no dependencies. It is the only source of the shaders.
- The rest is the same scene in Rust on wgpu, so it can run without a browser. Its web version and the Android wallpaper are first test versions; there is no macOS app yet.
  - `core/` the scene: land, light, squalls and drawing. Draws into any wgpu texture view.
  - `web/` the scene on a canvas, through WebGPU or WebGL 2.
  - `android/` a live wallpaper with its settings screen, on Vulkan, with a speed test like the page's. Java owns the window and the settings, Rust draws.
  - `native/` draws without a window, for comparing pictures and timing.
  - `bench/` the speed test page, which runs the web page's own code beside the engine.
  - `tools/shaders.py` makes `core/shaders` and `core/src/programs.rs` from the web page. `tools/compare` checks that the engine draws the same picture.
  - `tools/halve` makes the half-precision copies of the heaviest shaders (`*.half.wgsl`), which WebGL cannot ask for. An experiment: they are left out unless built with the `half` feature, as the speed test page is, and it is not yet known whether phones gain from them.

## Build

- After changing a shader in `index.html`: `cargo build --manifest-path tools/halve/Cargo.toml && tools/shaders.py index.html path/to/naga tools/halve/target/debug/halve` (naga-cli 31).
- Web: `web/build.sh out/web`
- Speed test page: `bench/build.py index.html out/bench && web/build.sh out/bench/engine --features half`, then serve `out/bench` over HTTP.
- Android: `ANDROID_HOME=... android/build.sh` makes `android/out/Archipelago-arm64-v8a.apk`. For an emulator: `android/build.sh x86_64`.
- Compare pictures: `cargo build --release -p native && tools/compare/compare.sh morning`

The Android app is signed with `android/test.keystore`, which is not in this repository. The build makes a new one when it is missing, but a phone only takes an update signed with the key it already has. It is a test key with a known password, so make a proper one before giving the app to anyone.
