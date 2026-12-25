# Above the archipelago

A generated view from above the clouds: islands, sea, trees, weather and a whole day of light.

- `index.html` the web page, on WebGL 2. Open it as it is: no build, no dependencies. It is the only source of the shaders.
- The rest is the same scene in Rust on wgpu, so it can run without a browser. The web version is a test page, and the Android live wallpaper is the shared app in `../wallpaper-app`. There is no macOS app yet.
  - `core/` the scene: land, light, squalls and drawing. Draws into any wgpu texture view.
  - `web/` the scene on a canvas, through WebGPU or WebGL 2.
  - `native/` draws without a window, for comparing pictures and timing.
  - `bench/` the speed test page, which runs the web page's own code beside the engine.
  - `tools/shaders.py` makes `core/shaders` and `core/src/programs.rs` from the web page. `tools/compare` checks that the engine draws the same picture.

## Build

- After changing a shader in `index.html`: `tools/shaders.py index.html path/to/naga` (naga-cli 31).
- Web: `web/build.sh out/web`
- Speed test page: `bench/build.py index.html out/bench && web/build.sh out/bench/engine`, then serve `out/bench` over HTTP.
- Compare pictures: `cargo build --release -p native && tools/compare/compare.sh morning`

