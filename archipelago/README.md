# Above the archipelago

A generated view from above the clouds: islands, sea, trees, weather and a whole day of light.

- `index.html` the first web page, on WebGL 2 without the engine. Open it as it is: no build, no dependencies. It is what the web site shows until the new page has been tried on a phone, and what pictures and speed are compared with. It does not change any more.
- The rest is the same scene in Rust on wgpu, so it can run without a browser. The Android live wallpaper is the shared app in `../wallpaper-app`. There is no macOS app yet.
  - `core/` the scene: land, light, squalls and drawing. Draws into any wgpu texture view. `core/glsl` is the source of the shaders, `core/shaders` is made from it.
  - `web/` the new web page: `index.html`, `main.js` with the controls, and the engine on a canvas. WebGL 2 first, as it was faster on the phone, and WebGPU if that does not work. `#webgpu` in the address turns that round. `#still` is for tests: `window.scene` draws frame by frame.
  - `native/` draws without a window, for comparing pictures and timing.
  - `bench/` the speed test page, which runs the web page's own code beside the engine.
  - `tools/shaders.py` makes `core/shaders` and `core/src/programs.rs` from `core/glsl`. `tools/compare` checks that the engine draws the same picture.

## Build

- After changing a shader in `core/glsl`: `tools/shaders.py path/to/naga` (naga-cli 31).
- Web page: `web/build.sh out/web`, then serve `out/web` over HTTP.
- Speed test page: `bench/build.py index.html out/bench && web/build.sh out/bench/engine`, then serve `out/bench` over HTTP.
- Compare pictures: `cargo build --release -p native && tools/compare/compare.sh morning`

