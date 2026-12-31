# Above the archipelago

A generated view from above the clouds: islands, sea, trees, weather and a whole day of light.

It is written in Rust on wgpu, so it can run without a browser. The Android live wallpaper is the shared app in `../wallpaper-app`, and `../wallpaper-app/macos` shows it on a Mac. The web page needs WebGPU.

- `core/` the scene: land, light, squalls and drawing. Draws into any wgpu texture view. `core/glsl` is the source of the shaders, `core/shaders` is made from it.
- `web/` the web page: `index.html`, `main.js` around the engine, and the engine on a canvas. The controls come from `wallpaper/scene.json` and `../controls/web`. `#still` is for tests: `window.scene` draws frame by frame.
- `wallpaper/` name, settings and small picture for the app, and the controls of the page.
- `native/` draws without a window, for comparing pictures and timing.
- `tools/shaders.py` makes `core/shaders` and `core/src/programs.rs` from `core/glsl`.

## Controls

The same as in the other scenes, see `../controls`. Drag or the left and right arrows look around. W and S or the up and down arrows fly faster and slower, down to a stop, and the pace stays. A and D turn the flight. On a phone, push in the lower left for both. E and Q, wheel or pinch change the altitude. Shift hurries. Space pauses (W and S then fly on for as long as they are held), H hides the controls, F is full screen. `core/src/flight.rs` holds what this means for the flight, for the page and for the app.

## Build

- After changing a shader in `core/glsl`: `tools/shaders.py path/to/naga` (naga-cli 31). A test tells if that was forgotten.
- Web page: `web/build.sh out/web`, then serve `out/web` over HTTP.
- Pictures without a window: `cargo run --release -p native`; `native/src/main.rs` says which numbers it takes.

The scene began as a page in JavaScript and WebGL 2. Since December 2026 that page is only in the history, with the tools that compared pictures and speed with it: `git show 58ba7ed:archipelago/index.html`.
