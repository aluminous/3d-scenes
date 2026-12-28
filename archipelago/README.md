# Above the archipelago

A generated view from above the clouds: islands, sea, trees, weather and a whole day of light.

- `index.html` the first web page, on WebGL 2 without the engine. Open it as it is: no build, no dependencies. The web site showed it until 26 December 2026. Pictures and speed are still compared with it. It does not change any more.
- The rest is the same scene in Rust on wgpu, so it can run without a browser. The Android live wallpaper is the shared app in `../wallpaper-app`. There is no macOS app yet.
  - `core/` the scene: land, light, squalls and drawing. Draws into any wgpu texture view. `core/glsl` is the source of the shaders, `core/shaders` is made from it.
  - `web/` the new web page: `index.html`, `main.js` around the engine, and the engine on a canvas. The controls come from `wallpaper/scene.json` and `../controls/web`. WebGL 2 first, as it was faster on the phone, and WebGPU if that does not work. `#webgpu` in the address turns that round. `#still` is for tests: `window.scene` draws frame by frame.
  - `wallpaper/` name, settings and small picture for the app, and the controls of the page.
  - `native/` draws without a window, for comparing pictures and timing.
  - `bench/` the speed test page, which runs the web page's own code beside the engine.
  - `tools/shaders.py` makes `core/shaders` and `core/src/programs.rs` from `core/glsl`. `tools/compare` checks that the engine draws the same picture.

## Controls

The same as in the other scenes, see `../controls`. Drag or the left and right arrows look around. W and S or the up and down arrows fly faster and slower, down to a stop, and the pace stays. A and D turn the flight. On a phone, push in the lower left for both. E and Q, wheel or pinch change the altitude. Shift hurries. Space pauses (W and S then fly on for as long as they are held), H hides the controls, F is full screen. `core/src/flight.rs` holds what this means for the flight, for the page and for the app.

## Build

- After changing a shader in `core/glsl`: `tools/shaders.py path/to/naga` (naga-cli 31).
- Web page: `web/build.sh out/web`, then serve `out/web` over HTTP.
- Speed test page: `bench/build.py index.html out/bench && web/build.sh out/bench/engine`, then serve `out/bench` over HTTP.
- Compare pictures: `cargo build --release -p native && tools/compare/compare.sh morning`

